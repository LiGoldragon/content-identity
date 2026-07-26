//! Resolver-scoped short display projections of full content hashes.

use std::error::Error;
use std::fmt;
use std::marker::PhantomData;

use crate::{ContentHash, HashDomain};

/// A borrowed view of the full content hashes that define one display scope.
///
/// The view may be a database snapshot, an in-memory index, or any other
/// scope the caller owns. It must include the target passed to
/// [`ContentHash::short`]; repeated copies of that target are allowed.
pub trait ShortDisplayResolver<Domain: HashDomain> {
    /// The resolver's own failure type.
    type Error;

    /// Borrow every full hash known in this display scope.
    fn known_hashes(&self) -> Result<&[ContentHash<Domain>], Self::Error>;
}

/// The outcome of solving a short display projection.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum ShortDisplayError<ResolverError> {
    /// The requested full hash is outside the resolver's display scope.
    TargetUnknown,

    /// The resolver could not read its known-hash view.
    Resolver(ResolverError),
}

impl<ResolverError: fmt::Display> fmt::Display for ShortDisplayError<ResolverError> {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::TargetUnknown => {
                formatter.write_str("content hash is not known to this resolver")
            }
            Self::Resolver(error) => write!(formatter, "short display resolver failed: {error}"),
        }
    }
}

impl<ResolverError> Error for ShortDisplayError<ResolverError>
where
    ResolverError: Error + 'static,
{
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::TargetUnknown => None,
            Self::Resolver(error) => Some(error),
        }
    }
}

/// An ephemeral canonical prefix for displaying one [`ContentHash`].
///
/// Its spelling and constructor are private. This type deliberately has no
/// `rkyv` archive implementation: a short form is display data, never stored
/// identity.
pub struct ShortDisplay<Domain: HashDomain> {
    spelling: String,
    domain: PhantomData<fn() -> Domain>,
}

impl<Domain: HashDomain> ShortDisplay<Domain> {
    pub(crate) const MINIMUM_LENGTH: usize = 4;

    pub(crate) fn from_canonical_prefix(spelling: String) -> Self {
        Self {
            spelling,
            domain: PhantomData,
        }
    }

    /// The resolved canonical hexadecimal prefix.
    pub fn as_str(&self) -> &str {
        &self.spelling
    }
}

impl<Domain: HashDomain> fmt::Display for ShortDisplay<Domain> {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.spelling)
    }
}

impl<Domain: HashDomain> fmt::Debug for ShortDisplay<Domain> {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_tuple("ShortDisplay")
            .field(&self.spelling)
            .finish()
    }
}
