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
//! - [`IntegrityDigest`] / [`IntegrityEnvelope`] — domain-typed integrity
//!   metadata, distinct from content identity.
//! - [`IntegrityDomain`] / [`LayoutVersion`] — typed, layout-versioned integrity
//!   metadata contexts.
//! - [`IdentityHasher`] — the shared blake3 folding primitive, one home for the
//!   length-prefix convention.
//!
//! Whole-Capsule identity hashes only canonical encoded content. Kind is never
//! folded into those bytes; it exists only as the outer [`CapsuleIdentity`]
//! variant. NameTree projection metadata is a separate authenticated concern in
//! higher-level crates.

mod capsule;
mod domain;
mod envelope;
mod error;
mod hasher;
mod integrity;
mod portable;
mod true_name;

pub use capsule::{
    CapsuleIdentity, CapsuleIdentityPreimage, CapsuleIdentityVariant, ContentAddressedHash,
};
pub use domain::{IntegrityDomain, LayoutVersion};
pub use envelope::IntegrityEnvelope;
pub use error::ArchiveError;
pub use hasher::IdentityHasher;
pub use integrity::IntegrityDigest;
pub use portable::PortableArchive;
pub use true_name::{TrueName, VerifiedCanonicalBody};
