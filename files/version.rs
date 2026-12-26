//! Static build info for Foundry Modo 18 Standalone.

pub const BUILD_VERSION: &str  = "v4.1.16";
pub const BUILD_CHANNEL: &str  = "beta";
pub const BUILD_COMMIT: &str   = "8fe74cda3d6f";
pub const BUILD_TIMESTAMP: u64 = 1710343021;

pub fn version_tuple() -> (u16, u16, u16) {
    let mut parts = BUILD_VERSION.trim_start_matches('v').split('.');
    let major = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let minor = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let patch = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    (major, minor, patch)
}

pub fn user_agent() -> String {
    format!("{}/{} ({})", "Foundry Modo 18 Standalone", BUILD_VERSION, BUILD_CHANNEL)
}
