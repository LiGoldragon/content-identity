use content_identity::{
    CapsuleIdentity, CapsuleIdentityPreimage, CapsuleIdentityVariant, ContentAddressedHash,
    DomainSeparation, HashDomain, LayoutVersion, PortableArchive,
};
use static_assertions::assert_type_ne_all;

#[derive(Clone, Copy, Debug, Eq, PartialEq, rkyv::Archive, rkyv::Deserialize, rkyv::Serialize)]
struct OpaqueCompleteNameTreePin([u8; 32]);

struct PerItemLogosDomain;

impl HashDomain for PerItemLogosDomain {
    fn separation() -> DomainSeparation {
        DomainSeparation::Contextual {
            context: "content-identity per-item logos type witness",
            layout: LayoutVersion::new(1),
        }
    }
}

impl AsRef<[u8]> for OpaqueCompleteNameTreePin {
    fn as_ref(&self) -> &[u8] {
        &self.0
    }
}

const CAPSULE_HASH_LOCK: [u8; 32] = [
    0x10, 0xbb, 0x12, 0xb4, 0x91, 0x3f, 0x35, 0x6e, 0xd5, 0x01, 0x6b, 0x77, 0x28, 0xb2, 0x3a, 0x55,
    0xb6, 0xa2, 0x57, 0xf7, 0xa5, 0x86, 0xe5, 0x74, 0x3a, 0x38, 0x72, 0x6d, 0xda, 0x28, 0x81, 0xce,
];

// Version 1 fixes the portable rkyv representation introduced by
// content-identity 0.4. Any intentional representation change replaces these
// literals under a new archive-version name.
const CAPSULE_IDENTITY_RKYV_ARCHIVE_V1: &[u8] = &[
    0x02, 0x10, 0xbb, 0x12, 0xb4, 0x91, 0x3f, 0x35, 0x6e, 0xd5, 0x01, 0x6b, 0x77, 0x28, 0xb2, 0x3a,
    0x55, 0xb6, 0xa2, 0x57, 0xf7, 0xa5, 0x86, 0xe5, 0x74, 0x3a, 0x38, 0x72, 0x6d, 0xda, 0x28, 0x81,
    0xce,
];
const CAPSULE_PREIMAGE_RKYV_ARCHIVE_V1: &[u8] = &[
    0x10, 0x20, 0x30, 0x40, 0xfc, 0xff, 0xff, 0xff, 0x04, 0x00, 0x00, 0x00, 0xa5, 0xa5, 0xa5, 0xa5,
    0xa5, 0xa5, 0xa5, 0xa5, 0xa5, 0xa5, 0xa5, 0xa5, 0xa5, 0xa5, 0xa5, 0xa5, 0xa5, 0xa5, 0xa5, 0xa5,
    0xa5, 0xa5, 0xa5, 0xa5, 0xa5, 0xa5, 0xa5, 0xa5, 0xa5, 0xa5, 0xa5, 0xa5,
];

fn preimage() -> CapsuleIdentityPreimage<OpaqueCompleteNameTreePin> {
    CapsuleIdentityPreimage::new(
        [0x10, 0x20, 0x30, 0x40],
        OpaqueCompleteNameTreePin([0xa5; 32]),
    )
}

#[test]
fn pure_content_hash_has_a_fresh_absolute_lock() {
    let hash = preimage().derive_content_addressed_hash();
    assert_eq!(hash.bytes(), &CAPSULE_HASH_LOCK);
}

#[test]
fn pure_content_hash_matches_the_two_framed_inputs_exactly() {
    let preimage = preimage();
    let mut oracle = blake3::Hasher::new();
    oracle.update(&(preimage.encoded_content().len() as u64).to_le_bytes());
    oracle.update(preimage.encoded_content());
    oracle.update(&(preimage.complete_nametree_pin_hash().as_ref().len() as u64).to_le_bytes());
    oracle.update(preimage.complete_nametree_pin_hash().as_ref());

    assert_eq!(
        preimage.derive_content_addressed_hash().bytes(),
        oracle.finalize().as_bytes()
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
fn whole_logos_identity_is_not_a_domain_typed_per_item_hash() {
    let _ = PerItemLogosDomain;
    assert_type_ne_all!(
        CapsuleIdentity,
        content_identity::ContentHash<PerItemLogosDomain>,
        ContentAddressedHash
    );
}

#[test]
fn capsule_identity_and_preimage_round_trip_portably() {
    let preimage = preimage();
    let preimage_bytes = preimage.to_archive_bytes().expect("archive preimage");
    let restored_preimage =
        CapsuleIdentityPreimage::<OpaqueCompleteNameTreePin>::from_archive_bytes(
            preimage_bytes.as_ref(),
        )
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
        CAPSULE_PREIMAGE_RKYV_ARCHIVE_V1,
        "an intentional preimage representation change needs a new archive-version lock"
    );

    let identity = CapsuleIdentity::whole_logos(preimage.derive_content_addressed_hash());
    let identity_bytes = identity.to_archive_bytes().expect("archive identity");
    assert_eq!(
        identity_bytes.as_ref(),
        CAPSULE_IDENTITY_RKYV_ARCHIVE_V1,
        "an intentional identity representation change needs a new archive-version lock"
    );
}
