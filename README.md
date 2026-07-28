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
derived from exactly two length-framed byte sequences:

1. canonical encoded content;
2. an opaque, already-composed complete-NameTree pin hash supplied by the
   caller.

Kind, a domain tag, and a layout version do not enter that preimage. The
`WholeLogos` variant distinguishes complete Logos content from the existing
domain-typed per-item Logos hashes.

Per-variant constructors and `CapsuleIdentity::variant` expose the stable outer
discriminator. Higher-level Protos contracts use that discriminator to couple a
generic Capsule kind to the one accepted stored variant.

This crate does not compose or verify the complete-NameTree pin. It does not
define how module tables relate to Capsules.

## Integrity

`IntegrityDigest<Domain>` is a separate domain-typed value for detecting byte
changes. `IntegrityEnvelope<Domain>` carries canonical payload bytes, the
domain's layout version, and that digest. Neither type is a Capsule identity.

`ContentHash<Domain>` remains available for existing per-item derivations. Its
continued presence preserves current behavior without deciding whether
recursive per-item content identities should become part of the larger design.
Retyping existing integrity-only values to `IntegrityDigest<Domain>` preserves
both digest bytes and their rkyv representation.

## Other primitives

- `PortableArchive` provides the shared validated rkyv round trip.
- `HashDomain`, `DomainSeparation`, and `LayoutVersion` preserve existing
  domain-typed derivations and storage-compatible integrity conventions.
- `IdentityHasher` owns raw and length-prefixed BLAKE3 folding.
- `ShortDisplay` is a transient resolver-scoped view of a full
  `ContentHash<Domain>`. It has no archive surface and is never stored identity.

## Build and test

```sh
nix flake check
cargo test
```

Version 0.4.0 introduces variant-only whole-Capsule identity, separates
integrity digests from identity, removes the former composed-NameTree topology
projection, and preserves existing per-item hash behavior.
