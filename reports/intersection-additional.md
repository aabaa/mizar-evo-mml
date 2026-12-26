# Two intersection laws · 26 December 2026 JST

The [new module](../mathematics/set_theory/inclusion/intersection_additional.miz)
passed one native development comparison on the first attempt. The two new
proofs correspond to **XBOOLE_1 T108 and T116**. The second is the 115th
live theorem. Slot T115 is canceled.

## Statements and proofs

All variables range over arbitrary sets, including empty sets. Both
`take` steps name intersections already present in the conclusions.

- **T108 · IntersectionInUpperBound** (lines 10–30). If X ⊆ A, then
  X ∩ Y ⊆ A. The first projection of Base `IntersectionLowerBound` gives
  X ∩ Y ⊆ X. Apply [SubsetTrans](../mathematics/set_theory/inclusion/subset_trans.miz)
  to X ∩ Y, X and A. There is no condition on Y.
- **T116 · IntersectionSelfDistributivity** (lines 33–51).
  X ∩ (Y ∩ Z) = (X ∩ Y) ∩ (X ∩ Z). Take the right side as U. For every
  object t, `SetIntersectionDef` expands membership on the left to
  t ∈ X ∧ (t ∈ Y ∧ t ∈ Z), and membership in U to
  (t ∈ X ∧ t ∈ Y) ∧ (t ∈ X ∧ t ∈ Z). In the forward direction reuse
  t ∈ X in both pairs. In reverse retain it once and collect t ∈ Y and
  t ∈ Z. This proves `same_members` by `MemberAgreementDef`.
  `SetExtensionality` then gives the equality.

## Source correspondence

The local XBOOLE_1 member of Mizar 8.1.15 / MML 5.106.1517 has 31,313
bytes and 1,404 lines. Its SHA-256 is
`6561c5eb6f3b401ff4520cb68d934981d1cc53ff97fb17930c56d2be08378fc6`.
It and both license documents matched the [source lock](../provenance/mml-source.lock.json).
See [NOTICE](../NOTICE) for attribution. The native statements and proofs
were written independently. No upstream article was imported or copied.

A static scan counted theorem headers outside comments and reserved one
slot for the cancellation marker on line 1376. All 116 live headers in
117 slots agree with the [item index](../doc/design/first100/items-01-25.tsv).
The 114th live theorem ends at line 1374. The next header, on line 1378,
therefore occupies T116. The set reservation is on line 29.

Lines below are one-based and inclusive. Byte ranges are zero-based,
end-exclusive and include the last line feed. SHA-256 covers the raw
slice. T57 ends on its declaration line.

| Item and slice | Lines | Bytes | SHA-256 |
| --- | --- | --- | --- |
| T57 declaration and item | 820–821 | [18810, 18843) | `71e7951cc48d93439a419d7f58aecc5efd351cf3a5bb8592bdb31c355e0af0e6` |
| T60 declaration | 836–837 | [19054, 19096) | `74767db838dfac10598b7812154a47eb4f0a352f15fce9892295f86030632e54` |
| T60 item | 836–841 | [19054, 19165) | `a8d9840637b98d0bd171f92174005bbfcfda3abd4a0b77b1d7309440c27f80d7` |
| T108 declaration | 1318–1319 | [29307, 29344) | `119b590fdce2efec14fb25f87727f1e561939ee70637ddb102e1b187c236e0b3` |
| T108 item | 1318–1323 | [29307, 29394) | `a7a87a15d01a8ff9980cff9a2f0d99c0ec1b1b57dfbb6c49cb305c286a08471e` |
| T115 cancellation | 1376 | [30527, 30533) | `c51eca3adab9a287a0f16bf94fc6af109587fefe2df59372b43932a4546b2d64` |
| T116 declaration | 1378–1379 | [30534, 30581) | `8971f00e82831724a2faaa3dcd915142f855fa3a47baea7c0e18feb20fc9b26d` |
| T116 item | 1378–1384 | [30534, 30711) | `8f2124a6a19cf80884a441b7058653e87e5c24f45daaf1b9f8b47d62b3a7abbf` |

## Earlier inclusion proofs

Only the source correspondence was rechecked for these two declarations.
The native forms rename X, Y to A, B and use the existing proper-subset predicate.

- **T57** matches the negated conjunction ¬(A ⊊ B ∧ B ⊊ A) in
  [NoMutualProperSubset](../mathematics/set_theory/inclusion/proper_exclusion.miz#L5-L7).
- **T60** matches the guarded universal A ⊆ B ⇒ ¬(B ⊊ A) in
  [SubsetExcludesReverseProper](../mathematics/set_theory/inclusion/proper.miz#L20-L22).

Both files match the [earlier inclusion work](inclusion.md#imported-inclusion-proofs--26-december-2026-jst)
at ancestor `ffe207a01cc7789875ed153ffc2ee2035ba5bcd7` and the verified
inputs of archived inclusion package 01 byte for byte. Its saved
`verify.json` has SHA-256
`f9656d6ccfefabe217016b09151cb9e5873ce381448e04ee785c083362187773`.
That run used Base `966bd357269e7e20ad62211fa444f634ef034749` and
returned success. Neither module was rerun or counted as new.
`ProperSubsetDef` uses forward inclusion and failure of reverse inclusion.
The equivalence with the XBOOLE_0 D8 inequality formulation remains
unverified by the native checker.

## Development comparison

MML parent `f0e940b9d4b82f44d2150223268cd3098a7fa552`, sibling
[Base foundation](https://github.com/aabaa/mizar-evo-base/tree/2bca74b41cd0e6f9017772feb1d6c5017af3c67e/foundation/src)
at `2bca74b41cd0e6f9017772feb1d6c5017af3c67e` and
[processor](https://github.com/aabaa/mizar-evo/commit/b909a5faba5cb31877c17e0d6f6359db3972eb55)
`b909a5faba5cb31877c17e0d6f6359db3972eb55`.

The isolated mml 0.1.0 package contained just the new consumer and
unchanged `subset_trans.miz` under `src/set_theory/inclusion`, plus an empty
Rust library stub. It used Rust edition 2024, Mizar edition 2026,
toolchain =0.1.0 and base =0.1.0 by path. The consumer imports Base
`subset`, `relations`, `intersection_bounds`, `membership_agreement` and
`extensionality`. Existing proofs loaded through this closure received
no standalone retest or additional credit.

Cargo 1.99.1 generated the two-package lock offline with exit 0.
The prebuilt CLI ran on CPU 8 with one job, a limit of 55 CPU seconds,
59 s timeout, 1 s kill grace, 2 GiB address space and a private target.
No build or fetch was performed.

```sh
cargo generate-lockfile --offline
cargo-mizar mizar verify --locked --offline --message-format json
```

Verification ran on 2026-12-26 from 04:26:49.114059 to 04:26:49.456247 UTC.
It exited 0 with one JSON success record and empty stderr. All input
hashes were unchanged. The local evidence packet retains the runner,
source enumeration, package, command arguments, limits, timestamps,
raw streams and before/after hashes.

| Input or record | SHA-256 |
| --- | --- |
| Prebuilt cargo-mizar | `d4f752059d3ae98b2dff32e336921e0898db7e2ed8a49cb0fcd8860c8b4df03d` |
| intersection_additional.miz | `13c4d6ab4b97a3a8fdc7114f01c3e6290dcf0943491285a9414a6b06a4011335` |
| subset_trans.miz | `85e755614211d4bf6a8fe1127171619fdbe85a9694fd80b7bfee1ccd877a9fee` |
| Cargo.toml | `76bde9395cf6382c926096f60e67dcfb98be5f2302eee4de175aab8fef737ddd` |
| Cargo.lock | `8c364e27a6850850d477ab4608f2898ef7c2cba9c4b2c0869457c91fddd401cb` |
| New verify.json | `13d851af9f9f5b52bce53b10160b24a6cf7b7a9b246ec6373089bf778eecd154` |

This is a package-level development result. Independent review is pending.
It supplies no individual Kernel certificates, official pin validation,
qualification change or article completion. All existing holds remain in place.
