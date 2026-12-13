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
/// Full settings for the redirect flow, including the client secret. Stays on the server.
pub struct SsoProvider {
    pub id: Id,
    pub name: String,
    pub issuer: String,
    pub client_id: String,
    pub client_secret: String,
}
/// Normalizes an issuer URL: `https://` only, no query or fragment, no trailing slash.
pub fn normalize_issuer(issuer: &str) -> Result<String> {
    let issuer = issuer.trim().trim_end_matches('/');
    let rest = issuer.strip_prefix("https://").ok_or(Error::Invalid)?;
    if rest.is_empty()
        || issuer.len() > 512
        || issuer.contains(['?', '#', ' '])
        || issuer.chars().any(char::is_control)
    {
        return Err(Error::Invalid);
    }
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
                .map(|p| SsoChoice {
                    id: p.id,
                    name: p.name,
                    brand: match p.issuer.as_str() {
                        "https://accounts.google.com" => Some("google"),
                        "https://github.com" => Some("github"),
                        _ => None,
                    },
                })
                .collect())
        })
    }
    /// Settings for one provider, for the redirect flow only. Needs no session.
    pub fn sso_provider(&self, id: Id) -> Result<SsoProvider> {
        self.0.transaction(move |db| {
            db.sso_providers()?
                .into_iter()
                .find(|p| p.id == id)
                .ok_or(Error::Missing)
        })
    }
    pub fn sso_settings(&self, session: &SessionToken) -> Result<Vec<SsoProviderView>> {
        self.authorized(session, |db, p| {
            require(db.server_admin(p)?)?;
            Ok(db
                .sso_providers()?
                .into_iter()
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
    /// Accounts are never created here. Accounts with an authenticator code must sign in
    /// with their password, so SSO cannot skip that second step.
    pub fn sso_login(&self, email: &str) -> Result<SessionToken> {
        let login = email.trim().to_ascii_lowercase();
        if login.is_empty() || login.len() > 320 || !login.contains('@') {
            return Err(Error::Authentication);
        }
        let token = SessionToken::generate();
        let digest = token.digest();
        self.0.transaction(move |db| {
            let (principal, verifier) = db.credential(&login)?;
            db.owned_account(principal)
                .map_err(|_| Error::Authentication)?;
            if db.two_factor(principal)?.is_some() {
                return Err(Error::FactorRequired);
            }
            db.issue(principal, &verifier, &digest, SessionSource::Web, None)?;
            db.record_login(principal, SessionSource::Web, true, None)
        })?;
        Ok(token)
    }
}
