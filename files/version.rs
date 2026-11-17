//! Static build info for Readiris Pro 23.

pub const BUILD_VERSION: &str  = "v4.4.5";
pub const BUILD_CHANNEL: &str  = "beta";
pub const BUILD_COMMIT: &str   = "2b36b9ca2b3b";
pub const BUILD_TIMESTAMP: u64 = 1788428174;

pub fn version_tuple() -> (u16, u16, u16) {
    let mut parts = BUILD_VERSION.trim_start_matches('v').split('.');
    let major = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let minor = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let patch = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    (major, minor, patch)
}

pub fn user_agent() -> String {
    format!("{}/{} ({})", "Readiris Pro 23", BUILD_VERSION, BUILD_CHANNEL)
}
