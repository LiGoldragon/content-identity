# content-identity architecture

`content-identity` is the dependency-graph leaf for portable archives, pure
content identity, and integrity metadata. It depends on no Protos component.

`ContentAddressedHash::derive` has exactly one preimage: canonical encoded
content bytes, folded length-prefixed into an unprimed BLAKE3 hasher. It carries
no kind, domain, layout, spelling, projection, provenance, cache, or deployment
state. `CapsuleIdentity` carries kind only in its outer variant:

```text
Ethos(ContentAddressedHash)
Nomos(ContentAddressedHash)
WholeLogos(ContentAddressedHash)
```

`IntegrityDigest<Domain>` is distinct metadata. Its `IntegrityDomain` provides
a BLAKE3 derive-key context and explicit `LayoutVersion`; `IntegrityEnvelope`
stores that version, its integrity digest, and canonical payload bytes.
Integrity never substitutes for content identity.

`PortableArchive` centralizes the validated little-endian rkyv discipline for
identity and integrity values. `IdentityHasher` centralizes raw and
length-prefixed BLAKE3 folding.

The witnesses prove the single content preimage and portable identity round
trips (`tests/capsule_identity.rs`), integrity separation and round trips
(`tests/integrity.rs`), and content mutation/projection exclusion
(`tests/mutation.rs`).

Code lives in `src/capsule.rs`, `src/domain.rs`, `src/integrity.rs`,
`src/envelope.rs`, `src/hasher.rs`, `src/portable.rs`, and `src/error.rs`.
