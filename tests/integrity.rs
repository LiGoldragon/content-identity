use content_identity::{
    ContentAddressedHash, ContentHash, DomainSeparation, HashDomain, IntegrityDigest,
    LayoutVersion, PortableArchive,
};
use static_assertions::assert_type_ne_all;

struct ArchiveIntegrity;

impl HashDomain for ArchiveIntegrity {
    fn separation() -> DomainSeparation {
        DomainSeparation::Contextual {
            context: "content-identity 2026 archive integrity witness",
            layout: LayoutVersion::new(1),
        }
    }
}

const INTEGRITY_LOCK: [u8; 32] = [
    0x07, 0x8a, 0x24, 0x4b, 0xd9, 0xaf, 0x42, 0x60, 0x2e, 0x3c, 0x75, 0x28, 0x99, 0xfb, 0xf6, 0x8e,
    0x07, 0xe2, 0x78, 0x6a, 0x3a, 0xd0, 0xd6, 0x34, 0xc5, 0xaa, 0x8a, 0x0b, 0x15, 0xd2, 0xbf, 0x28,
];

#[derive(Clone, rkyv::Archive, rkyv::Deserialize, rkyv::Serialize)]
struct ArchivedFixture(Vec<u16>);

#[test]
fn integrity_has_a_separate_type_and_absolute_lock() {
    assert_type_ne_all!(
        IntegrityDigest<ArchiveIntegrity>,
        ContentAddressedHash,
        content_identity::ContentHash<ArchiveIntegrity>
    );

    let digest = IntegrityDigest::<ArchiveIntegrity>::derive(b"archive payload");
    assert_eq!(digest.bytes(), &INTEGRITY_LOCK);
}

#[test]
fn integrity_digest_round_trips_portably() {
    let digest = IntegrityDigest::<ArchiveIntegrity>::derive(b"archive payload");
    let bytes = digest.to_archive_bytes().expect("archive digest");
    let restored = IntegrityDigest::<ArchiveIntegrity>::from_archive_bytes(bytes.as_ref())
        .expect("restore digest");
    assert_eq!(restored, digest);
}

#[test]
fn retyping_existing_integrity_values_preserves_digest_and_archive_bytes() {
    let fixture = ArchivedFixture(vec![3, 5, 8, 13]);
    let old = ContentHash::<ArchiveIntegrity>::of_core(&fixture).expect("old typed digest");
    let new = IntegrityDigest::<ArchiveIntegrity>::of_core(&fixture).expect("integrity digest");

    assert_eq!(old.bytes(), new.bytes());
    assert_eq!(
        old.to_archive_bytes().expect("archive old").as_ref(),
        new.to_archive_bytes().expect("archive new").as_ref()
    );
}
