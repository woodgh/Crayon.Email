//! Polar billing credentials. Server administrators save them from the settings screen;
//! the web layer reads them to talk to Polar. The settings listing omits the access token.
use super::{AdminChange, Error, MailCore, Result, SessionToken, Store, require};
use serde::{Deserialize, Serialize};

/// Credentials for the Polar API.
#[derive(Serialize, Deserialize, Clone)]
pub struct BillingSettings {
    pub access_token: String,
    pub product_id: String,
}

/// What administrators see: the product and whether a token is saved, never the token.
#[derive(Serialize)]
pub struct BillingSettingsView {
    pub token_saved: bool,
    pub product_id: String,
}

fn field(value: &str, limit: usize) -> Result<String> {
    let value = value.trim();
    if value.is_empty() || value.len() > limit || value.chars().any(char::is_whitespace) {
        return Err(Error::Invalid);
    }
    Ok(value.to_owned())
}

fn decode(stored: Option<String>) -> Result<Option<BillingSettings>> {
    stored
        .map(|json| serde_json::from_str(&json).map_err(|_| Error::Invalid))
        .transpose()
}

impl<S: Store> MailCore<S> {
    /// The saved credentials, for the billing endpoints. Callers authorize the request first.
    pub fn billing_settings(&self) -> Result<Option<BillingSettings>> {
        self.0.transaction(|db| decode(db.billing_settings()?))
    }

    pub fn billing_settings_view(&self, session: &SessionToken) -> Result<BillingSettingsView> {
        self.authorized(session, |db, actor| {
            require(db.server_admin(actor)?)?;
            let saved = decode(db.billing_settings()?)?;
            Ok(BillingSettingsView {
                token_saved: saved.is_some(),
                product_id: saved.map(|s| s.product_id).unwrap_or_default(),
            })
        })
    }

    /// Saves the product and, when given, a new token. Without a new token the saved one is kept.
    pub fn set_billing_settings(
        &self,
        session: &SessionToken,
        access_token: Option<&str>,
        product_id: &str,
    ) -> Result<()> {
        let product_id = field(product_id, 64)?;
        let access_token = access_token
            .filter(|t| !t.trim().is_empty())
            .map(|t| field(t, 512))
            .transpose()?;
        self.authorized(session, move |db, actor| {
            require(db.server_admin(actor)?)?;
            let access_token = match access_token {
                Some(token) => token,
                None => {
                    decode(db.billing_settings()?)?
                        .ok_or(Error::Invalid)?
                        .access_token
                }
            };
            let json = serde_json::to_string(&BillingSettings {
                access_token,
                product_id,
            })
            .map_err(|_| Error::Invalid)?;
            db.set_billing_settings(Some(&json))?;
            db.record_change(actor, AdminChange::BillingSettingsChanged)
        })
    }

    pub fn clear_billing_settings(&self, session: &SessionToken) -> Result<()> {
        self.authorized(session, |db, actor| {
            require(db.server_admin(actor)?)?;
            db.set_billing_settings(None)?;
            db.record_change(actor, AdminChange::BillingSettingsChanged)
        })
    }
}
