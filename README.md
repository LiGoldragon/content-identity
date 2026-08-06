# content-identity

Portable content identity and integrity digests for stringless Core values.

This crate is the dependency-graph leaf of the Protos language family. It
depends only on `rkyv`, `blake3`, and `thiserror`.

## Whole-Capsule identity

`CapsuleIdentity` has three outer variants:

- `Ethos`
- `Nomos`
- `WholeLogos`

Each variant carries the same `ContentAddressedHash` type. The inner hash is
derived from exactly one length-framed byte sequence: canonical encoded
content.

Kind, a domain tag, a layout version, spelling, NameTree projection metadata,
and deployment state do not enter that preimage. The `WholeLogos` variant
distinguishes complete Logos content.

Per-variant constructors and `CapsuleIdentity::variant` expose the stable outer
discriminator. Higher-level Protos contracts use that discriminator to couple a
generic Capsule kind to the one accepted stored variant.

This crate does not compose or verify NameTree projection metadata. It does not
define how module tables relate to Capsules.

## Integrity

`IntegrityDigest<Domain>` is a separate `IntegrityDomain`-typed value for
detecting byte changes. `IntegrityEnvelope<Domain>` carries canonical payload
bytes, the domain's layout version, and that digest. Neither type is a Capsule
identity.

## Other primitives

- `PortableArchive` provides the shared validated rkyv round trip.
- `IntegrityDomain` and `LayoutVersion` define integrity metadata contexts.
- `IdentityHasher` owns raw and length-prefixed BLAKE3 folding.
- `VerifiedCanonicalBody` is the owning codec's attestation that object bytes
  are verified and canonical; `TrueName` derives the opaque deterministic name
  of precisely those bytes.  References remain ordinary canonical body bytes:
  this crate never resolves them.

## Build and test

```sh
nix flake check --max-jobs 0
cargo test
```

Version 0.6.0 provides one content identity: `ContentAddressedHash` over
canonical encoded content.
