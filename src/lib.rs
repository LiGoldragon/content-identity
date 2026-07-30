//! Portable content identity and integrity digests for stringless Core values.
//!
//! This is the dependency-graph leaf of the shared-codec language family: it
//! depends only on small external primitives (`rkyv`, `blake3`, and `thiserror`),
//! holds no strings in any Core-facing surface, and depends on no
//! other stack crate. It carries the machinery every layer above reinvented
//! independently:
//!
//! - [`PortableArchive`] — the one rkyv portable-archive discipline, lifted
//!   verbatim from sema-engine's `EngineStoredValue` bound so the round-trip
//!   contract lives in one place.
//! - [`CapsuleIdentity`] — a whole-Capsule identity whose outer variant is the
//!   sole carrier of kind.
//! - [`ContentAddressedHash`] — the pure-content 32-byte hash inside a
//!   [`CapsuleIdentity`].
//! - [`CapsuleIdentityPreimage`] — canonical encoded content bytes, with no
//!   spelling, projection, pin, or deployment material.
//! - [`ContentHash`] — the existing generic, domain-typed hash used by current
//!   per-item derivations.
//! - [`IntegrityDigest`] / [`IntegrityEnvelope`] — domain-typed integrity
//!   metadata, distinct from content identity.
//! - [`HashDomain`] / [`DomainSeparation`] / [`LayoutVersion`] — typed,
//!   layout-versioned hash domains that reconcile the stack's two blake3
//!   conventions storage-safely: existing sema-engine domain strings become
//!   `FrozenMagic` variants (byte-stable on-disk digests), new Core derivations
//!   use layout-tagged `Contextual` domains.
//! - [`IdentityHasher`] — the shared blake3 folding primitive, one home for the
//!   length-prefix convention.
//! - [`ShortDisplay`] / [`ShortDisplayResolver`] — a transient, resolver-scoped
//!   display projection of a full content hash. It chooses the shortest
//!   unambiguous canonical hexadecimal prefix and carries the hash domain in its
//!   type.
//!
//! Whole-Capsule identity hashes only canonical encoded content. Kind is never
//! folded into those bytes; it exists only as the outer [`CapsuleIdentity`]
//! variant. NameTree projection metadata is a separate authenticated concern in
//! higher-level crates.

mod capsule;
mod domain;
mod envelope;
mod error;
mod hash;
mod hasher;
mod integrity;
mod portable;
mod short_display;

pub use capsule::{
    CapsuleIdentity, CapsuleIdentityPreimage, CapsuleIdentityVariant, ContentAddressedHash,
};
pub use domain::{DomainSeparation, HashDomain, LayoutVersion};
pub use envelope::IntegrityEnvelope;
pub use error::ArchiveError;
pub use hash::ContentHash;
pub use hasher::IdentityHasher;
pub use integrity::IntegrityDigest;
pub use portable::PortableArchive;
pub use short_display::{ShortDisplay, ShortDisplayError, ShortDisplayResolver};
