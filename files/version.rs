//! Static build info for Waves Scheps Parallel Particles.

pub const BUILD_VERSION: &str  = "v1.4.24";
pub const BUILD_CHANNEL: &str  = "stable";
pub const BUILD_COMMIT: &str   = "78cc18404cbd";
pub const BUILD_TIMESTAMP: u64 = 1757724430;

pub fn version_tuple() -> (u16, u16, u16) {
    let mut parts = BUILD_VERSION.trim_start_matches('v').split('.');
    let major = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let minor = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let patch = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    (major, minor, patch)
}

pub fn user_agent() -> String {
    format!("{}/{} ({})", "Waves Scheps Parallel Particles", BUILD_VERSION, BUILD_CHANNEL)
}
