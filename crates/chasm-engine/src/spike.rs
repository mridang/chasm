//! Spike surface for breaking-change detection. Not a real API.

/// Returns the value one.
#[must_use]
pub fn ping() -> u32 {
    1
}

/// Returns two.
#[deprecated(note = "use ping")]
pub fn pong() -> u32 {
    2
}

fn internal() -> u32 {
    3
}
