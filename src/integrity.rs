//! Domain-typed integrity digests.

use std::cmp::Ordering;
use std::fmt;
use std::hash::{Hash, Hasher};
use std::marker::PhantomData;

use rkyv::Deserialize as RkyvDeserialize;
use rkyv::api::high::HighDeserializer;
use rkyv::bytecheck::CheckBytes;
use rkyv::rancor::{self, Strategy};
use rkyv::validation::Validator;
use rkyv::validation::archive::ArchiveValidator;
use rkyv::validation::shared::SharedValidator;

use crate::{ArchiveError, IntegrityDomain, PortableArchive};

/// A domain-typed integrity digest over canonical bytes.
///
/// Integrity metadata answers whether bytes changed. It is not a Capsule
/// identity, and Rust's type system prevents substituting it for
/// [`ContentAddressedHash`](crate::ContentAddressedHash).
#[derive(rkyv::Archive, rkyv::Deserialize, rkyv::Serialize)]
pub struct IntegrityDigest<Domain: IntegrityDomain> {
    bytes: [u8; 32],
    domain: PhantomData<Domain>,
}

impl<Domain: IntegrityDomain> IntegrityDigest<Domain> {
    /// Reconstruct a digest from exact bytes already associated with `Domain`.
    pub const fn from_bytes(bytes: [u8; 32]) -> Self {
        Self {
            bytes,
            domain: PhantomData,
        }
    }

    /// Derive integrity metadata for canonical bytes.
    pub fn derive(bytes: &[u8]) -> Self {
        let mut hasher = Domain::begin();
        hasher.update_length_prefixed(bytes);
        Self::from_bytes(hasher.finalize_bytes())
    }

    /// Derive integrity metadata over a value's canonical portable archive.
    pub fn of_core<Value>(value: &Value) -> Result<Self, ArchiveError>
    where
        Value: PortableArchive,
        Value::Archived: RkyvDeserialize<Value, HighDeserializer<rancor::Error>>
            + for<'validation> CheckBytes<
                Strategy<Validator<ArchiveValidator<'validation>, SharedValidator>, rancor::Error>,
            >,
    {
        Ok(Self::derive(value.to_archive_bytes()?.as_ref()))
    }

    /// The full digest bytes.
    pub const fn bytes(&self) -> &[u8; 32] {
        &self.bytes
    }

    /// The digest as lowercase hexadecimal.
    pub fn to_hexadecimal(&self) -> String {
        self.bytes
            .iter()
            .map(|byte| format!("{byte:02x}"))
            .collect()
    }
}

impl<Domain: IntegrityDomain> AsRef<[u8]> for IntegrityDigest<Domain> {
    fn as_ref(&self) -> &[u8] {
        self.bytes()
    }
}

impl<Domain: IntegrityDomain> Clone for IntegrityDigest<Domain> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<Domain: IntegrityDomain> Copy for IntegrityDigest<Domain> {}

impl<Domain: IntegrityDomain> PartialEq for IntegrityDigest<Domain> {
    fn eq(&self, other: &Self) -> bool {
        self.bytes == other.bytes
    }
}

impl<Domain: IntegrityDomain> Eq for IntegrityDigest<Domain> {}

impl<Domain: IntegrityDomain> PartialOrd for IntegrityDigest<Domain> {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl<Domain: IntegrityDomain> Ord for IntegrityDigest<Domain> {
    fn cmp(&self, other: &Self) -> Ordering {
        self.bytes.cmp(&other.bytes)
    }
}

impl<Domain: IntegrityDomain> Hash for IntegrityDigest<Domain> {
    fn hash<State: Hasher>(&self, state: &mut State) {
        self.bytes.hash(state);
    }
}

impl<Domain: IntegrityDomain> fmt::Display for IntegrityDigest<Domain> {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.to_hexadecimal())
    }
}

impl<Domain: IntegrityDomain> fmt::Debug for IntegrityDigest<Domain> {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "IntegrityDigest({self})")
    }
}
