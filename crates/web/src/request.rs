use super::{Api, ApiError};
use axum::{
    extract::{Query, rejection::QueryRejection},
    http::StatusCode,
};
use rmail_core::Id;
use serde::Deserialize;
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Page<Cursor = Id> {
    #[serde(default)]
    pub after: Cursor,
    #[serde(default = "default_limit")]
    pub limit: u16,
}
pub(super) fn default_limit() -> u16 {
    50
}
pub(super) type Pagination<Cursor = Id> = Result<Query<Page<Cursor>>, QueryRejection>;
pub(super) fn page<T>(q: Result<Query<T>, QueryRejection>) -> Api<T> {
    q.map(|Query(p)| p)
        .map_err(|_| ApiError(StatusCode::BAD_REQUEST, "invalid_page"))
}
pub(super) fn id(raw: &str, error: &'static str) -> Api<Id> {
    raw.parse::<Id>()
        .ok()
        .filter(|n| *n > 0)
        .ok_or(ApiError(StatusCode::BAD_REQUEST, error))
}

/// The configured immediate proxy must OVERWRITE X-Real-IP on every request.
pub(super) fn client_ip(
    peer: std::net::IpAddr,
    headers: &axum::http::HeaderMap,
) -> Api<std::net::IpAddr> {
    let Some(proxy) = std::env::var_os("CRAYON_TRUSTED_PROXY_IP") else {
        return Ok(peer);
    };
    let trusted: std::net::IpAddr = proxy.to_str().and_then(|s| s.parse().ok()).ok_or(ApiError(
        StatusCode::SERVICE_UNAVAILABLE,
        "invalid_proxy_configuration",
    ))?;
    forwarded_client(peer, trusted, headers)
}

fn forwarded_client(
    peer: std::net::IpAddr,
    trusted: std::net::IpAddr,
    headers: &axum::http::HeaderMap,
) -> Api<std::net::IpAddr> {
    if peer != trusted {
        return Ok(peer);
    }
    let mut values = headers.get_all("x-real-ip").iter();
    let ip = values
        .next()
        .and_then(|v| v.to_str().ok())
        .and_then(|v| v.parse().ok());
    ip.filter(|_| values.next().is_none())
        .ok_or(ApiError(StatusCode::BAD_REQUEST, "invalid_client_address"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::http::{HeaderMap, HeaderValue};

    #[test]
    fn only_the_configured_peer_can_supply_one_real_ip() {
        let peer = "192.0.2.1".parse().unwrap();
        let trusted = "192.0.2.2".parse().unwrap();
        let mut headers = HeaderMap::new();
        assert!(forwarded_client(trusted, trusted, &headers).is_err());
        headers.insert("x-real-ip", HeaderValue::from_static("192.0.2.3"));
        assert_eq!(forwarded_client(peer, trusted, &headers).ok(), Some(peer));
        assert_eq!(
            forwarded_client(trusted, trusted, &headers).ok(),
            "192.0.2.3".parse().ok()
        );
        headers.append("x-real-ip", HeaderValue::from_static("192.0.2.4"));
        assert!(forwarded_client(trusted, trusted, &headers).is_err());
    }
}
