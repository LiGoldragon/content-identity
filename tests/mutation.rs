use content_identity::{
    CapsuleIdentity, CapsuleIdentityPreimage, ContentAddressedHash, PortableArchive,
};

#[derive(Clone, Copy, Debug, Eq, PartialEq, rkyv::Archive, rkyv::Deserialize, rkyv::Serialize)]
struct OpaqueCompleteNameTreePin([u8; 32]);

impl AsRef<[u8]> for OpaqueCompleteNameTreePin {
    fn as_ref(&self) -> &[u8] {
        &self.0
    }
}

fn derive(encoded: &[u8], pin_byte: u8) -> ContentAddressedHash {
    CapsuleIdentityPreimage::new(encoded, OpaqueCompleteNameTreePin([pin_byte; 32]))
        .derive_content_addressed_hash()
}

#[test]
fn encoded_content_mutation_moves_the_capsule_hash() {
    assert_ne!(derive(&[1, 2, 3], 9), derive(&[1, 2, 4], 9));
}

#[test]
fn complete_nametree_pin_mutation_moves_the_capsule_hash() {
    assert_ne!(derive(&[1, 2, 3], 9), derive(&[1, 2, 3], 10));
}

#[test]
fn invalid_outer_variant_archive_is_refused() {
    let identity = CapsuleIdentity::Ethos(derive(&[1, 2, 3], 9));
    let bytes = identity.to_archive_bytes().expect("archive identity");

    let mut found_refusal = false;
    for position in 0..bytes.len() {
        let mut mutated = bytes.clone();
        mutated[position] = 0xff;
        if CapsuleIdentity::from_archive_bytes(mutated.as_ref()).is_err() {
            found_refusal = true;
            break;
        }
    }

    assert!(
        found_refusal,
        "at least one single-byte archive mutation must invalidate the outer variant"
    );
}
