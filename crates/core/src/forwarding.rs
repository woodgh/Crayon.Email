//! Local delivery and optional forwarding to a confirmed external mailbox.
use super::{
    Error, Id, MailCore, Records, Result, SessionToken, Store, normalize_recipient, valid_hostname,
};

/// Local part of the service address that sends account notices, such as forwarding codes.
const NOTICE_LOCAL_PART: &str = "support";

#[derive(Default, serde::Serialize)]
pub struct Destination {
    pub enabled: bool,
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub domain_verification_required: bool,
    pub verified: Option<String>,
    pub pending: Option<String>,
    pub expires_at: Option<i64>,
}

#[derive(Clone, Copy, Default)]
pub(super) struct ForwardingPolicy {
    pub(super) require_domain_proof: bool,
}

impl ForwardingPolicy {
    fn permits(&self, db: &dyn Records, account: Id) -> Result<bool> {
        Ok(!self.require_domain_proof
            || db
                .forwarding_ownership(db.account_domain(account)?)?
                .permitted)
    }

    fn authorize(&self, db: &dyn Records, account: Id) -> Result<()> {
        if self.permits(db, account)? {
            Ok(())
        } else {
            Err(Error::ForwardingDomainUnverified)
        }
    }
}

// Skip folding whitespace and balanced RFC 5322 comments around the keyword.
fn after_comments(mut value: &[u8]) -> Option<&[u8]> {
    loop {
        value = value.trim_ascii_start();
        let Some(comment) = value.strip_prefix(b"(") else {
            return Some(value);
        };
        let mut depth = 1;
        let mut bytes = comment.iter();
        while depth > 0 {
            match bytes.next()? {
                b'(' => depth += 1,
                b')' => depth -= 1,
                b'\\' => {
                    bytes.next()?;
                }
                _ => {}
            }
        }
        value = bytes.as_slice();
    }
}

fn submitted_manually(value: &[u8]) -> bool {
    let Some((keyword, tail)) = after_comments(value).and_then(|s| s.split_at_checked(2)) else {
        return false;
    };
    keyword.eq_ignore_ascii_case(b"no")
        && after_comments(tail).is_some_and(|rest| rest.is_empty() || rest.starts_with(b";"))
}

pub(super) fn can_forward(headers: &[u8]) -> bool {
    // A field includes continuation lines beginning with space or tab.
    let mut fields =
        headers.chunk_by(|left, right| *left != b'\n' || matches!(right, b' ' | b'\t'));
    !fields.any(|field| {
        let Some(index) = field.iter().position(|b| *b == b':') else {
            return false;
        };
        let name = field[..index].trim_ascii_end();
        if name.eq_ignore_ascii_case(b"Auto-Submitted") {
            return !submitted_manually(&field[index + 1..]);
        }
        name.eq_ignore_ascii_case(b"X-RMail-Forwarded")
    })
}

/// An author that did not pass DMARC and could gain authenticity by being forwarded.
enum AuthorRisk {
    Domain(String),
    /// Several From fields or authors in different domains.
    Malformed,
}

/// Track distinct local copies and remote deliveries for one SMTP envelope.
#[derive(Default)]
pub(super) struct LocalDelivery<'a> {
    headers: super::MailEnvelope,
    policy: ForwardingPolicy,
    sender: &'a str,
    forwardable: bool,
    author: Option<AuthorRisk>,
    quarantine: bool,
    content_score: u8,
    inboxes: std::collections::BTreeSet<Id>,
    remote: std::collections::BTreeSet<String>,
}

impl<'a> LocalDelivery<'a> {
    pub(super) fn new(
        policy: ForwardingPolicy,
        sender: &'a str,
        forwardable: bool,
        dmarc: Option<&super::DmarcCheck>,
        content_score: u8,
        headers: super::MailEnvelope,
    ) -> Self {
        let author = dmarc.and_then(|check| match (&check.status, &check.domain) {
            (super::DmarcStatus::Pass, _) => None,
            (_, Some(domain)) => Some(AuthorRisk::Domain(domain.clone())),
            (super::DmarcStatus::PermanentError, None) => Some(AuthorRisk::Malformed),
            _ => None,
        });
        Self {
            policy,
            sender,
            forwardable,
            headers,
            author,
            content_score,
            quarantine: dmarc.is_some_and(|check| {
                check.status == super::DmarcStatus::Fail
                    && matches!(check.policy.as_deref(), Some("quarantine" | "reject"))
            }),
            ..Self::default()
        }
    }

    /// Forwarded copies leave with this server's envelope sender for a hosted domain. A message
    /// that claims a hosted author without passing DMARC would then authenticate at the
    /// destination as that tenant, so it stays in the local inbox instead.
    fn forged_local_author(&self, db: &dyn Records) -> Result<bool> {
        Ok(match &self.author {
            None => false,
            Some(AuthorRisk::Malformed) => true,
            Some(AuthorRisk::Domain(domain)) => db.hosted_domain(domain)?,
        })
    }

    pub(super) fn enqueue_direct(
        &mut self,
        db: &dyn Records,
        principal: Id,
        original: &str,
        address: String,
    ) -> Result<()> {
        db.enqueue(principal, original, self.sender, &address)?;
        self.remote.insert(address);
        Ok(())
    }

    pub(super) fn append(
        &mut self,
        db: &dyn Records,
        inbox: Id,
        original: &str,
        bytes: i64,
    ) -> Result<()> {
        if !self.inboxes.insert(inbox) {
            return Ok(());
        }
        let sender = self.sender.to_ascii_lowercase();
        let folder = db.filter_inbox(inbox, &sender, &self.headers, self.quarantine, self.content_score)?;
        db.append(folder, original, bytes)?;
        let owner = db.mailbox_owner(inbox)?;
        let account = db.owned_account(owner)?;
        db.count_account_traffic(account, true, folder != inbox)?;
        if folder != inbox {
            db.count_spam_delivery(inbox)?;
            return Ok(());
        }
        if !self.forwardable || self.forged_local_author(db)? {
            return Ok(());
        }
        let route = db.destination(account)?;
        if let Some(target) = route.verified.filter(|_| route.enabled)
            && self.policy.permits(db, account)?
        {
            let (_, domain) = target.rsplit_once('@').ok_or(Error::Integrity)?;
            if !db.hosted_domain(domain)? && self.remote.insert(target.clone()) {
                db.charge_submission(owner, 1)?;
                db.enqueue(owner, original, &db.primary_address(account)?, &target)?;
                db.mark_forwarded(original, &target, self.sender)?;
            }
        }
        Ok(())
    }
}

pub trait DestinationRecords {
    fn set_forward_route(&self, account: Id, destination: Option<&str>) -> Result<()>;
    fn mark_forwarded(&self, original: &str, recipient: &str, sender: &str) -> Result<()>;
    fn destination(&self, account: Id) -> Result<Destination>;
    fn request_destination(&self, account: Id, address: &str, digest: &[u8]) -> Result<()>;
    fn cancel_destination_request(&self, account: Id, address: &str) -> Result<()>;
    fn clear_destination(&self, account: Id) -> Result<()>;
    fn confirm_destination(&self, account: Id, digest: &[u8]) -> Result<()>;
}

impl<S: Store> MailCore<S> {
    pub fn require_verified_forwarding_domain(mut self, required: bool) -> Self {
        self.2 = ForwardingPolicy {
            require_domain_proof: required,
        };
        self
    }

    pub fn destination(&self, session: &SessionToken) -> Result<Destination> {
        self.destination_for(session, None)
    }

    pub fn destination_for(&self, session: &SessionToken, target: Option<Id>) -> Result<Destination> {
        let policy = self.2;
        self.authorized(session, move |db, actor| {
            let account = forwarding_account(db, actor, target)?;
            let mut destination = db.destination(account)?;
            destination.domain_verification_required = !policy.permits(db, account)?;
            destination.enabled &= !destination.domain_verification_required;
            Ok(destination)
        })
    }

    pub fn request_destination(&self, session: &SessionToken, address: &str) -> Result<()> {
        self.request_destination_for(session, None, address)
    }

    /// Sends the confirmation code for a new forwarding destination.
    pub fn request_destination_for(&self, session: &SessionToken, target: Option<Id>, address: &str) -> Result<()> {
        let address = normalize_recipient(address.trim())?;
        let (_, domain) = address.rsplit_once('@').ok_or(Error::Invalid)?;
        if address.len() > 254 || !valid_hostname(domain) || !domain.contains('.') {
            return Err(Error::Invalid);
        }
        let domain = domain.to_string();
        let policy = self.2;
        let (sender, service) = self.authorized(session, move |db, actor| {
            let account = forwarding_account(db, actor, target)?;
            policy.authorize(db, account)?;
            Ok((db.primary_address(account)?, db.service_dns()?))
        })?;
        let code = SessionToken::generate();
        let hash = code.digest();
        let date = httpdate::fmt_http_date(std::time::SystemTime::now()).replace("GMT", "+0000");
        // The notice comes from the service, not the customer's domain: that domain may only
        // receive so far, and mail it sends unauthenticated would not arrive.
        let from = service
            .as_ref()
            .map_or_else(|| sender.clone(), |service| format!("{NOTICE_LOCAL_PART}@{}", service.domain));
        // The link uses the operator-configured service domain, never a client-supplied origin.
        let link = service.map_or_else(String::new, |service| {
            format!(
                "Or open this link while signed in:\r\nhttps://{}/?forward-code={}\r\n",
                service.domain,
                code.bearer()
            )
        });
        let message = format!(
            "Return-Path: <{from}>\r\nFrom: <{from}>\r\nTo: <{address}>\r\nDate: {date}\r\nSubject: Confirm forwarding for {sender}\r\nAuto-Submitted: auto-generated\r\nContent-Type: text/plain; charset=us-ascii\r\n\r\nMail sent to {sender} will be forwarded to this address once you confirm.\r\nEnter this code in that account within 30 minutes:\r\n{}\r\n{link}If you did not request this, you can ignore this message.\r\n",
            code.bearer()
        );
        let staged = self.0.stage(message.as_bytes())?;
        let digest = session.digest();
        self.0.publish(staged, move |db, original, _| {
            let actor = db.principal(&digest)?;
            let account = forwarding_account(db, actor, target)?;
            if db.primary_address(account)? != sender || db.hosted_domain(&domain)? {
                return Err(Error::Invalid);
            }
            policy.authorize(db, account)?;
            db.request_destination(account, &address, &hash)?;
            let owner = db.account_owner(account)?;
            db.charge_submission(owner, 1)?;
            db.enqueue(owner, original, &from, &address)
        })
    }

    pub fn set_forward_route(&self, session: &SessionToken, address: Option<String>) -> Result<()> {
        self.set_forward_route_for(session, None, address)
    }

    pub fn set_forward_route_for(&self, session: &SessionToken, target: Option<Id>, address: Option<String>) -> Result<()> {
        let policy = self.2;
        self.authorized(session, move |db, actor| {
            let account = forwarding_account(db, actor, target)?;
            if address.is_some() {
                policy.authorize(db, account)?;
            }
            db.set_forward_route(account, address.as_deref())
        })
    }

    pub fn cancel_destination_request(&self, session: &SessionToken, address: String) -> Result<()> {
        self.cancel_destination_request_for(session, None, address)
    }

    pub fn cancel_destination_request_for(&self, session: &SessionToken, target: Option<Id>, address: String) -> Result<()> {
        self.authorized(session, move |db, actor| {
            db.cancel_destination_request(forwarding_account(db, actor, target)?, &address)
        })
    }

    pub fn clear_destination(&self, session: &SessionToken) -> Result<()> {
        self.clear_destination_for(session, None)
    }

    pub fn clear_destination_for(&self, session: &SessionToken, target: Option<Id>) -> Result<()> {
        self.authorized(session, move |db, actor| {
            db.clear_destination(forwarding_account(db, actor, target)?)
        })
    }

    pub fn confirm_destination(&self, session: &SessionToken, code: String) -> Result<()> {
        self.confirm_destination_for(session, None, code)
    }

    pub fn confirm_destination_for(&self, session: &SessionToken, target: Option<Id>, code: String) -> Result<()> {
        if code.len() != 64 || !code.bytes().all(|ch| ch.is_ascii_hexdigit()) {
            return Err(Error::Invalid);
        }
        let digest = SessionToken::from_bearer(code).digest();
        let policy = self.2;
        self.authorized(session, move |db, actor| {
            let account = forwarding_account(db, actor, target)?;
            policy.authorize(db, account)?;
            db.confirm_destination(account, &digest)
        })
    }
}

fn forwarding_account(db: &dyn Records, actor: Id, target: Option<Id>) -> Result<Id> {
    match target {
        Some(account) => {
            super::require_web_mail_creator(db, actor, account)?;
            Ok(account)
        }
        None => db.owned_account(actor),
    }
}
