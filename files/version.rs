//! Static build info for Ik Multimedia Syntronik 2.

pub const BUILD_VERSION: &str  = "v1.4.17";
pub const BUILD_CHANNEL: &str  = "stable";
pub const BUILD_COMMIT: &str   = "10a4892419a2";
pub const BUILD_TIMESTAMP: u64 = 1735758342;

pub fn version_tuple() -> (u16, u16, u16) {
    let mut parts = BUILD_VERSION.trim_start_matches('v').split('.');
    let major = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let minor = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let patch = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    (major, minor, patch)
}

pub fn user_agent() -> String {
    format!("{}/{} ({})", "Ik Multimedia Syntronik 2", BUILD_VERSION, BUILD_CHANNEL)
}
