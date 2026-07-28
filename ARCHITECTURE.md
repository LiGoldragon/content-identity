# content-identity architecture

## Boundary

`content-identity` is the leaf of the Protos micro-repository graph. It owns
portable archive, hashing, whole-Capsule identity, integrity, and transient
short-display primitives. It depends on no Protos component.

It does not own:

- encoded language values;
- NameTree composition or verification;
- nested module tables;
- Capsule storage;
- emitted identifier spelling.

## Whole-Capsule identity

`CapsuleIdentityPreimage<CompleteNameTreePinHash>` is a private-field positional
pair:

```text
(canonical encoded content bytes, opaque complete-NameTree pin hash)
```

The pin type is generic and contributes only its caller-supplied canonical
bytes. This crate neither inspects its structure nor asserts that it is valid.

Derivation starts an unprimed BLAKE3 hasher and folds each of those two byte
sequences with the shared `u64` little-endian length prefix. No kind, hash
domain, layout version, table address, or NameTree composition enters the
preimage.

`ContentAddressedHash` holds the resulting private `[u8; 32]`. It exposes an
exact-byte constructor and read-only byte accessor.

`CapsuleIdentity` is the sole whole-Capsule kind carrier:

```text
Ethos(ContentAddressedHash)
Nomos(ContentAddressedHash)
WholeLogos(ContentAddressedHash)
```

`WholeLogos` names complete encoded Logos and is distinct from the existing
domain-typed per-item Logos hash. There is no Rust variant because Rust remains
a textual projection.

`CapsuleIdentityVariant` is a stable read-only discriminator for the outer
variant. Per-variant constructors and `variant()` let Protos map its own sealed
generic Capsule-kind markers to the one accepted stored variant. This crate
does not own those marker types or the checked Capsule archive constructor.

## Integrity is separate

`IntegrityDigest<Domain>` is a different Rust and archive type from
`ContentAddressedHash`, `CapsuleIdentity`, and `ContentHash<Domain>`. It derives
through the domain's existing contextual or frozen-magic discipline.

`IntegrityEnvelope<Domain>` contains:

```text
(layout version, integrity digest, canonical payload bytes)
```

Its `verify` operation re-derives the integrity digest. It does not produce or
verify a Capsule identity.

`IntegrityDigest<Domain>` deliberately retains the same domain derivation and
rkyv byte layout as `ContentHash<Domain>`. Existing integrity-only fields can be
retyped without moving their bytes.

## Existing per-item hashes

`ContentHash<Domain>` preserves the current domain-separated,
layout-versioned per-item derivation API. This release does not remove that
behavior and does not decide whether recursive per-item hashing belongs in the
future model.

## Short displays

`ShortDisplay<Domain>` is computed from a full `ContentHash<Domain>` and a
borrowed resolver scope. The spelling is private, cannot be archived, and may
lengthen as the scope changes. There is no stored short-code state.

## Portable archive

`PortableArchive` centralizes the fixed little-endian, 32-bit-pointer,
unaligned rkyv discipline with validation on read. Whole-Capsule identities,
their preimages, integrity digests, and existing domain-typed hashes use this
surface.

## Witnesses

- `tests/capsule_identity.rs` proves the pure two-input preimage, identical inner
  hashes across outer kinds, kind-distinct identities, the separate
  `WholeLogos` surface, archive round trips, version-1 absolute rkyv locks for
  the identity and preimage, and a fresh absolute digest lock.
- `tests/integrity.rs` proves identity/integrity type separation, archive
  round-trip behavior, byte-identical retyping of existing integrity fields,
  and a fresh integrity lock.
- `tests/mutation.rs` proves encoded-content and opaque-pin mutations move the
  Capsule hash and deliberately corrupts the version-1 enum discriminant to
  prove invalid outer variants are refused.
- `tests/derivation.rs` preserves current per-item hash behavior and proves the
  integrity envelope.
- `tests/byte_compatibility.rs` preserves the sema-engine digest-folding oracles.
- `tests/short_display.rs` proves resolver-scoped transient display behavior and
  absence of an archive surface.

## Code map

- `src/capsule.rs` — pure-content whole-Capsule hash, preimage, outer variants.
- `src/integrity.rs` — domain-typed integrity digest.
- `src/envelope.rs` — integrity envelope.
- `src/hash.rs` — existing domain-typed per-item content hash.
- `src/domain.rs` — existing hash/integrity domain disciplines.
- `src/hasher.rs` — shared BLAKE3 folding.
- `src/portable.rs` — validated portable archive.
- `src/short_display.rs` — ephemeral short display.
- `src/error.rs` — archive-boundary errors.
