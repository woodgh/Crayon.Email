use super::{
    DirectoryPage, Error, Id, MailCore, Result, SessionToken, Store, directory, password_hash,
};

#[derive(serde::Serialize)]
pub struct AppPassword {
    pub id: Id,
    pub label: String,
    pub created: i64,
}

const APP_PREFIX: &str = "rmail-app-";

#[derive(Clone, Copy)]
pub enum SessionSource {
    Unknown,
    Web,
    Imap,
    Smtp,
}
impl SessionSource {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Unknown => "unknown",
            Self::Web => "web",
            Self::Imap => "imap",
            Self::Smtp => "smtp",
        }
    }
}

#[derive(serde::Serialize)]
pub struct SessionSummary {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub app_label: Option<String>,
    pub id: Id,
    pub source: String,
    pub created: Option<i64>,
    pub expires: i64,
    pub current: bool,
}

#[derive(serde::Serialize)]
pub struct LoginEvent {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub app_label: Option<String>,
    pub id: Id,
    pub occurred: i64,
    pub source: String,
    pub success: bool,
}

impl<S: Store> MailCore<S> {
    pub fn login(&self, login: &str, password: &str) -> Result<SessionToken> {
        self.login_from(login, password, SessionSource::Unknown)
    }

    pub fn login_from(
        &self,
        login: &str,
        password: &str,
        source: SessionSource,
    ) -> Result<SessionToken> {
        let login = super::normalize_recipient(login.trim()).map_err(|_| Error::Authentication)?.to_ascii_lowercase();
        let (principal, verifier) = match self.0.transaction(move |db| db.credential(&login)) {
            Ok(found) => found,
            Err(Error::Authentication) => {
                rmail_auth::verify_absent(password);
                return Err(Error::Authentication);
            }
            Err(error) => return Err(error),
        };
        let valid_password = rmail_auth::verify(password, &verifier);
        let mail_client = matches!(source, SessionSource::Imap | SessionSource::Smtp);
        let app_digest = (!valid_password
            && mail_client
            && password
                .strip_prefix(APP_PREFIX)
                .is_some_and(|s| s.len() == 64 && s.bytes().all(|b| b.is_ascii_hexdigit())))
        .then(|| SessionToken::from_bearer(password.to_owned()).digest());
        let token = SessionToken::generate();
        let digest = token.digest();
        let granted = self.0.transaction(move |db| {
            let app = match app_digest {
                Some(hash) => db.app_password_id(principal, &hash)?,
                None => None,
            };
            let mut granted = valid_password || app.is_some();
            if granted && mail_client {
                match db.owned_account(principal) {
                    Ok(_) => {}
                    Err(Error::Missing) => granted = false,
                    Err(error) => return Err(error),
                }
            }
            if granted {
                db.issue(principal, &verifier, &digest, source, app)?;
            }
            db.record_login(principal, source, granted, app)?;
            Ok(granted)
        })?;
        if granted {
            Ok(token)
        } else {
            Err(Error::Authentication)
        }
    }

    pub fn create_app_password(&self, session: &SessionToken, label: &str) -> Result<(Id, String)> {
        let label = label.trim();
        if label.is_empty() || label.len() > 128 || label.chars().any(char::is_control) {
            return Err(Error::Invalid);
        }
        let label = label.to_owned();
        let secret = format!("{APP_PREFIX}{}", SessionToken::generate().bearer());
        let digest = SessionToken::from_bearer(secret.clone()).digest();
        let id = self.authorized(session, move |db, p| {
            db.owned_account(p)?;
            db.create_app_password(p, &label, &digest)
        })?;
        Ok((id, secret))
    }

    pub fn app_passwords(&self, session: &SessionToken) -> Result<Vec<AppPassword>> {
        self.authorized(session, |db, p| {
            db.owned_account(p)?;
            db.app_passwords(p)
        })
    }

    pub fn revoke_app_password(&self, session: &SessionToken, id: Id) -> Result<()> {
        self.authorized(session, move |db, p| {
            db.owned_account(p)?;
            db.revoke_app_password(p, id)
        })
    }

    pub fn login_history(
        &self,
        session: &SessionToken,
        before: Id,
        limit: u16,
    ) -> Result<DirectoryPage<LoginEvent>> {
        directory::validate(before, limit)?;
        self.authorized(session, move |db, principal| {
            let items = db.login_history(principal, before, limit + 1)?;
            Ok(directory::page(items, limit, |event| event.id))
        })
    }

    pub fn active_sessions(
        &self,
        session: &SessionToken,
        after: Id,
        limit: u16,
    ) -> Result<DirectoryPage<SessionSummary>> {
        directory::validate(after, limit)?;
        let digest = session.digest();
        self.authorized(session, move |db, p| {
            let items = db.sessions(p, &digest, after, limit + 1)?;
            Ok(directory::page(items, limit, |s| s.id))
        })
    }

    pub fn validate_session(&self, session: &SessionToken) -> Result<()> {
        self.authorized(session, |_db, _principal| Ok(()))
    }

    pub fn revoke_session(&self, session: &SessionToken, id: Id) -> Result<()> {
        self.authorized(session, move |db, p| db.revoke_session(p, id))
    }

    pub fn logout(&self, session: &SessionToken) -> Result<()> {
        let digest = session.digest();
        self.0.transaction(move |db| db.revoke(&digest))
    }

    /// Reset a managed mailbox credential and revoke its sessions atomically.
    /// Return the acting principal for the administration audit event.
    pub fn reset_account_password(
        &self,
        session: &SessionToken,
        account: Id,
        replacement: &str,
    ) -> Result<Id> {
        let target = move |db: &dyn super::Records, actor| -> Result<Id> {
            super::manage_account(db, actor, account)?;
            let owner = db.account_owner(account)?;
            if !db.server_admin(actor)? {
                super::require(!db.server_admin(owner)? && !db.has_domain_grant(owner)?)?;
            }
            Ok(owner)
        };
        let previous =
            self.authorized(session, move |db, actor| db.verifier(target(db, actor)?))?;
        let next = password_hash(replacement)?;
        self.authorized(session, move |db, actor| {
            let owner = target(db, actor)?;
            db.replace_password(owner, &previous, &next)
                .map_err(|e| match e {
                    Error::Authentication => Error::Conflict,
                    other => other,
                })?;
            db.record_change(actor, super::AdminChange::PasswordReset(account))?;
            Ok(actor)
        })
    }

    pub fn change_admin_email(&self, session: &SessionToken, email: &str) -> Result<String> {
        let email = super::registration_email(email)?;
        self.authorized(session, move |db, actor| {
            super::require(db.server_admin(actor)?)?;
            db.set_admin_email(actor, &email)?;
            Ok(email)
        })
    }

    pub fn migrate_login_email_offline(&self, login: &str, email: &str) -> Result<()> {
        let login = login.trim().to_ascii_lowercase();
        let email = super::registration_email(email)?;
        self.0.transaction(move |db| db.migrate_login_email(&login, &email))
    }

    /// For local operators holding the exclusive data-directory lock.
    pub fn reset_password_offline(&self, login: &str, replacement: &str) -> Result<()> {
        let next = password_hash(replacement)?;
        let login = login.trim().to_ascii_lowercase();
        self.0.transaction(move |db| {
            let principal = db.recovery_principal(&login)?;
            let previous = db.verifier(principal)?;
            db.replace_password(principal, &previous, &next)
        })
    }

    pub fn withdraw(&self, session: &SessionToken, current: &str) -> Result<()> {
        let previous = self.authorized(session, |db, p| db.verifier(p))?;
        if !rmail_auth::verify(current, &previous) {
            return Err(Error::Denied);
        }
        self.authorized(session, move |db, p| {
            if db.verifier(p)? != previous {
                return Err(Error::Denied);
            }
            db.withdraw(p)
        })
    }

    pub fn change_password(
        &self,
        session: &SessionToken,
        current: &str,
        replacement: &str,
    ) -> Result<()> {
        let previous = self.authorized(session, |db, p| db.verifier(p))?;
        if !rmail_auth::verify(current, &previous) {
            return Err(Error::Denied);
        }
        let next = password_hash(replacement)?;
        self.authorized(session, move |db, p| {
            db.replace_password(p, &previous, &next)
        })
    }
}
