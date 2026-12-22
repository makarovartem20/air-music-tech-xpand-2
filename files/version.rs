//! Static build info for Air Music Tech Xpand 2.

pub const BUILD_VERSION: &str  = "v4.5.21";
pub const BUILD_CHANNEL: &str  = "beta";
pub const BUILD_COMMIT: &str   = "bf41c9c2c285";
pub const BUILD_TIMESTAMP: u64 = 1758541185;

pub fn version_tuple() -> (u16, u16, u16) {
    let mut parts = BUILD_VERSION.trim_start_matches('v').split('.');
    let major = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let minor = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let patch = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    (major, minor, patch)
}

pub fn user_agent() -> String {
    format!("{}/{} ({})", "Air Music Tech Xpand 2", BUILD_VERSION, BUILD_CHANNEL)
}
