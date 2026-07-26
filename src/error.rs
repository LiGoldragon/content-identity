//! The crate-boundary error type.

use thiserror::Error;

use crate::CapsuleCodeKind;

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

/// A rejected composed-nametree topology.
#[derive(Clone, Debug, Error, Eq, PartialEq)]
pub enum CapsuleNameTreeTopologyError {
    /// A borrowed entry repeats the home namespace.
    #[error("borrowed nametree slice at position {borrowed_position} repeats the home namespace")]
    HomeNamespaceBorrowed { borrowed_position: usize },

    /// Two borrowed entries carry the same namespace.
    #[error(
        "borrowed nametree slice at position {duplicate_position} repeats position {first_position}"
    )]
    DuplicateBorrowedNamespace {
        first_position: usize,
        duplicate_position: usize,
    },

    /// Borrowed entries are not strictly increasing by namespace.
    #[error(
        "borrowed nametree slice at position {current_position} precedes position {previous_position}"
    )]
    BorrowedNamespacesOutOfOrder {
        previous_position: usize,
        current_position: usize,
    },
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

    /// A kind-bearing archive was restored through the wrong capsule type.
    #[error("short identifier archive kind {found:?} cannot restore as expected kind {expected:?}")]
    ArchiveKindMismatch {
        expected: CapsuleCodeKind,
        found: CapsuleCodeKind,
    },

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
