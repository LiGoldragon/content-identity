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
