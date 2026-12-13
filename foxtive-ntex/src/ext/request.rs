use foxtive::prelude::{AppMessage, AppResult};
use ntex::http::header;
use ntex::util::Bytes;
use ntex::web::HttpRequest;
use serde::de::DeserializeOwned;
use serde_json::{Map, Value, json};
use std::net::{IpAddr, SocketAddr};
use std::sync::Arc;
use tracing::debug;

const X_REAL_IP: header::HeaderName = header::HeaderName::from_static("x-real-ip");
const X_FORWARDED_FOR: header::HeaderName = header::HeaderName::from_static("x-forwarded-for");

use crate::http::extractors::ClientInfo;
use foxtive::App;
use foxtive::tokio::Tokio;

#[allow(dead_code)]
pub trait RequestExt {
    /// Get an owned `Arc<App>` from the request.
    ///
    /// Requires that `Arc<App>` was registered as ntex state via `.state(app.clone())`.
    fn app(&self) -> AppResult<Arc<App>>;

    /// Get a reference to the [`Tokio`] runtime from the application.
    ///
    /// Shorthand for `req.app()?.tokio()`.
    ///
    /// Requires that `Arc<App>` was registered as ntex state via `.state(app.clone())`.
    ///
    /// [`Tokio`]: foxtive::tokio::Tokio
    fn tokio(&self) -> AppResult<&Tokio>;

    /// Get a service from the DI container.
    ///
    /// Shorthand for `req.app()?.require::<T>()`.
    fn service<T: Send + Sync + 'static>(&self) -> AppResult<Arc<T>>;

    #[cfg(feature = "database")]
    fn db_pool(&self) -> foxtive::prelude::AppResult<&foxtive::database::DBPool>;

    fn client_info(&self) -> ClientInfo;

    fn get_headers(&self) -> Map<String, Value>;

    fn json<T: DeserializeOwned>(bytes: Bytes) -> AppResult<T>;

    fn ip(&self) -> Option<String>;

    fn user_agent(&self) -> Option<String>;
}

impl RequestExt for HttpRequest {
    fn app(&self) -> AppResult<Arc<App>> {
        use crate::ext::app_state::app_from_req;
        app_from_req(self).cloned().ok_or_else(|| {
            AppMessage::internal_server_error("Arc<App> not registered as ntex app data")
        })
    }

    fn tokio(&self) -> AppResult<&Tokio> {
        use crate::ext::app_state::app_from_req;
        app_from_req(self).map(|app| app.tokio()).ok_or_else(|| {
            AppMessage::internal_server_error("Arc<App> not registered as ntex app data")
        })
    }

    fn service<T: Send + Sync + 'static>(&self) -> AppResult<Arc<T>> {
        self.app()?.require::<T>()
    }

    #[cfg(feature = "database")]
    fn db_pool(&self) -> foxtive::prelude::AppResult<&foxtive::database::DBPool> {
        use crate::ext::app_state::app_from_req;
        app_from_req(self)
            .ok_or_else(|| {
                AppMessage::internal_server_error("Arc<App> not registered as ntex app data")
            })?
            .db()
    }

    fn client_info(&self) -> ClientInfo {
        ClientInfo {
            ip: self.ip(),
            ua: self.user_agent(),
        }
    }

    fn get_headers(&self) -> Map<String, Value> {
        let mut headers_json_object = Map::new();

        for (name, value) in self.headers().iter() {
            headers_json_object.insert(name.to_string(), json!(value.to_str().unwrap()));
        }

        headers_json_object
    }

    fn json<T: DeserializeOwned>(bytes: Bytes) -> AppResult<T> {
        let raw = String::from_utf8(bytes.to_vec())?;
        debug!("[json-body]: {raw}");
        Ok(serde_json::from_str::<T>(&raw)?)
    }

    fn ip(&self) -> Option<String> {
        if peer_trusted(self) {
            let headers = self.headers();
            let header_ip = headers
                .get(X_REAL_IP)
                .and_then(|v| v.to_str().ok())
                .map(str::trim)
                .filter(|v| !v.is_empty())
                .or_else(|| {
                    headers
                        .get(X_FORWARDED_FOR)
                        .and_then(|v| v.to_str().ok())
                        .and_then(|v| v.split(',').next())
                        .map(str::trim)
                        .filter(|v| !v.is_empty())
                });
            if let Some(ip) = header_ip {
                return Some(strip_port(ip));
            }
        }

        self.connection_info()
            .remote()
            .map(strip_port)
            .or_else(|| self.peer_addr().map(|a| strip_port(&a.to_string())))
    }

    fn user_agent(&self) -> Option<String> {
        self.headers()
            .get(header::USER_AGENT)
            .map(|ua| ua.to_str().unwrap().to_string())
    }
}

fn peer_trusted(req: &HttpRequest) -> bool {
    match req.peer_addr() {
        Some(addr) => {
            let ip = addr.ip();
            ip.is_loopback() || ip.is_unspecified() || is_private(ip)
        }
        None => true,
    }
}

fn is_private(ip: IpAddr) -> bool {
    match ip {
        IpAddr::V4(ip) => ip.is_private(),
        IpAddr::V6(ip) => ip.is_unique_local() || ip.is_unicast_link_local(),
    }
}

fn strip_port(value: &str) -> String {
    value
        .parse::<SocketAddr>()
        .map_or_else(|_| value.to_owned(), |addr| addr.ip().to_string())
}

#[cfg(test)]
mod tests {
    use super::{is_private, strip_port};

    #[test]
    fn v4_socket_addr_loses_port() {
        assert_eq!(strip_port("192.168.95.1:54321"), "192.168.95.1");
    }

    #[test]
    fn v6_socket_addr_loses_port() {
        assert_eq!(strip_port("[2001:db8::1]:8080"), "2001:db8::1");
    }

    #[test]
    fn bare_addresses_pass_through() {
        assert_eq!(strip_port("::1"), "::1");
        assert_eq!(strip_port("203.0.113.7"), "203.0.113.7");
    }

    #[test]
    fn private_ranges_detect() {
        assert!(is_private("10.0.0.3".parse().unwrap()));
        assert!(is_private("192.168.95.1".parse().unwrap()));
        assert!(is_private("fd00::1".parse().unwrap()));
        assert!(!is_private("203.0.113.7".parse().unwrap()));
        assert!(!is_private("2606:4700:4700::1111".parse().unwrap()));
    }
}
