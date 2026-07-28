//! Whole-Capsule content identity.
//!
//! A Capsule hash is derived from exactly two inputs: canonical encoded content
//! bytes and an opaque, already-composed complete-NameTree pin hash. The hash
//! carries no kind, domain, or layout material. Kind exists only in the outer
//! [`CapsuleIdentity`] variant.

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

/// The identity of one whole Capsule.
///
/// `WholeLogos` is intentionally distinct from current per-item Logos
/// [`ContentHash`](crate::ContentHash) values. Rust is a textual projection and
/// has no variant here.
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

/// The two positional inputs to a whole-Capsule content hash.
///
/// `CompleteNameTreePinHash` is deliberately generic and opaque. This crate
/// neither composes nor verifies that pin; it only folds the caller-supplied
/// canonical bytes into the Capsule preimage.
#[derive(Clone, Debug, Eq, PartialEq, rkyv::Archive, rkyv::Deserialize, rkyv::Serialize)]
pub struct CapsuleIdentityPreimage<CompleteNameTreePinHash>(Vec<u8>, CompleteNameTreePinHash);

impl<CompleteNameTreePinHash> CapsuleIdentityPreimage<CompleteNameTreePinHash> {
    /// Pair canonical encoded content bytes with an already-composed complete
    /// NameTree pin hash.
    pub fn new(
        encoded_content: impl Into<Vec<u8>>,
        complete_nametree_pin_hash: CompleteNameTreePinHash,
    ) -> Self {
        Self(encoded_content.into(), complete_nametree_pin_hash)
    }

    /// The canonical encoded content bytes.
    pub fn encoded_content(&self) -> &[u8] {
        &self.0
    }

    /// The opaque, already-composed complete-NameTree pin hash.
    pub const fn complete_nametree_pin_hash(&self) -> &CompleteNameTreePinHash {
        &self.1
    }
}

impl<CompleteNameTreePinHash> CapsuleIdentityPreimage<CompleteNameTreePinHash>
where
    CompleteNameTreePinHash: AsRef<[u8]>,
{
    /// Hash the two positional inputs without kind, domain, or layout material.
    pub fn derive_content_addressed_hash(&self) -> ContentAddressedHash {
        let mut hasher = IdentityHasher::unprimed();
        hasher.update_length_prefixed(self.encoded_content());
        hasher.update_length_prefixed(self.complete_nametree_pin_hash().as_ref());
        ContentAddressedHash::from_bytes(hasher.finalize_bytes())
    }
}
