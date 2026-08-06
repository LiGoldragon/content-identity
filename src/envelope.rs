//! The integrity envelope.
//!
//! An [`IntegrityEnvelope<Domain>`] wraps stored canonical bytes with the layout
//! version and integrity digest of the payload.

use rkyv::Deserialize as RkyvDeserialize;
use rkyv::api::high::HighDeserializer;
use rkyv::bytecheck::CheckBytes;
use rkyv::rancor::{self, Strategy};
use rkyv::util::AlignedVec;
use rkyv::validation::Validator;
use rkyv::validation::archive::ArchiveValidator;
use rkyv::validation::shared::SharedValidator;

use crate::domain::{IntegrityDomain, LayoutVersion};
use crate::error::ArchiveError;
use crate::integrity::IntegrityDigest;
use crate::portable::PortableArchive;

/// A payload sealed under a domain: its canonical bytes, the domain's layout
/// version, and the digest that detects mutation.
pub struct IntegrityEnvelope<Domain: IntegrityDomain> {
    layout: LayoutVersion,
    integrity: IntegrityDigest<Domain>,
    payload: AlignedVec,
}

impl<Domain: IntegrityDomain> IntegrityEnvelope<Domain> {
    /// Seal already-canonical payload bytes: derive the digest under `Domain`
    /// and stamp the domain's layout version.
    pub fn seal(payload: AlignedVec) -> Self {
        let integrity = IntegrityDigest::derive(payload.as_ref());
        Self {
            layout: Domain::layout_version(),
            integrity,
            payload,
        }
    }

    /// Seal a stringless Core value: serialize to its canonical rkyv bytes, then
    /// seal them.
    pub fn of_core<Value>(value: &Value) -> Result<Self, ArchiveError>
    where
        Value: PortableArchive,
        Value::Archived: RkyvDeserialize<Value, HighDeserializer<rancor::Error>>
            + for<'validation> CheckBytes<
                Strategy<Validator<ArchiveValidator<'validation>, SharedValidator>, rancor::Error>,
            >,
    {
        Ok(Self::seal(value.to_archive_bytes()?))
    }

    /// The layout version stamped when the payload was sealed.
    pub const fn layout(&self) -> LayoutVersion {
        self.layout
    }

    /// The payload's integrity metadata.
    pub const fn integrity(&self) -> &IntegrityDigest<Domain> {
        &self.integrity
    }

    /// The sealed canonical bytes.
    pub fn payload(&self) -> &[u8] {
        self.payload.as_ref()
    }

    /// Whether the stored identity still matches a fresh derivation over the
    /// payload — the envelope's self-consistency check.
    pub fn verify(&self) -> bool {
        self.integrity == IntegrityDigest::derive(self.payload.as_ref())
    }
}
