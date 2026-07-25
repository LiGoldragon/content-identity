//! Compatibility locks for primitives relocated from published `protos`.

use content_identity::{
    CapsuleNameTreeDomain, CapsuleNameTreeIdentityPreimage, CapsuleNameTreeIdentitySlice,
    CapsuleNameTreeTopologyError, ContentHash, DomainSeparation, HashDomain, LayoutVersion,
    PortableArchive, ShortCode, ShortIdentifierError,
};

#[derive(
    Clone,
    Copy,
    Debug,
    Eq,
    Ord,
    PartialEq,
    PartialOrd,
    rkyv::Archive,
    rkyv::Deserialize,
    rkyv::Serialize,
)]
enum FixtureNamespace {
    Schema,
    Logos,
    LogosStandard,
    Nomos,
    Fixture,
}

#[derive(Clone, Debug, Eq, PartialEq, rkyv::Archive, rkyv::Deserialize, rkyv::Serialize)]
struct FixtureName(String);

#[derive(Clone, Debug, Eq, PartialEq, rkyv::Archive, rkyv::Deserialize, rkyv::Serialize)]
struct FixtureNameSlice {
    namespace: FixtureNamespace,
    names: Vec<FixtureName>,
}

struct FixtureNameTableDomain;

impl HashDomain for FixtureNameTableDomain {
    fn separation() -> DomainSeparation {
        DomainSeparation::Contextual {
            context: "name-table 2026 sliced identifier space",
            layout: LayoutVersion::new(3),
        }
    }
}

#[derive(Clone, rkyv::Archive, rkyv::Deserialize, rkyv::Serialize)]
struct PublishedShortCode(String);

#[test]
fn capsule_nametree_domain_preserves_the_published_absolute_digest() {
    let schema = FixtureNameSlice {
        namespace: FixtureNamespace::Schema,
        names: vec![FixtureName("SchemaRoot".to_owned())],
    };
    let logos = FixtureNameSlice {
        namespace: FixtureNamespace::Logos,
        names: vec![FixtureName("LogosRoot".to_owned())],
    };
    let preimage = CapsuleNameTreeIdentityPreimage::try_new(
        CapsuleNameTreeIdentitySlice::new(
            FixtureNamespace::Logos,
            ContentHash::<FixtureNameTableDomain>::of_core(&logos).expect("logos slice identity"),
        ),
        vec![CapsuleNameTreeIdentitySlice::new(
            FixtureNamespace::Schema,
            ContentHash::<FixtureNameTableDomain>::of_core(&schema).expect("schema slice identity"),
        )],
    )
    .expect("canonical topology");

    let relocated = preimage.derive_identity().expect("nametree identity");
    let published = ContentHash::<CapsuleNameTreeDomain>::from_bytes([
        0x0b, 0xf5, 0x4b, 0x98, 0xdc, 0x62, 0xbc, 0xbc, 0x34, 0x47, 0x6d, 0xef, 0x5d, 0xf6, 0xfd,
        0x80, 0xea, 0x53, 0xc3, 0xd7, 0x98, 0xa3, 0xd8, 0x36, 0xf6, 0x3b, 0x3c, 0x59, 0x1e, 0x1c,
        0x5c, 0x33,
    ]);

    assert_eq!(relocated, published);
}

fn fixture_slice(
    namespace: FixtureNamespace,
    identity_byte: u8,
) -> CapsuleNameTreeIdentitySlice<FixtureNamespace, FixtureNameTableDomain> {
    CapsuleNameTreeIdentitySlice::new(namespace, ContentHash::from_bytes([identity_byte; 32]))
}

#[test]
fn canonical_nametree_topology_constructs() {
    let preimage = CapsuleNameTreeIdentityPreimage::try_new(
        fixture_slice(FixtureNamespace::Logos, 1),
        vec![
            fixture_slice(FixtureNamespace::Schema, 2),
            fixture_slice(FixtureNamespace::LogosStandard, 3),
            fixture_slice(FixtureNamespace::Nomos, 4),
        ],
    )
    .expect("strictly ordered distinct borrowed namespaces");

    assert_eq!(preimage.borrowed().len(), 3);
}

#[test]
fn nametree_topology_rejects_borrowing_the_home_namespace() {
    let result = CapsuleNameTreeIdentityPreimage::try_new(
        fixture_slice(FixtureNamespace::Logos, 1),
        vec![fixture_slice(FixtureNamespace::Logos, 2)],
    );

    assert!(matches!(
        result,
        Err(CapsuleNameTreeTopologyError::HomeNamespaceBorrowed {
            borrowed_position: 0
        })
    ));
}

#[test]
fn nametree_topology_rejects_duplicate_borrowed_namespaces() {
    let result = CapsuleNameTreeIdentityPreimage::try_new(
        fixture_slice(FixtureNamespace::Logos, 1),
        vec![
            fixture_slice(FixtureNamespace::Schema, 2),
            fixture_slice(FixtureNamespace::Schema, 3),
        ],
    );

    assert!(matches!(
        result,
        Err(CapsuleNameTreeTopologyError::DuplicateBorrowedNamespace {
            first_position: 0,
            duplicate_position: 1
        })
    ));
}

#[test]
fn nametree_topology_rejects_out_of_order_borrowed_namespaces() {
    let result = CapsuleNameTreeIdentityPreimage::try_new(
        fixture_slice(FixtureNamespace::Fixture, 1),
        vec![
            fixture_slice(FixtureNamespace::Logos, 2),
            fixture_slice(FixtureNamespace::Schema, 3),
        ],
    );

    assert!(matches!(
        result,
        Err(CapsuleNameTreeTopologyError::BorrowedNamespacesOutOfOrder {
            previous_position: 0,
            current_position: 1
        })
    ));
}

#[test]
fn short_code_value_and_spelling_boundaries_are_absolute() {
    let witnesses = [
        ("0000", 0),
        ("0001", 1),
        ("000z", 35),
        ("0010", 36),
        ("zzzz", 1_679_615),
        ("10000", 1_679_616),
        ("zzzzzzz", 78_364_164_095),
    ];

    for (spelling, value) in witnesses {
        let parsed = spelling.parse::<ShortCode>().expect("canonical code");
        assert_eq!(parsed.value(), value);
        assert_eq!(parsed.to_string(), spelling);
        assert_eq!(ShortCode::from_value(value).expect("bounded value"), parsed);
    }
}

#[test]
fn short_code_rejects_noncanonical_or_out_of_range_boundaries() {
    assert_eq!(
        "00000".parse::<ShortCode>(),
        Err(ShortIdentifierError::NonCanonicalSpelling)
    );
    assert_eq!(
        "ABC1".parse::<ShortCode>(),
        Err(ShortIdentifierError::InvalidAlphabet)
    );
    assert_eq!(
        ShortCode::from_value(78_364_164_096),
        Err(ShortIdentifierError::ValueOutOfRange {
            found: 78_364_164_096
        })
    );
}

#[test]
fn numeric_short_code_preserves_the_published_string_archive() {
    for spelling in ["0000", "caps", "zzzzzzz"] {
        let relocated = spelling
            .parse::<ShortCode>()
            .expect("canonical code")
            .to_archive_bytes()
            .expect("relocated archive");
        let published = PublishedShortCode(spelling.to_owned())
            .to_archive_bytes()
            .expect("published archive");
        assert_eq!(relocated.as_ref(), published.as_ref());

        let restored =
            ShortCode::from_archive_bytes(relocated.as_ref()).expect("restore relocated archive");
        assert_eq!(restored.to_string(), spelling);
    }
}
