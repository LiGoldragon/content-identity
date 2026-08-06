use content_identity::{
    CapsuleIdentity, CapsuleIdentityPreimage, CapsuleIdentityVariant, ContentAddressedHash,
    PortableArchive, TrueName, VerifiedCanonicalBody,
};

const CAPSULE_HASH_LOCK: [u8; 32] = [
    0x89, 0x6a, 0x19, 0x15, 0x5c, 0x73, 0x34, 0xd4, 0xba, 0x41, 0xf1, 0x4b, 0x34, 0x81, 0x12, 0xd8,
    0x46, 0xbd, 0x43, 0x3e, 0x6e, 0x62, 0x8d, 0xf7, 0x9b, 0x1e, 0xc2, 0xf8, 0x86, 0x65, 0x56, 0x18,
];

// Version 2 fixes the content-only portable representation introduced by
// content-identity 0.5. Any intentional representation change replaces these
// literals under a new archive-version name.
const CAPSULE_IDENTITY_RKYV_ARCHIVE_V2: &[u8] = &[
    0x02, 0x89, 0x6a, 0x19, 0x15, 0x5c, 0x73, 0x34, 0xd4, 0xba, 0x41, 0xf1, 0x4b, 0x34, 0x81, 0x12,
    0xd8, 0x46, 0xbd, 0x43, 0x3e, 0x6e, 0x62, 0x8d, 0xf7, 0x9b, 0x1e, 0xc2, 0xf8, 0x86, 0x65, 0x56,
    0x18,
];
const CAPSULE_PREIMAGE_RKYV_ARCHIVE_V2: &[u8] = &[
    0x10, 0x20, 0x30, 0x40, 0xfc, 0xff, 0xff, 0xff, 0x04, 0x00, 0x00, 0x00,
];

fn preimage() -> CapsuleIdentityPreimage {
    CapsuleIdentityPreimage::new([0x10, 0x20, 0x30, 0x40])
}

#[test]
fn pure_content_hash_has_a_fresh_absolute_lock() {
    let hash = preimage().derive_content_addressed_hash();
    assert_eq!(hash.bytes(), &CAPSULE_HASH_LOCK);
}

#[test]
fn pure_content_hash_matches_the_single_framed_input_exactly() {
    let preimage = preimage();
    let mut oracle = blake3::Hasher::new();
    oracle.update(&(preimage.encoded_content().len() as u64).to_le_bytes());
    oracle.update(preimage.encoded_content());

    assert_eq!(
        preimage.derive_content_addressed_hash().bytes(),
        oracle.finalize().as_bytes()
    );
}

#[test]
fn content_hash_constructor_is_the_same_single_derivation() {
    let preimage = preimage();
    assert_eq!(
        ContentAddressedHash::derive(preimage.encoded_content()),
        preimage.derive_content_addressed_hash()
    );
}

#[test]
fn true_name_is_opaque_and_derived_only_from_verified_canonical_body() {
    let body = VerifiedCanonicalBody::from_verified_bytes([0x10, 0x20, 0x30, 0x40]);
    let same_body = VerifiedCanonicalBody::from_verified_bytes([0x10, 0x20, 0x30, 0x40]);
    let changed_body = VerifiedCanonicalBody::from_verified_bytes([0x10, 0x20, 0x30, 0x41]);

    assert_eq!(TrueName::derive(&body), TrueName::derive(&same_body));
    assert_ne!(TrueName::derive(&body), TrueName::derive(&changed_body));
    assert_eq!(
        TrueName::derive(&body).content_identity(),
        ContentAddressedHash::derive(body.bytes())
    );
}

#[test]
fn kind_exists_only_in_the_outer_variant() {
    let hash = preimage().derive_content_addressed_hash();
    let ethos = CapsuleIdentity::ethos(hash);
    let nomos = CapsuleIdentity::nomos(hash);
    let whole_logos = CapsuleIdentity::whole_logos(hash);

    assert_ne!(ethos, nomos);
    assert_ne!(nomos, whole_logos);
    assert_eq!(ethos.variant(), CapsuleIdentityVariant::Ethos);
    assert_eq!(nomos.variant(), CapsuleIdentityVariant::Nomos);
    assert_eq!(whole_logos.variant(), CapsuleIdentityVariant::WholeLogos);
    assert_eq!(ethos.content_addressed_hash(), hash);
    assert_eq!(nomos.content_addressed_hash(), hash);
    assert_eq!(whole_logos.content_addressed_hash(), hash);
}

#[test]
fn capsule_identity_and_preimage_round_trip_portably() {
    let preimage = preimage();
    let preimage_bytes = preimage.to_archive_bytes().expect("archive preimage");
    let restored_preimage = CapsuleIdentityPreimage::from_archive_bytes(preimage_bytes.as_ref())
        .expect("restore preimage");
    assert_eq!(restored_preimage, preimage);

    let identity = CapsuleIdentity::whole_logos(preimage.derive_content_addressed_hash());
    let identity_bytes = identity.to_archive_bytes().expect("archive identity");
    let restored_identity =
        CapsuleIdentity::from_archive_bytes(identity_bytes.as_ref()).expect("restore identity");
    assert_eq!(restored_identity, identity);
}

#[test]
fn capsule_identity_and_preimage_have_versioned_archive_locks() {
    let preimage = preimage();
    let preimage_bytes = preimage.to_archive_bytes().expect("archive preimage");
    assert_eq!(
        preimage_bytes.as_ref(),
        CAPSULE_PREIMAGE_RKYV_ARCHIVE_V2,
        "an intentional preimage representation change needs a new archive-version lock"
    );

    let identity = CapsuleIdentity::whole_logos(preimage.derive_content_addressed_hash());
    let identity_bytes = identity.to_archive_bytes().expect("archive identity");
    assert_eq!(
        identity_bytes.as_ref(),
        CAPSULE_IDENTITY_RKYV_ARCHIVE_V2,
        "an intentional identity representation change needs a new archive-version lock"
    );
}
