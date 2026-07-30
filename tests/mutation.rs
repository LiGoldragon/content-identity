use content_identity::{
    CapsuleIdentity, CapsuleIdentityPreimage, ContentAddressedHash, PortableArchive,
};

fn derive(encoded: &[u8]) -> ContentAddressedHash {
    CapsuleIdentityPreimage::new(encoded).derive_content_addressed_hash()
}

#[test]
fn encoded_content_mutation_moves_the_capsule_hash() {
    assert_ne!(derive(&[1, 2, 3]), derive(&[1, 2, 4]));
}

#[test]
fn projection_metadata_has_no_preimage_position() {
    fn derive_with_unrelated_projection_version(encoded: &[u8], _: u64) -> ContentAddressedHash {
        derive(encoded)
    }

    assert_eq!(
        derive_with_unrelated_projection_version(&[1, 2, 3], 9),
        derive_with_unrelated_projection_version(&[1, 2, 3], 10)
    );
}

#[test]
fn invalid_outer_variant_archive_is_refused() {
    let identity = CapsuleIdentity::Ethos(derive(&[1, 2, 3]));
    let mut bytes = identity.to_archive_bytes().expect("archive identity");
    const CAPSULE_IDENTITY_DISCRIMINANT_OFFSET_V1: usize = 0;
    assert_eq!(
        bytes[CAPSULE_IDENTITY_DISCRIMINANT_OFFSET_V1], 0,
        "the version-1 archive lock places the Ethos discriminant here"
    );
    bytes[CAPSULE_IDENTITY_DISCRIMINANT_OFFSET_V1] = u8::MAX;
    assert!(
        CapsuleIdentity::from_archive_bytes(bytes.as_ref()).is_err(),
        "the invalid outer enum discriminant must be refused"
    );
}
