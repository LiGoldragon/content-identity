use std::any::TypeId;
use std::convert::Infallible;

use content_identity::{
    ContentHash, DomainSeparation, HashDomain, LayoutVersion, ShortDisplay, ShortDisplayError,
    ShortDisplayResolver,
};
use static_assertions::assert_not_impl_any;

struct SchemaDomain;
struct NomosDomain;

impl HashDomain for SchemaDomain {
    fn separation() -> DomainSeparation {
        DomainSeparation::Contextual {
            context: "content-identity short-display schema test",
            layout: LayoutVersion::new(1),
        }
    }
}

impl HashDomain for NomosDomain {
    fn separation() -> DomainSeparation {
        DomainSeparation::Contextual {
            context: "content-identity short-display nomos test",
            layout: LayoutVersion::new(1),
        }
    }
}

struct KnownHashes<Domain: HashDomain> {
    hashes: Vec<ContentHash<Domain>>,
}

impl<Domain: HashDomain> KnownHashes<Domain> {
    fn new(hashes: Vec<ContentHash<Domain>>) -> Self {
        Self { hashes }
    }
}

impl<Domain: HashDomain> ShortDisplayResolver<Domain> for KnownHashes<Domain> {
    type Error = Infallible;

    fn known_hashes(&self) -> Result<&[ContentHash<Domain>], Self::Error> {
        Ok(&self.hashes)
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
enum ResolverFailure {
    Unavailable,
}

struct FailingResolver;

impl ShortDisplayResolver<SchemaDomain> for FailingResolver {
    type Error = ResolverFailure;

    fn known_hashes(&self) -> Result<&[ContentHash<SchemaDomain>], Self::Error> {
        Err(ResolverFailure::Unavailable)
    }
}

#[test]
fn unique_prefix_starts_at_four_characters() {
    let target = ContentHash::<SchemaDomain>::from_bytes([0xab; 32]);
    let resolver = KnownHashes::new(vec![target]);

    assert_eq!(
        target.short(&resolver).expect("short display").as_str(),
        "abab"
    );
}

#[test]
fn collisions_lengthen_through_each_conflicting_prefix() {
    let target = ContentHash::<SchemaDomain>::from_bytes([
        0xde, 0xad, 0xbe, 0xef, 0x11, 0x11, 0x11, 0x11, 0x11, 0x11, 0x11, 0x11, 0x11, 0x11, 0x11,
        0x11, 0x11, 0x11, 0x11, 0x11, 0x11, 0x11, 0x11, 0x11, 0x11, 0x11, 0x11, 0x11, 0x11, 0x11,
        0x11, 0x11,
    ]);
    let resolver = KnownHashes::new(vec![
        target,
        ContentHash::from_bytes([
            0xde, 0xad, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
            0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
            0x00, 0x00, 0x00, 0x00,
        ]),
        ContentHash::from_bytes([
            0xde, 0xad, 0xb0, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
            0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
            0x00, 0x00, 0x00, 0x00,
        ]),
        ContentHash::from_bytes([
            0xde, 0xad, 0xbe, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
            0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
            0x00, 0x00, 0x00, 0x00,
        ]),
    ]);

    assert_eq!(
        target.short(&resolver).expect("short display").as_str(),
        "deadbee"
    );
}

#[test]
fn equal_target_duplicates_do_not_conflict() {
    let target = ContentHash::<SchemaDomain>::from_bytes([0xcd; 32]);
    let resolver = KnownHashes::new(vec![target, target]);

    assert_eq!(
        target.short(&resolver).expect("short display").as_str(),
        "cdcd"
    );
}

#[test]
fn an_omitted_target_without_conflicts_starts_at_four_characters() {
    let target = ContentHash::<SchemaDomain>::from_bytes([0x12; 32]);
    let resolver = KnownHashes::new(vec![]);

    assert_eq!(
        target.short(&resolver).expect("short display").as_str(),
        "1212"
    );
}

#[test]
fn an_omitted_target_still_lengthens_for_a_known_conflict() {
    let target = ContentHash::<SchemaDomain>::from_bytes([
        0xde, 0xad, 0xbe, 0xef, 0x11, 0x11, 0x11, 0x11, 0x11, 0x11, 0x11, 0x11, 0x11, 0x11, 0x11,
        0x11, 0x11, 0x11, 0x11, 0x11, 0x11, 0x11, 0x11, 0x11, 0x11, 0x11, 0x11, 0x11, 0x11, 0x11,
        0x11, 0x11,
    ]);
    let resolver = KnownHashes::new(vec![ContentHash::from_bytes([
        0xde, 0xad, 0xb0, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
        0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
        0x00, 0x00,
    ])]);

    assert_eq!(
        target.short(&resolver).expect("short display").as_str(),
        "deadbe"
    );
}

#[test]
fn a_conflict_can_require_the_full_hash() {
    let target = ContentHash::<SchemaDomain>::from_bytes([0xaa; 32]);
    let mut collider = [0xaa; 32];
    collider[31] = 0xab;
    let resolver = KnownHashes::new(vec![target, ContentHash::from_bytes(collider)]);

    assert_eq!(
        target.short(&resolver).expect("short display").as_str(),
        target.to_hexadecimal()
    );
}

#[test]
fn resolver_failures_remain_typed() {
    let target = ContentHash::<SchemaDomain>::from_bytes([0x34; 32]);

    assert!(matches!(
        target.short(&FailingResolver),
        Err(ShortDisplayError::Resolver(ResolverFailure::Unavailable))
    ));
}

#[test]
fn display_values_keep_the_hash_domain_in_their_type() {
    let schema = ContentHash::<SchemaDomain>::from_bytes([0x56; 32]);
    let nomos = ContentHash::<NomosDomain>::from_bytes([0x56; 32]);
    let schema_resolver = KnownHashes::new(vec![schema]);
    let nomos_resolver = KnownHashes::new(vec![nomos]);
    let schema_display: ShortDisplay<SchemaDomain> =
        schema.short(&schema_resolver).expect("schema display");
    let nomos_display: ShortDisplay<NomosDomain> =
        nomos.short(&nomos_resolver).expect("nomos display");

    assert_ne!(
        TypeId::of::<ShortDisplay<SchemaDomain>>(),
        TypeId::of::<ShortDisplay<NomosDomain>>()
    );
    assert_eq!(schema_display.as_str(), nomos_display.as_str());
}

#[test]
fn short_display_has_no_archive_surface() {
    assert_not_impl_any!(ShortDisplay<SchemaDomain>: rkyv::Archive);
}
