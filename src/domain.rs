//! Typed, layout-versioned domains for integrity metadata.

use crate::hasher::IdentityHasher;

/// The layout revision of the bytes a domain hashes over. A structured field of
/// the domain, not a manual string suffix — so a layout change is a typed,
/// reviewable version bump.
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct LayoutVersion(u16);

impl LayoutVersion {
    pub const fn new(value: u16) -> Self {
        Self(value)
    }

    pub const fn value(self) -> u16 {
        self.0
    }

    /// The little-endian bytes folded as the layout preamble of a contextual
    /// derivation.
    pub const fn little_endian(self) -> [u8; 2] {
        self.0.to_le_bytes()
    }
}

/// A closed, layout-versioned context for integrity metadata. This is separate
/// from content identity: [`ContentAddressedHash`](crate::ContentAddressedHash)
/// always hashes its sole content input without a domain.
pub trait IntegrityDomain {
    /// The native BLAKE3 derive-key context for this integrity discipline.
    fn context() -> &'static str;

    /// This integrity representation's layout revision.
    fn layout_version() -> LayoutVersion;

    /// A hasher primed for this integrity discipline.
    fn begin() -> IdentityHasher {
        let mut hasher = IdentityHasher::keyed(Self::context());
        hasher.update_length_prefixed(&Self::layout_version().little_endian());
        hasher
    }
}
