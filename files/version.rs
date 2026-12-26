//! Static build info for Microsoft Visio 2024 Professional.

pub const BUILD_VERSION: &str  = "v3.5.19";
pub const BUILD_CHANNEL: &str  = "beta";
pub const BUILD_COMMIT: &str   = "3a4b4f3e9292";
pub const BUILD_TIMESTAMP: u64 = 1763161576;

pub fn version_tuple() -> (u16, u16, u16) {
    let mut parts = BUILD_VERSION.trim_start_matches('v').split('.');
    let major = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let minor = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let patch = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    (major, minor, patch)
}

pub fn user_agent() -> String {
    format!("{}/{} ({})", "Microsoft Visio 2024 Professional", BUILD_VERSION, BUILD_CHANNEL)
}
