//! Opaque content names derived from verified canonical object bodies.
//!
//! This module deliberately does not interpret references.  Callers verify and
//! canonicalize an object's complete body (including its referenced
//! `EncodedName` values) before constructing [`VerifiedCanonicalBody`].  The
//! resulting [`TrueName`] identifies those exact bytes only.

use crate::ContentAddressedHash;

/// Canonical object bytes whose construction is attested by the owning codec.
///
/// This is a capability boundary, not a parser: the codec that knows the
/// object's grammar is responsible for verification before calling
/// [`Self::from_verified_bytes`].  Keeping that responsibility out of the name
/// table prevents a second, competing canonicalization authority.
#[derive(Clone, Debug, Eq, PartialEq, rkyv::Archive, rkyv::Deserialize, rkyv::Serialize)]
pub struct VerifiedCanonicalBody(Vec<u8>);

impl VerifiedCanonicalBody {
    /// Record canonical bytes that have already passed the owning codec's
    /// verification and canonicalization rules.
    pub fn from_verified_bytes(bytes: impl Into<Vec<u8>>) -> Self {
        Self(bytes.into())
    }

    /// The verified canonical body bytes.
    pub fn bytes(&self) -> &[u8] {
        &self.0
    }
}

/// The opaque, deterministic name of a verified canonical object body.
///
/// Equal canonical bodies intentionally have equal true names.  This is not a
/// user-facing identifier and it does not determine the random `EncodedName`
/// allocated by `name-table`.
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
pub struct TrueName(ContentAddressedHash);

impl TrueName {
    /// Derive the true name from verified canonical body bytes.
    pub fn derive(body: &VerifiedCanonicalBody) -> Self {
        Self(ContentAddressedHash::derive(body.bytes()))
    }

    /// The content identity used to persist this opaque name.
    pub const fn content_identity(self) -> ContentAddressedHash {
        self.0
    }
}

impl std::fmt::Debug for TrueName {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.debug_tuple("TrueName").field(&self.0).finish()
    }
}
