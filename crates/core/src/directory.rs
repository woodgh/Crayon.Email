//! Administrative directory metadata. Mailbox access is authorized separately.
use super::{AdminChange, Error, Id, MailCore, Result, SessionToken, Store, manage, require};
use serde::Serialize;

#[derive(Serialize)]
pub struct RegisteredUser {
    pub id: Id,
    pub login: String,
    pub email: Option<String>,
    pub enabled: bool,
}

#[derive(Serialize)]
pub struct AdminRoles {
    pub login: String,
    pub server_admin: bool,
    pub domain_admin: bool,
    pub has_mailbox: bool,
    pub client_mail_only: bool,
    /// Signed up from the sign-in screen: may add domains of its own.
    pub tenant: bool,
}
#[derive(Serialize)]
pub struct DomainSummary {
    pub id: Id,
    pub name: String,
    pub description: String,
    pub active: bool,
    pub quota: i64,
    pub daily_limit: i64,
    pub sent_today: i64,
    pub used: i64,
    pub account_count: i64,
    pub membership: String,
    pub mail_hostname: Option<String>,
    pub ownership_verified_at: Option<i64>,
}
/// Shortest password accepted by self-service sign-up, in characters.
pub const SIGNUP_PASSWORD_MIN: usize = 12;
#[derive(Serialize)]
pub struct AccountSummary {
    pub invited: bool,
    pub can_use_web_mail: bool,
    pub can_reset_password: bool,
    pub id: Id,
    pub address: String,
    pub active: bool,
    pub quota: i64,
    pub daily_limit: i64,
    pub sent_today: i64,
    pub used: i64,
}
#[derive(Serialize)]
pub struct AccountDeletionPreview {
    pub aliases: i64,
    pub catch_all: bool,
    pub address: String,
    pub folders: i64,
    pub messages: i64,
    pub drafts: i64,
    pub outstanding_deliveries: i64,
}
#[derive(Serialize)]
pub struct Administrator {
    pub id: Id,
    pub address: String,
}
#[derive(Serialize)]
pub struct DirectoryPage<T, Cursor = Id> {
    pub items: Vec<T>,
    pub next: Option<Cursor>,
}
pub(super) fn page<T, Cursor>(
    mut items: Vec<T>,
    limit: u16,
    id: impl Fn(&T) -> Cursor,
) -> DirectoryPage<T, Cursor> {
    let next = if items.len() > usize::from(limit) {
        items.truncate(usize::from(limit));
        items.last().map(id)
    } else {
        None
    };
    DirectoryPage { items, next }
}
pub(super) fn validate(after: Id, limit: u16) -> Result<()> {
    if after < 0 || !(1..=200).contains(&limit) {
        return Err(Error::Invalid);
    }
    Ok(())
}

fn signup_proof(challenge: &SessionToken, code: &str) -> ([u8; 32], [u8; 32]) {
    let verifier = SessionToken::from_bearer(format!("{}:{code}", challenge.bearer())).digest();
    (challenge.digest(), verifier)
}

fn create_signup_tenant(db: &dyn super::Records, login: String, verifier: &str) -> Result<Id> {
    let tenant = db.create_tenant(&login, verifier)?;
    db.record_change(tenant, AdminChange::TenantCreated(login))?;
    Ok(tenant)
}

pub(super) const SIGNUP_SENDER: &str = "support@crayon.email";
const SIGNUP_SUBJECT: &str = "Crayon Email verification code";

fn legacy_signup_code_body(code: &str) -> String {
    format!("Crayon Email 가입 인증 코드: {code}\r\nVerification code: {code} (valid for 10 minutes).\r\n")
}

/// Old signup originals lacked the local envelope line. Recognize only the exact
/// generated format, bound to the envelope recipient, after original verification.
pub(super) fn is_legacy_signup_tail(tail: &str, recipient: &str) -> bool {
    let Some(rest) = tail.strip_prefix(&format!("To: <{recipient}>\r\nDate: ")) else { return false };
    let Some((date, rest)) = rest.split_once("\r\n") else { return false };
    if date.contains(['\r','\n']) || httpdate::parse_http_date(&date.replace("+0000", "GMT")).is_err() { return false; }
    let headers = format!("Subject: {SIGNUP_SUBJECT}\r\nAuto-Submitted: auto-generated\r\nContent-Type: text/plain; charset=utf-8\r\n\r\n");
    let Some(body) = rest.strip_prefix(&headers) else { return false };
    let Some(code) = body.strip_prefix("Crayon Email 가입 인증 코드: ").and_then(|v| v.get(..6)) else { return false };
    code.bytes().all(|b| b.is_ascii_digit()) && body == legacy_signup_code_body(code)
}

impl<S: Store> MailCore<S> {
    pub fn send_signup_code(&self, login: &str, challenge: &SessionToken, code: &str) -> Result<()> {
        let address = super::registration_email(login)?;
        if self.setup_required()? { return Err(Error::Denied); }
        if code.len() != 6 || !code.bytes().all(|digit| digit.is_ascii_digit()) {
            return Err(Error::Invalid);
        }
        let mut message = format!("Return-Path: <{SIGNUP_SENDER}>\r\n").into_bytes();
        mail_builder::MessageBuilder::new()
            .from(("Crayon Email", SIGNUP_SENDER))
            .to(address.as_str())
            .subject(SIGNUP_SUBJECT)
            .message_id(format!("{}@crayon.email", SessionToken::generate().bearer()))
            .header("Auto-Submitted", mail_builder::headers::text::Text::new("auto-generated"))
            .text_body(format!("Verify your email to finish signing up.\r\n\r\nVerification code: {code} (valid for 10 minutes).\r\n"))
            .html_body(include_str!("signup_code.html").replace("{{CODE}}", code))
            .write_to(&mut message)
            .map_err(|_| Error::Storage)?;
        let (challenge, verifier) = signup_proof(challenge, code);
        let staged = self.0.stage(message.as_slice())?;
        self.0.publish(staged, move |db, original, bytes| {
            db.save_signup_code(&address, &challenge, &verifier)?;
            let owner = db.signup_mail_owner()?;
            let (_, domain) = address.rsplit_once('@').ok_or(Error::Invalid)?;
            if db.verified_signup_domain(domain)? {
                let inbox = db.local_inbox(&address, super::InboxLookup::Recipient)?;
                db.append(inbox, original, bytes)?;
                return Ok(());
            }
            db.enqueue(owner, original, SIGNUP_SENDER, &address)
        })
    }

    pub fn complete_signup(&self, login: &str, password: &str, challenge: &SessionToken, code: &str) -> Result<Id> {
        if code.len() != 6 || !code.bytes().all(|digit| digit.is_ascii_digit()) { return Err(Error::Authentication); }
        let email = super::registration_email(login)?;
        if password.chars().count() < SIGNUP_PASSWORD_MIN { return Err(Error::Invalid); }
        let password = password.to_owned();
        let (challenge, verifier) = signup_proof(challenge, code);
        self.0.transaction(move |db| {
            if db.setup_required()? { return Err(Error::Denied); }
            // Commit failed attempts, but roll back consumption if tenant creation fails.
            if !db.consume_signup_code(&email, &challenge, &verifier)? { return Ok(None); }
            let hash = super::password_hash(&password)?;
            create_signup_tenant(db, email, &hash).map(Some)
        })?.ok_or(Error::Authentication)
    }

    pub fn begin_cloud_link(&self, session: &SessionToken) -> Result<(String, SessionToken)> {
        let ticket = SessionToken::generate();
        let digest = ticket.digest();
        let source = session.digest();
        let id = self.authorized(session, move |db,p| {
            require(db.tenant(p)? && !db.server_admin(p)?)?;
            let id = db.billing_customer_id(p)?;
            db.save_cloud_link(&source, &digest)?;
            Ok(id)
        })?;
        Ok((id,ticket))
    }

    /// Opens a tenant-only session for an identity authenticated by the configured SaaS gateway.
    pub fn cloud_session(&self, id: String, email: &str, token: SessionToken, link: Option<SessionToken>) -> Result<()> {
        let email = super::registration_email(email)?;
        if id.len() != 32 || !id.bytes().all(|c| c.is_ascii_hexdigit()) { return Err(Error::Invalid); }
        self.0.transaction(move |db| {
            if db.setup_required()? { return Err(Error::Denied); }
            let linked = if let Some(ticket) = link {
                let p = db.take_cloud_link(&ticket.digest())?;
                require(db.billing_customer_id(p)? == id && db.principal_login(p)?.eq_ignore_ascii_case(&email))?;
                Some(p)
            } else { None };
            let principal = match db.cloud_identity(&id)? {
                Some(Some(principal)) => { require(linked.is_none_or(|p| p == principal))?; principal },
                Some(None) => return Err(Error::Denied),
                None => {
                    let principal = match linked {
                        Some(p) => p,
                        None => {
                            let verifier = super::password_hash(SessionToken::generate().bearer())?;
                            create_signup_tenant(db, email, &verifier)?
                        }
                    };
                    db.bind_cloud_identity(&id, principal)?;
                    principal
                }
            };
            require(db.tenant(principal)? && !db.server_admin(principal)?)?;
            let digest = token.digest();
            db.issue(principal, &db.verifier(principal)?, &digest, super::SessionSource::Web, None)?;
            db.extend_cloud_session(&digest)?;
            db.record_login(principal, super::SessionSource::Web, true, None)
        })
    }

    pub fn sign_up(&self, login: &str, password: &str) -> Result<Id> {
        self.sign_up_with_domain(login, password, None, false)
    }

    pub fn sign_up_with_domain(&self, login: &str, password: &str, domain: Option<&str>, proven: bool) -> Result<Id> {
        if password.chars().count() < SIGNUP_PASSWORD_MIN {
            return Err(Error::Invalid);
        }
        let login = super::registration_email(login)?;
        let domain = domain.map(|name| name.trim().trim_end_matches('.').to_ascii_lowercase());
        if let Some(name) = &domain {
            let (local, suffix) = login.rsplit_once('@').ok_or(Error::Invalid)?;
            if !super::valid_hostname(name) || suffix != name || super::normalize_local(local)? != local {
                return Err(Error::Invalid);
            }
        }
        let verifier = super::password_hash(password)?;
        self.0.transaction(move |db| {
            if db.setup_required()? {
                return Err(Error::Denied);
            }
            let tenant = db.create_tenant(&login, &verifier)?;
            db.record_change(tenant, AdminChange::TenantCreated(login))?;
            if let Some(name) = domain {
                let id = super::create_claimed_domain(db, tenant, &name, 0, "", proven)?;
                db.register_domain_owner(tenant, id, true)?;
                db.record_change(tenant, AdminChange::DomainCreated(id))?;
                super::attach_matching_mailbox(db, tenant, id, &name)?.ok_or(Error::Conflict)?;
                db.set_dns_settings(id, &super::DnsSettings {
                    hostname: "mail.crayon.email".into(), ipv4: None, ipv6: None, ipv6_confirmed: false,
                })?;
                db.dkim_records(id, true)?;
            }
            Ok(tenant)
        })
    }
    pub fn reset_registered_data(&self, token: &SessionToken) -> Result<()> {
        self.authorized(token, |db, actor| {
            require(db.server_admin(actor)?)?;
            db.reset_registered_data(actor)
        })
    }
    pub fn registered_users(&self, token: &SessionToken) -> Result<Vec<String>> {
        self.authorized(token, |db, actor| {
            require(db.server_admin(actor)?)?;
            db.registered_users()
        })
    }
    pub fn registered_user_details(&self, token: &SessionToken) -> Result<Vec<RegisteredUser>> {
        self.authorized(token, |db, actor| {
            require(db.server_admin(actor)?)?;
            db.registered_user_details()
        })
    }
    pub fn manage_registered_user(&self, token: &SessionToken, id: Id, enabled: Option<bool>) -> Result<()> {
        self.authorized(token, move |db, actor| {
            require(db.server_admin(actor)? && db.tenant(id)? && !db.server_admin(id)?)?;
            match enabled {
                Some(active) => db.set_tenant_enabled(id, active),
                None => db.withdraw(id),
            }
        })
    }
    pub fn domain_favicon(
        &self,
        token: &SessionToken,
        domain: Id,
    ) -> Result<(String, Option<Vec<u8>>)> {
        self.authorized(token, move |db, actor| {
            manage(db, actor, domain)?;
            Ok((db.domain_name(domain)?, db.cached_favicon(domain)?))
        })
    }
    pub fn cache_domain_favicon(
        &self,
        token: &SessionToken,
        domain: Id,
        name: String,
        image: Vec<u8>,
    ) -> Result<()> {
        self.authorized(token, move |db, actor| {
            manage(db, actor, domain)?;
            require(db.domain_name(domain)? == name)?;
            db.save_favicon(domain, &image)
        })
    }
    pub fn account_deletion_preview(
        &self,
        token: &SessionToken,
        account: Id,
    ) -> Result<AccountDeletionPreview> {
        self.authorized(token, move |db, actor| {
            super::manage_account(db, actor, account)?;
            db.account_deletion_preview(account)
        })
    }
    pub fn ensure_personal_mailbox(&self, token: &SessionToken, domain: Id) -> Result<()> {
        self.authorized(token, move |db, actor| {
            manage(db, actor, domain)?;
            match db.owned_account(actor) {
                Ok(_) => return Ok(()),
                Err(Error::Missing) => {}
                Err(other) => return Err(other),
            }
            let login = db.principal_login(actor)?;
            let raw_local = login.split('@').next().unwrap_or("admin");
            let local = super::normalize_local(raw_local).unwrap_or_else(|_| "admin".to_owned());
            super::attach_mailbox(db, actor, domain, &local)
        })
    }
    pub fn billing_customer(&self, token: &SessionToken) -> Result<(String, String)> {
        self.authorized(token, |db, actor| {
            require(!db.server_admin(actor)?)?;
            Ok((db.billing_customer_id(actor)?, db.principal_login(actor)?))
        })
    }
    pub fn admin_roles(&self, token: &SessionToken) -> Result<AdminRoles> {
        self.authorized(token, |db, actor| {
            let (has_mailbox, client_mail_only) = match db.owned_account(actor) {
                Ok(account) => (true, !db.created_web_mail(account, actor)?),
                Err(Error::Missing) => (false, false),
                Err(other) => return Err(other),
            };
            Ok(AdminRoles {
                login: db.principal_login(actor)?,
                server_admin: db.server_admin(actor)?,
                domain_admin: db.has_domain_grant(actor)?,
                has_mailbox,
                client_mail_only,
                tenant: db.tenant(actor)?,
            })
        })
    }
    pub fn managed_domains(
        &self,
        token: &SessionToken,
        after: Id,
        limit: u16,
    ) -> Result<DirectoryPage<DomainSummary>> {
        validate(after, limit)?;
        self.authorized(token, move |db, actor| {
            let server_admin = db.server_admin(actor)?;
            require(server_admin || db.has_domain_grant(actor)? || db.tenant(actor)?)?;
            let rows = db.domain_directory(actor, after, limit + 1)?;
            Ok(page(rows, limit, |r| r.id))
        })
    }
    pub fn domain_accounts(
        &self,
        token: &SessionToken,
        domain: Id,
        after: Id,
        limit: u16,
    ) -> Result<DirectoryPage<AccountSummary>> {
        validate(after, limit)?;
        self.authorized(token, move |db, actor| {
            manage(db, actor, domain)?;
            db.domain_exists(domain)?;
            let rows = db.account_directory(domain, actor, db.server_admin(actor)?, after, limit + 1)?;
            Ok(page(rows, limit, |r| r.id))
        })
    }
    pub fn domain_administrators(
        &self,
        token: &SessionToken,
        domain: Id,
        after: Id,
        limit: u16,
    ) -> Result<DirectoryPage<Administrator>> {
        validate(after, limit)?;
        self.authorized(token, move |db, actor| {
            require(db.server_admin(actor)?)?;
            db.domain_exists(domain)?;
            Ok(page(
                db.administrator_directory(domain, after, limit + 1)?,
                limit,
                |r| r.id,
            ))
        })
    }
    pub fn revoke_domain_admin(&self, token: &SessionToken, domain: Id, account: Id) -> Result<()> {
        self.authorized(token, move |db, actor| {
            require(db.server_admin(actor)?)?;
            db.domain_exists(domain)?;
            db.remove_grant(actor, db.account_owner(account)?, domain)
        })
    }
}
