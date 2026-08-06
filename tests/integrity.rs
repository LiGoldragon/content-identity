use content_identity::{
    ContentAddressedHash, IntegrityDigest, IntegrityDomain, LayoutVersion, PortableArchive,
};
use static_assertions::assert_type_ne_all;

struct ArchiveIntegrity;

impl IntegrityDomain for ArchiveIntegrity {
    fn context() -> &'static str {
        "content-identity 2026 archive integrity witness"
    }

    fn layout_version() -> LayoutVersion {
        LayoutVersion::new(1)
    }
}

const INTEGRITY_LOCK: [u8; 32] = [
    0x07, 0x8a, 0x24, 0x4b, 0xd9, 0xaf, 0x42, 0x60, 0x2e, 0x3c, 0x75, 0x28, 0x99, 0xfb, 0xf6, 0x8e,
    0x07, 0xe2, 0x78, 0x6a, 0x3a, 0xd0, 0xd6, 0x34, 0xc5, 0xaa, 0x8a, 0x0b, 0x15, 0xd2, 0xbf, 0x28,
];

#[test]
fn integrity_has_a_separate_type_and_absolute_lock() {
    assert_type_ne_all!(IntegrityDigest<ArchiveIntegrity>, ContentAddressedHash);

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
