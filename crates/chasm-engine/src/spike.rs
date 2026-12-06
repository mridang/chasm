//! Spike surface for breaking-change detection. Not a real API.

/// Returns the value one.
#[must_use]
pub fn ping() -> u32 {
    1
}

/// Returns two.
pub fn pong() -> u32 {
    2
}
