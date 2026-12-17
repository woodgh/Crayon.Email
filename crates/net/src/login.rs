use rmail_core::{Error, MailCore, SessionToken, Store};
use std::{
    collections::HashMap,
    net::IpAddr,
    sync::{LazyLock, Mutex},
    time::{Duration, Instant},
};
use tokio::sync::Semaphore;

// Bound expensive Argon2 work across all submission listeners in this process.
static VERIFIERS: Semaphore = Semaphore::const_new(2);
// Failed sign-ins per address. Successes are not counted and never clear earlier failures,
// so signing in to one's own account cannot be used to keep guessing another's password.
static FAILURES: LazyLock<Mutex<HashMap<IpAddr, (Instant, u8)>>> = LazyLock::new(Mutex::default);
// Self-service sign-ups per address. Unlike sign-in attempts, a success still counts.
static SIGNUPS: LazyLock<Mutex<HashMap<IpAddr, (Instant, u8)>>> = LazyLock::new(Mutex::default);
static SIGNUP_MAIL: LazyLock<Mutex<HashMap<IpAddr, (Instant, u8)>>> = LazyLock::new(Mutex::default);

pub fn allow_signup_mail(peer: IpAddr) -> bool {
    reserve(&SIGNUP_MAIL, peer, Duration::from_secs(3600), 5)
}

const FAILURE_WINDOW: Duration = Duration::from_secs(300);
const FAILURE_LIMIT: u8 = 10;
const TABLE_CAPACITY: usize = 16384;

/// One IPv6 subscriber usually holds a whole /64, so addresses inside it share one count.
pub(crate) fn bucket(peer: IpAddr) -> IpAddr {
    match peer.to_canonical() {
        IpAddr::V6(address) => {
            let mut octets = address.octets();
            octets[8..].fill(0);
            IpAddr::from(octets)
        }
        address => address,
    }
}

/// The current count for `key`, after dropping entries older than `window`.
fn count(table: &mut HashMap<IpAddr, (Instant, u8)>, key: IpAddr, window: Duration) -> u8 {
    let now = Instant::now();
    table.retain(|_, (start, _)| now.duration_since(*start) < window);
    table.get(&key).map_or(0, |(_, count)| *count)
}

/// Adds one to `key`. A full table forgets its oldest entry rather than refusing everyone new.
fn record(table: &mut HashMap<IpAddr, (Instant, u8)>, key: IpAddr) {
    if table.len() >= TABLE_CAPACITY && !table.contains_key(&key)
        && let Some(oldest) = table.iter().min_by_key(|(_, (start, _))| *start).map(|(key, _)| *key)
    {
        table.remove(&oldest);
    }
    let (_, count) = table.entry(key).or_insert((Instant::now(), 0));
    *count = count.saturating_add(1);
}

/// Counts one use by `peer` within `window`; false once `limit` is reached.
fn reserve(
    table: &Mutex<HashMap<IpAddr, (Instant, u8)>>,
    peer: IpAddr,
    window: Duration,
    limit: u8,
) -> bool {
    let Ok(mut table) = table.lock() else {
        return false;
    };
    let key = bucket(peer);
    if count(&mut table, key, window) >= limit {
        return false;
    }
    record(&mut table, key);
    true
}

/// Reserves one failure for `peer` and returns when its counting window began, or None at the limit.
fn reserve_failure(peer: IpAddr) -> Option<Instant> {
    let mut table = FAILURES.lock().ok()?;
    let key = bucket(peer);
    if count(&mut table, key, FAILURE_WINDOW) >= FAILURE_LIMIT {
        return None;
    }
    record(&mut table, key);
    table.get(&key).map(|(start, _)| *start)
}

/// Gives back one reserved failure once the attempt turns out not to be a wrong password,
/// but only to the window it was reserved in: a newer window keeps its own count.
fn release_failure(peer: IpAddr, window: Instant) {
    if let Ok(mut table) = FAILURES.lock()
        && let Some((start, count)) = table.get_mut(&bucket(peer))
        && *start == window
    {
        *count = count.saturating_sub(1);
    }
}

/// Runs one self-service sign-up: at most 5 per address an hour, sharing the password-work limit.
pub fn signup_attempt<T>(
    peer: IpAddr,
    attempt: impl FnOnce() -> Result<T, Error>,
) -> Result<T, PasswordAttemptError> {
    if !reserve_signup(peer) { return Err(PasswordAttemptError::Throttled); }
    reserved_signup_attempt(attempt)
}

pub fn reserve_signup(peer: IpAddr) -> bool {
    reserve(&SIGNUPS, peer, Duration::from_secs(3600), 5)
}

pub fn reserved_signup_attempt<T>(attempt: impl FnOnce() -> Result<T, Error>) -> Result<T, PasswordAttemptError> {
    let _permit = VERIFIERS
        .try_acquire()
        .map_err(|_| PasswordAttemptError::Throttled)?;
    attempt().map_err(PasswordAttemptError::Core)
}

pub struct Login<'a, S: Store> {
    pub core: &'a MailCore<S>,
    pub token: Option<SessionToken>,
    deadline: Option<super::AuthenticationDeadline>,
}
impl<S: Store> Drop for Login<'_, S> {
    fn drop(&mut self) {
        if let Some(token) = &self.token {
            let _ = self.core.logout(token);
        }
    }
}

#[derive(Debug)]
pub enum SignInError {
    Invalid,
    Busy,
}
pub enum PasswordAttemptError {
    Throttled,
    Core(Error),
}

/// Share the expensive password-work limit across protocol adapters.
pub fn password_attempt<T>(
    peer: IpAddr,
    attempt: impl FnOnce() -> Result<T, Error>,
) -> Result<T, PasswordAttemptError> {
    let _permit = VERIFIERS
        .try_acquire()
        .map_err(|_| PasswordAttemptError::Throttled)?;
    // Reserve a failure before the work so concurrent attempts cannot all slip under the
    // limit, then give it back unless the password was actually wrong.
    let Some(window) = reserve_failure(peer) else {
        return Err(PasswordAttemptError::Throttled);
    };
    let result = attempt();
    if !matches!(result, Err(Error::Authentication)) {
        release_failure(peer, window);
    }
    result.map_err(PasswordAttemptError::Core)
}

impl<S: Store> Login<'_, S> {
    pub fn new(
        core: &MailCore<S>,
        deadline: Option<super::AuthenticationDeadline>,
    ) -> Login<'_, S> {
        Login {
            core,
            token: None,
            deadline,
        }
    }

    /// Anonymous connections may continue their handshake. Authenticated connections
    /// must still have an active session before beginning another protocol command.
    pub fn check_session(&self) -> Result<(), Error> {
        match &self.token {
            Some(token) => self.core.validate_session(token),
            None => Ok(()),
        }
    }

    pub fn sign_in(
        &mut self,
        username: &str,
        password: &str,
        peer: IpAddr,
    ) -> Result<(), SignInError> {
        self.sign_in_from(username, password, peer, rmail_core::SessionSource::Unknown)
    }
    pub fn sign_in_from(
        &mut self,
        username: &str,
        password: &str,
        peer: IpAddr,
        source: rmail_core::SessionSource,
    ) -> Result<(), SignInError> {
        if username.is_empty() || password.len() > 1024 {
            return Err(SignInError::Invalid);
        }
        match password_attempt(peer, || {
            self.core.login_from(username, password, source)
        }) {
            Ok(token) => {
                if self
                    .deadline
                    .as_ref()
                    .is_some_and(|deadline| deadline.expired())
                {
                    let _ = self.core.logout(&token);
                    return Err(SignInError::Busy);
                }
                self.deadline.take();
                self.token = Some(token);
                Ok(())
            }
            Err(PasswordAttemptError::Core(Error::Authentication)) => Err(SignInError::Invalid),
            Err(_) => Err(SignInError::Busy),
        }
    }
}

pub fn plain_credentials(plain: &str) -> Option<(&str, &str)> {
    let mut fields = plain.split('\0');
    let identity = fields.next()?;
    let username = fields.next()?;
    let password = fields.next()?;
    if fields.next().is_some()
        || username.is_empty()
        || password.len() > 1024
        || (!identity.is_empty() && !identity.eq_ignore_ascii_case(username))
    {
        return None;
    }
    Some((username, password))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::mpsc;

    // Tests below share the process-wide verifier permits, so they take turns.
    static SERIAL: Mutex<()> = Mutex::new(());

    #[test]
    fn concurrent_password_work_is_bounded_and_recovers_after_completion() {
        let _serial = SERIAL.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
        let peer = IpAddr::from([127, 0, 0, 1]);
        std::thread::scope(|scope| {
            let (entered, ready) = mpsc::channel();
            let mut release = Vec::new();
            for _ in 0..2 {
                let entered = entered.clone();
                let (finish, wait) = mpsc::channel();
                release.push(finish);
                scope.spawn(move || {
                    assert!(
                        password_attempt(peer, || {
                            entered.send(()).unwrap();
                            wait.recv_timeout(Duration::from_secs(5)).unwrap();
                            Ok(())
                        })
                        .is_ok()
                    );
                });
            }
            for _ in 0..2 {
                ready.recv_timeout(Duration::from_secs(5)).unwrap();
            }
            assert!(matches!(
                password_attempt(peer, || -> Result<(), Error> {
                    panic!("busy verifier ran password work")
                }),
                Err(PasswordAttemptError::Throttled)
            ));
            for finish in release {
                finish.send(()).unwrap();
            }
        });
        assert!(password_attempt(peer, || Ok(())).is_ok());
    }

    #[test]
    fn a_successful_sign_in_does_not_clear_earlier_failures() {
        let _serial = SERIAL.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
        let peer = IpAddr::from([192, 0, 2, 41]);
        for _ in 0..FAILURE_LIMIT - 1 {
            assert!(matches!(password_attempt(peer, || -> Result<(), Error> { Err(Error::Authentication) }), Err(PasswordAttemptError::Core(_))));
        }
        assert!(password_attempt(peer, || Ok(())).is_ok());
        assert!(matches!(password_attempt(peer, || -> Result<(), Error> { Err(Error::Authentication) }), Err(PasswordAttemptError::Core(_))));
        assert!(matches!(password_attempt(peer, || Ok(())), Err(PasswordAttemptError::Throttled)));
    }

    #[test]
    fn only_wrong_passwords_count_as_failures() {
        let _serial = SERIAL.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
        let peer = IpAddr::from([192, 0, 2, 43]);
        for _ in 0..FAILURE_LIMIT * 2 {
            assert!(matches!(password_attempt(peer, || -> Result<(), Error> { Err(Error::Storage) }), Err(PasswordAttemptError::Core(_))));
        }
        assert!(password_attempt(peer, || Ok(())).is_ok());
    }

    #[test]
    fn a_release_does_not_reduce_a_newer_window() {
        let _serial = SERIAL.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
        let peer = IpAddr::from([192, 0, 2, 44]);
        let old = reserve_failure(peer).unwrap();
        // The window is replaced while the attempt was running.
        FAILURES.lock().unwrap().insert(bucket(peer), (Instant::now() + Duration::from_millis(1), 3));
        release_failure(peer, old);
        assert_eq!(FAILURES.lock().unwrap().get(&bucket(peer)).map(|(_, count)| *count), Some(3));
    }

    #[test]
    fn successful_sign_ins_are_not_limited() {
        let _serial = SERIAL.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
        let peer = IpAddr::from([192, 0, 2, 42]);
        for _ in 0..FAILURE_LIMIT * 3 {
            assert!(password_attempt(peer, || Ok(())).is_ok());
        }
    }

    #[test]
    fn ipv6_addresses_in_one_slash_64_share_a_count() {
        let first: IpAddr = "2001:db8:1:2::1".parse().unwrap();
        let other: IpAddr = "2001:db8:1:2:ffff::9".parse().unwrap();
        assert_eq!(bucket(first), bucket(other));
        assert_ne!(bucket(first), bucket("2001:db8:1:3::1".parse().unwrap()));
    }

    #[test]
    fn a_full_table_forgets_its_oldest_entry_instead_of_refusing_new_addresses() {
        let mut table = HashMap::new();
        for index in 0..TABLE_CAPACITY {
            let index = index as u32;
            record(&mut table, IpAddr::from((0x0a00_0000 + index).to_be_bytes()));
        }
        let newcomer = IpAddr::from([198, 51, 100, 7]);
        record(&mut table, newcomer);
        assert_eq!(table.len(), TABLE_CAPACITY);
        assert_eq!(table.get(&newcomer).map(|(_, count)| *count), Some(1));
    }
}
