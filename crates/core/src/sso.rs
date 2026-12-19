//! OpenID Connect sign-in providers. The web layer runs the redirect flow;
//! this module keeps provider settings and turns a verified e-mail address into a session.
use super::{AdminChange, Error, Id, MailCore, Result, SessionSource, SessionToken, Store, require};
use serde::Serialize;

/// A provider as the sign-in screen shows it.
#[derive(Serialize)]
pub struct SsoChoice {
    pub id: Id,
    pub name: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub brand: Option<&'static str>,
}
/// A provider as administrators see it. The client secret is never returned.
#[derive(Serialize)]
pub struct SsoProviderView {
    pub id: Id,
    pub name: String,
    pub issuer: String,
    pub client_id: String,
}
/// Full settings for the redirect flow, including the client secret.
pub struct SsoProvider {
    pub id: Id,
    pub name: String,
    pub issuer: String,
    pub client_id: String,
    pub client_secret: String,
}
fn provider_brand(issuer: &str) -> Option<&'static str> {
    match issuer {
        "https://accounts.google.com" => Some("google"),
        "https://appleid.apple.com" => Some("apple"),
        "https://github.com" => Some("github"),
        _ => None,
    }
}

pub fn normalize_issuer(issuer: &str) -> Result<String> {
    let issuer = issuer.trim().trim_end_matches('/');
    provider_brand(issuer).ok_or(Error::Invalid)?;
    Ok(issuer.to_owned())
}
fn text(value: &str, max: usize) -> Result<String> {
    let value = value.trim();
    if value.is_empty() || value.len() > max || value.chars().any(char::is_control) {
        return Err(Error::Invalid);
    }
    Ok(value.to_owned())
}

impl<S: Store> MailCore<S> {
    /// Providers offered on the sign-in screen. Needs no session.
    pub fn sso_choices(&self) -> Result<Vec<SsoChoice>> {
        self.0.transaction(|db| {
            Ok(db
                .sso_providers()?
                .into_iter()
                .filter_map(|p| {
                    let brand = provider_brand(&p.issuer)?;
                    Some(SsoChoice { id: p.id, name: p.name, brand: Some(brand) })
                })
                .collect())
        })
    }
    /// Settings for one provider, for the redirect flow only. Needs no session.
    pub fn sso_provider(&self, id: Id) -> Result<SsoProvider> {
        self.0.transaction(move |db| {
            db.sso_providers()?
                .into_iter()
                .find(|p| p.id == id && provider_brand(&p.issuer).is_some())
                .ok_or(Error::Missing)
        })
    }
    pub fn saved_sso_secret(&self, session: &SessionToken, id: Id) -> Result<String> {
        self.authorized(session, move |db, principal| {
            require(db.server_admin(principal)?)?;
            db.sso_providers()?.into_iter().find(|provider| provider.id == id)
                .map(|provider| provider.client_secret).ok_or(Error::Missing)
        })
    }
    pub fn sso_settings(&self, session: &SessionToken) -> Result<Vec<SsoProviderView>> {
        self.authorized(session, |db, p| {
            require(db.server_admin(p)?)?;
            Ok(db
                .sso_providers()?
                .into_iter()
                .filter(|p| provider_brand(&p.issuer).is_some())
                .map(|p| SsoProviderView {
                    id: p.id,
                    name: p.name,
                    issuer: p.issuer,
                    client_id: p.client_id,
                })
                .collect())
        })
    }
    pub fn add_sso_provider(
        &self,
        session: &SessionToken,
        name: &str,
        issuer: &str,
        client_id: &str,
        client_secret: &str,
    ) -> Result<Id> {
        let provider = SsoProvider {
            id: 0,
            name: text(name, 64)?,
            issuer: normalize_issuer(issuer)?,
            client_id: text(client_id, 512)?,
            client_secret: text(client_secret, 1024)?,
        };
        self.authorized(session, move |db, p| {
            require(db.server_admin(p)?)?;
            let id = db.add_sso_provider(&provider)?;
            db.record_change(p, AdminChange::SsoProviderAdded(provider.name))?;
            Ok(id)
        })
    }
    pub fn remove_sso_provider(&self, session: &SessionToken, id: Id) -> Result<()> {
        self.authorized(session, move |db, p| {
            require(db.server_admin(p)?)?;
            let name = db.remove_sso_provider(id)?;
            db.record_change(p, AdminChange::SsoProviderRemoved(name))
        })
    }
    /// Opens a web session for the mail account whose address the provider verified.
    /// Accounts are never created here.
    pub fn sso_login(&self, email: &str) -> Result<SessionToken> {
        self.session_for_verified_email(email, false)
    }

    /// Google has verified a Gmail or managed Workspace address. Use the existing
    /// account login even when its owner has no mailbox or uses another mail domain.
    pub fn google_login(&self, email: &str) -> Result<SessionToken> {
        self.session_for_verified_email(email, true)
    }

    fn session_for_verified_email(&self, email: &str, allow_dashboard_login: bool) -> Result<SessionToken> {
        let login = email.trim().to_ascii_lowercase();
        if login.is_empty() || login.len() > 320 || !login.contains('@') {
            return Err(Error::Authentication);
        }
        let token = SessionToken::generate();
        let digest = token.digest();
        self.0.transaction(move |db| {
            let (principal, verifier) = db.credential(&login)?;
            if !(allow_dashboard_login && (db.tenant(principal)? || db.server_admin(principal)?)) {
                let account = db.owned_account(principal).map_err(|_| Error::Authentication)?;
                if !db.primary_address(account)?.eq_ignore_ascii_case(&login) {
                    return Err(Error::Authentication);
                }
            }
            db.issue(principal, &verifier, &digest, SessionSource::Web, None)?;
            db.record_login(principal, SessionSource::Web, true, None)
        })?;
        Ok(token)
    }
}
