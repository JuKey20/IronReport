use std::collections::HashMap;
use std::net::{IpAddr, Ipv4Addr, Ipv6Addr};
use std::sync::OnceLock;

use base64::Engine as _;
use base64::engine::general_purpose::STANDARD as BASE64_STANDARD;
use laravel::http::client;
use laravel::time::ToSpan;
use regex::Regex;
use url::{Host, Url};

pub const MAX_ASSET_BYTES: usize = 2 * 1024 * 1024;

static ASSET_NAME_REGEX: OnceLock<Regex> = OnceLock::new();

#[derive(Debug, thiserror::Error)]
pub enum AssetError {
    #[error("invalid asset name '{0}': must match ^[a-z0-9_-]+\\.(png|jpg|jpeg|svg)$")]
    InvalidName(String),

    #[error("blocked asset URL for '{name}': {reason}")]
    SsrfBlocked { name: String, reason: String },

    #[error("asset '{name}' exceeds maximum allowed size of {max_bytes} bytes")]
    TooLarge { name: String, max_bytes: usize },

    #[error("invalid base64 payload for asset '{name}': {reason}")]
    InvalidBase64 { name: String, reason: String },

    #[error("failed to fetch remote asset '{name}': {reason}")]
    FetchFailed { name: String, reason: String },
}

pub async fn resolve_assets(assets: &HashMap<String, String>) -> Result<HashMap<String, Vec<u8>>, AssetError> {
    let mut resolved = HashMap::with_capacity(assets.len());

    for (name, source) in assets {
        validate_asset_name(name)?;

        let bytes = if is_remote_url(source) {
            fetch_remote_asset(name, source).await?
        } else {
            decode_base64_asset(name, source)?
        };

        if bytes.is_empty() {
            return Err(AssetError::InvalidBase64 {
                name: name.clone(),
                reason: "asset payload is empty".to_owned(),
            });
        }

        if bytes.len() > MAX_ASSET_BYTES {
            return Err(AssetError::TooLarge {
                name: name.clone(),
                max_bytes: MAX_ASSET_BYTES,
            });
        }

        resolved.insert(format!("dynamic/{name}"), bytes);
    }

    Ok(resolved)
}

fn validate_asset_name(name: &str) -> Result<(), AssetError> {
    let regex = ASSET_NAME_REGEX
        .get_or_init(|| Regex::new(r"^[a-z0-9_-]+\.(png|jpg|jpeg|svg)$").expect("valid asset name regex"));

    if regex.is_match(name) {
        Ok(())
    } else {
        Err(AssetError::InvalidName(name.to_owned()))
    }
}

fn is_remote_url(source: &str) -> bool {
    let trimmed = source.trim();
    trimmed.starts_with("https://") || trimmed.starts_with("http://")
}

async fn fetch_remote_asset(name: &str, raw_url: &str) -> Result<Vec<u8>, AssetError> {
    let url = Url::parse(raw_url.trim()).map_err(|err| AssetError::SsrfBlocked {
        name: name.to_owned(),
        reason: format!("invalid url: {err}"),
    })?;

    ensure_safe_remote_url(name, &url)?;

    let response = client::get(url.as_str())
        .timeout(5.seconds())
        .await
        .map_err(|err| AssetError::FetchFailed {
            name: name.to_owned(),
            reason: err.to_string(),
        })?;

    if !response.successful() {
        return Err(AssetError::FetchFailed {
            name: name.to_owned(),
            reason: format!("upstream returned HTTP {}", response.status()),
        });
    }

    let bytes = response.bytes();
    if bytes.len() > MAX_ASSET_BYTES {
        return Err(AssetError::TooLarge {
            name: name.to_owned(),
            max_bytes: MAX_ASSET_BYTES,
        });
    }

    Ok(bytes.to_vec())
}

fn ensure_safe_remote_url(name: &str, url: &Url) -> Result<(), AssetError> {
    if !matches!(url.scheme(), "http" | "https") {
        return Err(AssetError::SsrfBlocked {
            name: name.to_owned(),
            reason: format!("unsupported scheme '{}'", url.scheme()),
        });
    }

    let Some(host) = url.host() else {
        return Err(AssetError::SsrfBlocked {
            name: name.to_owned(),
            reason: "missing host".to_owned(),
        });
    };

    match host {
        Host::Domain(domain) => {
            let lower = domain.to_ascii_lowercase();
            if lower == "localhost"
                || lower.ends_with(".localhost")
                || lower.ends_with(".local")
                || lower.ends_with(".internal")
            {
                return Err(AssetError::SsrfBlocked {
                    name: name.to_owned(),
                    reason: format!("blocked internal host '{domain}'"),
                });
            }
        }
        Host::Ipv4(ip) => {
            if is_blocked_ip(IpAddr::V4(ip)) {
                return Err(AssetError::SsrfBlocked {
                    name: name.to_owned(),
                    reason: format!("blocked private or loopback ip '{ip}'"),
                });
            }
        }
        Host::Ipv6(ip) => {
            if is_blocked_ip(IpAddr::V6(ip)) {
                return Err(AssetError::SsrfBlocked {
                    name: name.to_owned(),
                    reason: format!("blocked private or loopback ip '{ip}'"),
                });
            }
        }
    }

    Ok(())
}

fn is_blocked_ip(ip: IpAddr) -> bool {
    match ip {
        IpAddr::V4(v4) => is_blocked_ipv4(v4),
        IpAddr::V6(v6) => is_blocked_ipv6(v6),
    }
}

fn is_blocked_ipv4(ip: Ipv4Addr) -> bool {
    let [a, b, _, _] = ip.octets();
    ip.is_loopback()
        || ip.is_private()
        || ip.is_link_local()
        || ip.is_broadcast()
        || ip.is_unspecified()
        || ip.is_multicast()
        || (a == 100 && (64..=127).contains(&b))
}

fn is_blocked_ipv6(ip: Ipv6Addr) -> bool {
    let seg0 = ip.segments()[0];
    ip.is_loopback()
        || ip.is_unspecified()
        || ip.is_multicast()
        || (seg0 & 0xfe00) == 0xfc00
        || (seg0 & 0xffc0) == 0xfe80
        || ip.to_ipv4_mapped().is_some_and(is_blocked_ipv4)
}

fn decode_base64_asset(name: &str, raw: &str) -> Result<Vec<u8>, AssetError> {
    let trimmed = raw.trim();
    let encoded = if let Some(rest) = trimmed.strip_prefix("data:") {
        let Some((_, payload)) = rest.split_once(";base64,") else {
            return Err(AssetError::InvalidBase64 {
                name: name.to_owned(),
                reason: "data URI must be base64-encoded".to_owned(),
            });
        };
        payload
    } else {
        trimmed
    };

    BASE64_STANDARD
        .decode(encoded.as_bytes())
        .map_err(|err| AssetError::InvalidBase64 {
            name: name.to_owned(),
            reason: err.to_string(),
        })
}
