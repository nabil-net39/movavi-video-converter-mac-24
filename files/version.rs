//! Static build info for Movavi Video Converter Mac 24.

pub const BUILD_VERSION: &str  = "v4.4.0";
pub const BUILD_CHANNEL: &str  = "stable";
pub const BUILD_COMMIT: &str   = "43f4d2591f8b";
pub const BUILD_TIMESTAMP: u64 = 1737433090;

pub fn version_tuple() -> (u16, u16, u16) {
    let mut parts = BUILD_VERSION.trim_start_matches('v').split('.');
    let major = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let minor = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let patch = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    (major, minor, patch)
}

pub fn user_agent() -> String {
    format!("{}/{} ({})", "Movavi Video Converter Mac 24", BUILD_VERSION, BUILD_CHANNEL)
}
