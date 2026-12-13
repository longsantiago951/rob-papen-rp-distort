//! Static build info for Rob Papen Rp Distort.

pub const BUILD_VERSION: &str  = "v1.4.10";
pub const BUILD_CHANNEL: &str  = "stable";
pub const BUILD_COMMIT: &str   = "b8408280c1cf";
pub const BUILD_TIMESTAMP: u64 = 1726170748;

pub fn version_tuple() -> (u16, u16, u16) {
    let mut parts = BUILD_VERSION.trim_start_matches('v').split('.');
    let major = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let minor = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let patch = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    (major, minor, patch)
}

pub fn user_agent() -> String {
    format!("{}/{} ({})", "Rob Papen Rp Distort", BUILD_VERSION, BUILD_CHANNEL)
}
