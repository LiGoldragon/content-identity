//! The content-identity-owned domain and pre-image for a composed nametree.
//!
//! The projection is generic over the namespace and per-slice hash domain.
//! `content-identity` therefore owns the stable outer identity layout without a
//! reverse dependency on the name-table component that supplies those values.

use std::collections::BTreeMap;
use std::fmt;

use rkyv::rancor::{self, Strategy};
use rkyv::ser::Serializer;
use rkyv::ser::allocator::ArenaHandle;
use rkyv::ser::sharing::Share;
use rkyv::util::AlignedVec;

use crate::{
    ArchiveError, CapsuleNameTreeTopologyError, ContentHash, DomainSeparation, HashDomain,
    LayoutVersion,
};

/// The typed identity domain for a complete, ordered Capsule nametree
/// composition.
///
/// This context and layout are storage-frozen from
/// `protos@cc1077c64ce6696d99ce267e25710cf3f13b90ae`.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct CapsuleNameTreeDomain;

impl HashDomain for CapsuleNameTreeDomain {
    fn separation() -> DomainSeparation {
        DomainSeparation::Contextual {
            context: "capsule 2026 complete composed nametree",
            layout: LayoutVersion::new(1),
        }
    }
}

/// One namespace-tagged slice identity in the composed-nametree pre-image.
///
/// The slice's archived contents remain independently owned. This projection
/// carries only its namespace and typed identity.
#[derive(rkyv::Archive, rkyv::Deserialize, rkyv::Serialize)]
pub struct CapsuleNameTreeIdentitySlice<Namespace, SliceDomain>
where
    SliceDomain: HashDomain,
{
    namespace: Namespace,
    identity: ContentHash<SliceDomain>,
}

impl<Namespace, SliceDomain> Clone for CapsuleNameTreeIdentitySlice<Namespace, SliceDomain>
where
    Namespace: Clone,
    SliceDomain: HashDomain,
{
    fn clone(&self) -> Self {
        Self {
            namespace: self.namespace.clone(),
            identity: self.identity,
        }
    }
}

impl<Namespace, SliceDomain> fmt::Debug for CapsuleNameTreeIdentitySlice<Namespace, SliceDomain>
where
    Namespace: fmt::Debug,
    SliceDomain: HashDomain,
{
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("CapsuleNameTreeIdentitySlice")
            .field("namespace", &self.namespace)
            .field("identity", &self.identity)
            .finish()
    }
}

impl<Namespace, SliceDomain> PartialEq for CapsuleNameTreeIdentitySlice<Namespace, SliceDomain>
where
    Namespace: PartialEq,
    SliceDomain: HashDomain,
{
    fn eq(&self, other: &Self) -> bool {
        self.namespace == other.namespace && self.identity == other.identity
    }
}

impl<Namespace, SliceDomain> Eq for CapsuleNameTreeIdentitySlice<Namespace, SliceDomain>
where
    Namespace: Eq,
    SliceDomain: HashDomain,
{
}

impl<Namespace, SliceDomain> CapsuleNameTreeIdentitySlice<Namespace, SliceDomain>
where
    SliceDomain: HashDomain,
{
    /// Pair a namespace with the existing identity of its independently
    /// archived slice.
    pub const fn new(namespace: Namespace, identity: ContentHash<SliceDomain>) -> Self {
        Self {
            namespace,
            identity,
        }
    }

    /// The component-owned namespace tag.
    pub const fn namespace(&self) -> &Namespace {
        &self.namespace
    }

    /// The existing identity of this independently archived slice.
    pub const fn identity(&self) -> ContentHash<SliceDomain> {
        self.identity
    }
}

/// The canonical structural pre-image for one complete composed nametree.
///
/// Field order and rkyv representation are deliberately the same as the
/// published Capsule implementation: home slice first, followed by borrowed
/// slices in canonical namespace order.
///
/// Construction validates the complete topology. The type deliberately does
/// not implement rkyv deserialization, so an unchecked archive cannot become a
/// safe in-memory canonical pre-image. Call [`derive_identity`](Self::derive_identity)
/// to serialize and hash a validated value.
///
/// ```compile_fail
/// use content_identity::{
///     CapsuleNameTreeIdentityPreimage, DomainSeparation, HashDomain, LayoutVersion,
///     PortableArchive,
/// };
///
/// struct SliceDomain;
///
/// impl HashDomain for SliceDomain {
///     fn separation() -> DomainSeparation {
///         DomainSeparation::Contextual {
///             context: "compile-fail slice domain",
///             layout: LayoutVersion::new(1),
///         }
///     }
/// }
///
/// fn unchecked_restore(bytes: &[u8]) {
///     let _ = CapsuleNameTreeIdentityPreimage::<u8, SliceDomain>::from_archive_bytes(bytes);
/// }
/// ```
#[derive(rkyv::Archive, rkyv::Serialize)]
pub struct CapsuleNameTreeIdentityPreimage<Namespace, SliceDomain>
where
    SliceDomain: HashDomain,
{
    home: CapsuleNameTreeIdentitySlice<Namespace, SliceDomain>,
    borrowed: Vec<CapsuleNameTreeIdentitySlice<Namespace, SliceDomain>>,
}

impl<Namespace, SliceDomain> Clone for CapsuleNameTreeIdentityPreimage<Namespace, SliceDomain>
where
    Namespace: Clone,
    SliceDomain: HashDomain,
{
    fn clone(&self) -> Self {
        Self {
            home: self.home.clone(),
            borrowed: self.borrowed.clone(),
        }
    }
}

impl<Namespace, SliceDomain> fmt::Debug for CapsuleNameTreeIdentityPreimage<Namespace, SliceDomain>
where
    Namespace: fmt::Debug,
    SliceDomain: HashDomain,
{
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("CapsuleNameTreeIdentityPreimage")
            .field("home", &self.home)
            .field("borrowed", &self.borrowed)
            .finish()
    }
}

impl<Namespace, SliceDomain> PartialEq for CapsuleNameTreeIdentityPreimage<Namespace, SliceDomain>
where
    Namespace: PartialEq,
    SliceDomain: HashDomain,
{
    fn eq(&self, other: &Self) -> bool {
        self.home == other.home && self.borrowed == other.borrowed
    }
}

impl<Namespace, SliceDomain> Eq for CapsuleNameTreeIdentityPreimage<Namespace, SliceDomain>
where
    Namespace: Eq,
    SliceDomain: HashDomain,
{
}

impl<Namespace, SliceDomain> CapsuleNameTreeIdentityPreimage<Namespace, SliceDomain>
where
    Namespace: Ord,
    SliceDomain: HashDomain,
{
    /// Validate and assemble a canonical ordered composition.
    pub fn try_new(
        home: CapsuleNameTreeIdentitySlice<Namespace, SliceDomain>,
        borrowed: Vec<CapsuleNameTreeIdentitySlice<Namespace, SliceDomain>>,
    ) -> Result<Self, CapsuleNameTreeTopologyError> {
        let mut positions_by_namespace = BTreeMap::new();
        let mut previous = None;
        for (position, slice) in borrowed.iter().enumerate() {
            if slice.namespace() == home.namespace() {
                return Err(CapsuleNameTreeTopologyError::HomeNamespaceBorrowed {
                    borrowed_position: position,
                });
            }
            if let Some(first_position) = positions_by_namespace.insert(slice.namespace(), position)
            {
                return Err(CapsuleNameTreeTopologyError::DuplicateBorrowedNamespace {
                    first_position,
                    duplicate_position: position,
                });
            }
            if let Some((previous_namespace, previous_position)) = previous {
                if previous_namespace >= slice.namespace() {
                    return Err(CapsuleNameTreeTopologyError::BorrowedNamespacesOutOfOrder {
                        previous_position,
                        current_position: position,
                    });
                }
            }
            previous = Some((slice.namespace(), position));
        }
        Ok(Self { home, borrowed })
    }

    /// The component-owned home slice.
    pub const fn home(&self) -> &CapsuleNameTreeIdentitySlice<Namespace, SliceDomain> {
        &self.home
    }

    /// Borrowed source slices in the consumer-validated canonical order.
    pub fn borrowed(&self) -> &[CapsuleNameTreeIdentitySlice<Namespace, SliceDomain>] {
        &self.borrowed
    }

    /// Derive the composition identity from this validated canonical pre-image.
    pub fn derive_identity(&self) -> Result<ContentHash<CapsuleNameTreeDomain>, ArchiveError>
    where
        Self: for<'serialize> rkyv::Serialize<
                Strategy<Serializer<AlignedVec, ArenaHandle<'serialize>, Share>, rancor::Error>,
            >,
    {
        let bytes = rkyv::to_bytes::<rancor::Error>(self)
            .map_err(|error| ArchiveError::Serialize(error.to_string()))?;
        Ok(ContentHash::derive(bytes.as_ref()))
    }
}
