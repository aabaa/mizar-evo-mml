# Singleton intersections and the first endpoint of a pair

Three original native proofs for [ZFMISC_1](../doc/design/first100/items-01-25.tsv).
The reserve at 30–31 makes all endpoints objects. Repeated endpoints are
allowed, including in both pairs of T22.

| Item and lines | Native theorem | Statement | Direct Base imports |
| --- | --- | --- | --- |
| T12 · 292–298 | [SingletonIntersectionEquality](../mathematics/set_theory/pairs/singleton_intersection.miz) | {a} ∩ {b} = {a} → a = b | relations |
| T13 · 302–307 | [SingletonPairIntersection](../mathematics/set_theory/pairs/singleton_pair_intersection.miz) | {a} ∩ {a,b} = {a} | relations, membership_agreement, extensionality |
| T22 · 458–464 | [PairSubsetFirst](../mathematics/set_theory/pairs/pair_subset_first.miz) | {a,b} ⊆ {c,d} → (a = c ∨ a = d) | relations, subset |

## Membership arguments

By `UnorderedPairDef` (TARSKI D2, 52–53), membership of t in
`unordered_pair(a,a)` means t = a ∨ t = a. This is precisely the singleton
test in TARSKI D1 (33–34). The two intersection proofs use
`SetIntersectionDef` (XBOOLE_0 D4, 102–104) with the factors in source order.

- **T12** transports a across the assumed equality into the intersection.
  Membership in the second factor forces a = b.
- **T13** compares membership of any object t. The intersection requires
  t = a and (t = a or t = b), equivalent to t = a. `MemberAgreementDef`
  packages this equivalence for `SetExtensionality` (TARSKI T2, 29–30).
- **T22** applies `SubsetDef` (TARSKI D3, 71–72) to the member a alone.
  The target membership test gives exactly the two alternatives.

## Source dependencies and earlier work

The inventory records the following citations in the reference proofs.
Only the Base modules in the table enter the new packages.

| Item | Reference dependencies |
| --- | --- |
| T12 | TARSKI D1 and L285 (Lm7, 285–290), which cites TARSKI D1 and XBOOLE_0 D4 |
| T13 | TARSKI D2, L33 (Lm1, 33–41, citing TARSKI D1) and XBOOLE_1 T28 (353–364) |
| T22 | L420 (Lm13, 420–456), T4 (195–201) and T6 (212–217) |

The earlier pair-inclusion comparison establishes T3 and T7 with subset
statements. Together with [SubsetIffIntersection](../mathematics/set_theory/inclusion/intersection_order.miz)
they imply T12 and T13 respectively. The new entries prove the intersection
formulas directly. Base singleton existence and uniqueness concern the
membership law itself.

T32 (`PairSubsetIff`, 641–651, locally Th31) tests **both** endpoints
against an arbitrary set. T22 follows by specializing that set to {c,d},
projecting the first membership and unfolding the pair law. T19 has a
singleton source and T20 a singleton target. T6 assumes equality of pairs.
None of these earlier statements was resubmitted.

## Provenance and comparison

Mizar 8.1.15 / MML 5.106.1517, [release lock](../provenance/mml-source.lock.json).
The [rank 9 inventory](../doc/design/first100/articles.tsv) identifies
`mizshare.tar.gz:./mml/zfmisc_1.miz`, 57,358 bytes, SHA-256
`e43fd7c6d607240fd9abd952e2c64b9fec268c8fe7d3bcff7618e4ae7e1009c9`.
“Some Basic Properties of Sets” by Czesław Byliński, © 1990–2026
Association of Mizar Users. See [NOTICE](../NOTICE). The [MIT](../LICENSE)
modules contain no upstream proof text.

MML parent `b5d04761f9ecd239029e08e55c246af4cfeec00a`,
Base #13 `b93c07f291887f36275fe358363e2cce7402b545`
(tree `9f5a178bec1028e1ecb88050a3f5b47ba760d5b1`),
processor `b909a5faba5cb31877c17e0d6f6359db3972eb55`.
The fixed prebuilt `cargo-mizar` (SHA-256
`d4f752059d3ae98b2dff32e336921e0898db7e2ed8a49cb0fcd8860c8b4df03d`)
ran `mizar verify --locked --offline --message-format json` separately
on each top-level entry with the unchanged template and Base path.

T12 first exited 1 with `subset.source.unsupported_or_inconsistent`.
The pinned checker requires an explicit witness in this proof form
(`crates/mizar-checker/src/source_sequent.rs`, 3996–4006). The sole
repair supplied a as the common member without changing the statement.
T12 then passed. T13 and T22 passed on the first attempt.

All three final packages returned exit 0, JSON success and empty stderr.
These are aggregate development comparisons on isolated entries.
Independent review, official pins, declaration admission and individual
Kernel certificates remain open. No item credit or article completion
is claimed.
