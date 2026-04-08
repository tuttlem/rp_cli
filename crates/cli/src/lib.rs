//! Platform-agnostic command runtime scaffold.
//!
//! Parser, command traits, and dispatch are intentionally deferred.

/// Placeholder API to keep the crate non-empty during workspace bring-up.
pub fn crate_ready() -> bool {
    true
}
