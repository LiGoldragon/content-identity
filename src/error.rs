//! The crate-boundary error type.

use thiserror::Error;

/// A failure crossing the portable-archive boundary. Rendering carries the
/// underlying rkyv message so callers see the concrete cause without depending
/// on rkyv's own error type at this crate's edge.
#[derive(Debug, Clone, Error)]
pub enum ArchiveError {
    /// Serializing a value to its canonical rkyv bytes failed.
    #[error("portable serialization failed: {0}")]
    Serialize(String),

    /// Deserializing (with validation-on-read) a value from rkyv bytes failed.
    #[error("portable deserialization failed: {0}")]
    Deserialize(String),
}

/// A structural short-identifier failure.
#[derive(Clone, Debug, Error, Eq, PartialEq)]
pub enum ShortIdentifierError {
    /// A received code does not have the family-wide four-to-seven length.
    #[error("short identifier length {found} is outside the four-to-seven-character range")]
    InvalidLength { found: usize },

    /// A received code contains a character outside lowercase base36.
    #[error("short identifier contains a non-base36 character")]
    InvalidAlphabet,

    /// A textual code is lowercase base36 but is not the one canonical spelling
    /// of its numeric value.
    #[error("short identifier has a non-canonical base36 spelling")]
    NonCanonicalSpelling,

    /// A numeric code lies outside the family-wide seven-character range.
    #[error("short identifier value {found} exceeds the seven-character base36 range")]
    ValueOutOfRange { found: u64 },

    /// The operating-system CSPRNG could not provide a draw.
    #[error("short identifier randomness is unavailable")]
    RandomnessUnavailable,

    /// Every code at one length is already occupied.
    #[error("short identifier space at {length} characters is saturated")]
    Saturated { length: usize },

    /// Every code between the configured bounds is already occupied.
    #[error("short identifier space from {minimum} to {maximum} characters is exhausted")]
    Exhausted { minimum: usize, maximum: usize },
}
