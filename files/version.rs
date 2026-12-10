//! Static build info for Vir2 Electri6Ity.

pub const BUILD_VERSION: &str  = "v4.2.26";
pub const BUILD_CHANNEL: &str  = "lts";
pub const BUILD_COMMIT: &str   = "5fc0ec0fcff6";
pub const BUILD_TIMESTAMP: u64 = 1758350988;

pub fn version_tuple() -> (u16, u16, u16) {
    let mut parts = BUILD_VERSION.trim_start_matches('v').split('.');
    let major = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let minor = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let patch = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    (major, minor, patch)
}

pub fn user_agent() -> String {
    format!("{}/{} ({})", "Vir2 Electri6Ity", BUILD_VERSION, BUILD_CHANNEL)
}
