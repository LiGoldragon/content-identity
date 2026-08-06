//! Whole-Capsule content identity.
//!
//! A Capsule hash is derived from exactly one input: canonical encoded content
//! bytes. The hash carries no kind, domain, layout, spelling, projection, or
//! deployment material. Kind exists only in the outer [`CapsuleIdentity`]
//! variant.

use std::fmt;

use crate::IdentityHasher;

/// The pure-content hash inside a whole-Capsule identity.
///
/// The byte array is private. [`from_bytes`](Self::from_bytes) reconstructs a
/// value read from a trusted typed boundary; [`bytes`](Self::bytes) exposes a
/// read-only view for storage and transport.
#[derive(
    Clone,
    Copy,
    Eq,
    Hash,
    Ord,
    PartialEq,
    PartialOrd,
    rkyv::Archive,
    rkyv::Deserialize,
    rkyv::Serialize,
)]
pub struct ContentAddressedHash([u8; 32]);

impl ContentAddressedHash {
    /// Reconstruct a full hash from its exact 32-byte representation.
    pub const fn from_bytes(bytes: [u8; 32]) -> Self {
        Self(bytes)
    }

    /// Derive the sole content identity from canonical encoded bytes.
    pub fn derive(encoded_content: &[u8]) -> Self {
        let mut hasher = IdentityHasher::unprimed();
        hasher.update_length_prefixed(encoded_content);
        Self::from_bytes(hasher.finalize_bytes())
    }

    /// The full hash bytes.
    pub const fn bytes(&self) -> &[u8; 32] {
        &self.0
    }

    /// The digest as lowercase hexadecimal.
    pub fn to_hexadecimal(self) -> String {
        self.0.iter().map(|byte| format!("{byte:02x}")).collect()
    }
}

impl AsRef<[u8]> for ContentAddressedHash {
    fn as_ref(&self) -> &[u8] {
        self.bytes()
    }
}

impl fmt::Display for ContentAddressedHash {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.to_hexadecimal())
    }
}

impl fmt::Debug for ContentAddressedHash {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "ContentAddressedHash({self})")
    }
}

/// The identity of one whole Capsule. Rust is a textual projection and has no
/// variant here.
#[derive(
    Clone,
    Copy,
    Debug,
    Eq,
    Hash,
    Ord,
    PartialEq,
    PartialOrd,
    rkyv::Archive,
    rkyv::Deserialize,
    rkyv::Serialize,
)]
pub enum CapsuleIdentity {
    /// An Ethos Capsule.
    Ethos(ContentAddressedHash),
    /// A Nomos Capsule.
    Nomos(ContentAddressedHash),
    /// One complete encoded Logos Capsule, not an individual Logos item.
    WholeLogos(ContentAddressedHash),
}

/// A stable discriminator read from a stored [`CapsuleIdentity`].
///
/// This carries no hash and is not stored inside the hash preimage. Higher-level
/// contracts can map their own sealed kind markers to these values when checking
/// archive construction.
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
#[repr(u8)]
pub enum CapsuleIdentityVariant {
    /// [`CapsuleIdentity::Ethos`].
    Ethos = 0,
    /// [`CapsuleIdentity::Nomos`].
    Nomos = 1,
    /// [`CapsuleIdentity::WholeLogos`].
    WholeLogos = 2,
}

impl CapsuleIdentity {
    /// Construct an Ethos Capsule identity.
    pub const fn ethos(hash: ContentAddressedHash) -> Self {
        Self::Ethos(hash)
    }

    /// Construct a Nomos Capsule identity.
    pub const fn nomos(hash: ContentAddressedHash) -> Self {
        Self::Nomos(hash)
    }

    /// Construct a whole-Logos Capsule identity.
    pub const fn whole_logos(hash: ContentAddressedHash) -> Self {
        Self::WholeLogos(hash)
    }

    /// The stable outer variant discriminator.
    pub const fn variant(self) -> CapsuleIdentityVariant {
        match self {
            Self::Ethos(_) => CapsuleIdentityVariant::Ethos,
            Self::Nomos(_) => CapsuleIdentityVariant::Nomos,
            Self::WholeLogos(_) => CapsuleIdentityVariant::WholeLogos,
        }
    }

    /// The inner pure-content hash, independent of the outer kind.
    pub const fn content_addressed_hash(self) -> ContentAddressedHash {
        match self {
            Self::Ethos(hash) | Self::Nomos(hash) | Self::WholeLogos(hash) => hash,
        }
    }
}

/// The single positional input to a whole-Capsule content hash.
///
/// Projection metadata is intentionally absent from this type. A caller cannot
/// accidentally fold a NameTree pin, spelling, version, or live-slot value into
/// immutable Capsule identity.
#[derive(Clone, Debug, Eq, PartialEq, rkyv::Archive, rkyv::Deserialize, rkyv::Serialize)]
pub struct CapsuleIdentityPreimage(Vec<u8>);

impl CapsuleIdentityPreimage {
    /// Wrap canonical encoded content bytes.
    pub fn new(encoded_content: impl Into<Vec<u8>>) -> Self {
        Self(encoded_content.into())
    }

    /// The canonical encoded content bytes.
    pub fn encoded_content(&self) -> &[u8] {
        &self.0
    }

    /// Hash the canonical content without kind, projection, domain, or layout
    /// material.
    pub fn derive_content_addressed_hash(&self) -> ContentAddressedHash {
        ContentAddressedHash::derive(self.encoded_content())
    }
}
