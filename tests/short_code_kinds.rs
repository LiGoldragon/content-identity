//! R4 witnesses for the closed capsule-kind short-code family.

use content_identity::{
    CapsuleCodeKind, LogosShortCode, NomosShortCode, PortableArchive, RandomDraw, SchemaShortCode,
    ShortIdentifierMint,
};

#[derive(Clone, Debug)]
struct FixedDraw(u64);

impl RandomDraw for FixedDraw {
    fn draw_u64(&mut self) -> Result<u64, content_identity::ShortIdentifierError> {
        Ok(self.0)
    }
}

#[derive(Clone, rkyv::Archive, rkyv::Deserialize, rkyv::Serialize)]
struct LegacyStringOnlyShortCode(String);

fn schema_code(spelling: &str) -> SchemaShortCode {
    spelling.parse().expect("canonical Schema short code")
}

fn logos_code(spelling: &str) -> LogosShortCode {
    spelling.parse().expect("canonical Logos short code")
}

fn nomos_code(spelling: &str) -> NomosShortCode {
    spelling.parse().expect("canonical Nomos short code")
}

#[test]
fn kinds_are_distinct_identities_with_one_base36_spelling() {
    let schema = schema_code("caps");
    let logos = logos_code("caps");
    let nomos = nomos_code("caps");

    assert_eq!(schema.value(), logos.value());
    assert_eq!(logos.value(), nomos.value());
    assert_eq!(schema.to_string(), "caps");
    assert_eq!(logos.to_string(), "caps");
    assert_eq!(nomos.to_string(), "caps");
    assert_eq!(schema.capsule_kind(), CapsuleCodeKind::Schema);
    assert_eq!(logos.capsule_kind(), CapsuleCodeKind::Logos);
    assert_eq!(nomos.capsule_kind(), CapsuleCodeKind::Nomos);
}

#[test]
fn mints_are_kind_scoped_but_keep_the_canonical_allocation_policy() {
    let schema_zero = SchemaShortCode::from_value(0).expect("schema zero");
    let logos_zero = LogosShortCode::from_value(0).expect("logos zero");
    let nomos_zero = NomosShortCode::from_value(0).expect("nomos zero");
    let mut draws = FixedDraw(0);

    assert_eq!(
        ShortIdentifierMint::<SchemaShortCode>::new([schema_zero])
            .mint_with(&mut draws)
            .expect("Schema mint")
            .to_string(),
        "0001"
    );
    assert_eq!(
        ShortIdentifierMint::<LogosShortCode>::new([logos_zero])
            .mint_with(&mut draws)
            .expect("Logos mint")
            .to_string(),
        "0001"
    );
    assert_eq!(
        ShortIdentifierMint::<NomosShortCode>::new([nomos_zero])
            .mint_with(&mut draws)
            .expect("Nomos mint")
            .to_string(),
        "0001"
    );
}

#[test]
fn archive_restore_checks_the_concrete_kind_and_hashes_the_canonical_archive() {
    let schema = schema_code("caps");
    let logos = logos_code("caps");
    let nomos = nomos_code("caps");

    let schema_archive = schema.to_archive_bytes().expect("Schema archive");
    let logos_archive = logos.to_archive_bytes().expect("Logos archive");
    let nomos_archive = nomos.to_archive_bytes().expect("Nomos archive");
    let legacy_archive = LegacyStringOnlyShortCode("caps".to_owned())
        .to_archive_bytes()
        .expect("legacy archive");

    assert_ne!(schema_archive.as_ref(), legacy_archive.as_ref());
    assert_ne!(schema_archive.as_ref(), logos_archive.as_ref());
    assert_ne!(logos_archive.as_ref(), nomos_archive.as_ref());
    assert_eq!(
        SchemaShortCode::from_archive_bytes(schema_archive.as_ref()).expect("Schema restore"),
        schema
    );
    assert_eq!(
        LogosShortCode::from_archive_bytes(logos_archive.as_ref()).expect("Logos restore"),
        logos
    );
    assert_eq!(
        NomosShortCode::from_archive_bytes(nomos_archive.as_ref()).expect("Nomos restore"),
        nomos
    );
    assert!(NomosShortCode::from_archive_bytes(schema_archive.as_ref()).is_err());
    assert!(SchemaShortCode::from_archive_bytes(logos_archive.as_ref()).is_err());

    assert_ne!(
        schema
            .archive_identity()
            .expect("Schema archive identity")
            .bytes(),
        logos
            .archive_identity()
            .expect("Logos archive identity")
            .bytes()
    );
    assert_ne!(
        logos
            .archive_identity()
            .expect("Logos archive identity")
            .bytes(),
        nomos
            .archive_identity()
            .expect("Nomos archive identity")
            .bytes()
    );
}

const SCHEMA_CAPS_ARCHIVE: [u8; 9] = [0, 99, 97, 112, 115, 255, 255, 255, 255];
const LOGOS_CAPS_ARCHIVE: [u8; 9] = [1, 99, 97, 112, 115, 255, 255, 255, 255];
const NOMOS_CAPS_ARCHIVE: [u8; 9] = [2, 99, 97, 112, 115, 255, 255, 255, 255];
const SCHEMA_CAPS_ARCHIVE_IDENTITY: [u8; 32] = [
    64, 116, 136, 248, 189, 87, 144, 74, 106, 202, 65, 34, 5, 157, 254, 159, 175, 249, 106, 1, 141,
    202, 240, 184, 237, 111, 127, 36, 180, 17, 255, 225,
];
const LOGOS_CAPS_ARCHIVE_IDENTITY: [u8; 32] = [
    226, 150, 164, 226, 89, 28, 44, 166, 65, 11, 243, 142, 113, 161, 43, 55, 197, 111, 91, 176,
    244, 150, 247, 233, 240, 77, 198, 119, 30, 81, 202, 119,
];
const NOMOS_CAPS_ARCHIVE_IDENTITY: [u8; 32] = [
    246, 109, 20, 56, 1, 212, 218, 17, 94, 30, 118, 63, 241, 36, 113, 156, 201, 99, 143, 3, 141,
    10, 202, 95, 97, 69, 180, 214, 191, 83, 6, 174,
];

/// R4 changes the archive shape deliberately; these are fresh, nonzero
/// absolute locks for every ruled capsule kind and its typed hash witness.
#[test]
fn r4_kind_archives_and_identities_are_absolute() {
    let schema = schema_code("caps");
    let logos = logos_code("caps");
    let nomos = nomos_code("caps");

    assert_eq!(
        schema.to_archive_bytes().expect("Schema archive").as_ref(),
        SCHEMA_CAPS_ARCHIVE
    );
    assert_eq!(
        logos.to_archive_bytes().expect("Logos archive").as_ref(),
        LOGOS_CAPS_ARCHIVE
    );
    assert_eq!(
        nomos.to_archive_bytes().expect("Nomos archive").as_ref(),
        NOMOS_CAPS_ARCHIVE
    );
    assert_eq!(
        schema.archive_identity().expect("Schema identity").bytes(),
        &SCHEMA_CAPS_ARCHIVE_IDENTITY
    );
    assert_eq!(
        logos.archive_identity().expect("Logos identity").bytes(),
        &LOGOS_CAPS_ARCHIVE_IDENTITY
    );
    assert_eq!(
        nomos.archive_identity().expect("Nomos identity").bytes(),
        &NOMOS_CAPS_ARCHIVE_IDENTITY
    );
}
