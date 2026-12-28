# Counting three votes with set membership

29 December 2026 JST · MML parent `b06d4ad77b68b3bab8554f9d9fe2396d2a402139` · **Comparison only**. Three isolated passes. Formal verification remains open. No certificate, acceptance, pin change or item or article credit.

## Alpha demo

Let X, Y and Z contain the proposals each voter approved. For one proposal, write 1 for membership and 0 for absence.

| Votes, up to order | Majority | Odd parity | Approval count |
| --- | --- | --- | --- |
| 000 | 0 | 0 | 0 |
| 001 | 0 | 1 | 1 |
| 011 | 1 | 0 | 2 |
| 111 | 1 | 1 | 3 |

[**T25**](../mathematics/set_theory/boolean_sets/majority.miz) gives two ways to detect a majority. Some pair both approve exactly when every pair includes an approval. [**T91**](../mathematics/set_theory/boolean_sets/parity.miz) lets either adjacent pair vote first under symmetric difference. Twice the majority bit plus the parity bit counts approvals.

[**T107**](../mathematics/set_theory/boolean_sets/exclusive_cover.miz) identifies any region where the third vote decides the majority. The first two voters must cover the region and never both approve a proposal in it. For proposals a through h in binary order 000 through 111, c through f satisfy both checks. Adding a breaks coverage. Adding h instead breaks exclusion. The first two voters may both approve h outside the region. The count and deciding-vote examples are consequences checked in the demo.

## Translation and selection

All three headers quantify over arbitrary sets. Membership tests range over every object. Equality of set expressions becomes agreement at every object by extensionality, and inclusion becomes the member implication. [XBOOLE_0 D3–D7](../doc/design/first100/items-01-25.tsv#L20-L24) give disjunction for union, disagreement for symmetric difference and absence of a common point for disjointness. The only constructor used is Base `set_intersection` from `base.relations`. T25 names the three overlaps, T91 uses the two inner overlaps, and T107 splits its pointwise test into two universal clauses. No constructor existence, set witness or nonemptiness premise was added to a header. These comparisons leave the [construction and universe obligations](../mathematics/set_theory/boolean_sets/README.md#open-obligations) open.

Before invocation the screen covered 248 distinct local headers and 80 reports, extending the 235-header inventory through [#627](function_family_union.md), including failed inputs. It compared formulas without theorem names and checked argument swaps and singleton probes. All prior holds, stops and no-retest decisions stand. No relation comparison ran.

* T25 can select a point when any one voter is absent. Meet-only regrouping and T116 cannot. The pilot T23 contract distributes a fixed factor over a union.
* T91 changes the parity bit on every single vote flip. Agreement of two deletions on a fixed carrier and the two-class membership quotient do not regroup three inputs. T112 was omitted because the earlier RelationDifference restriction clause handles each directed difference.
* T107 allows independent inputs, gaps and overlap outside the region. Neither the global disjointness witness nor a partition of a carrier by one predicate tests these conditions. A singleton probe tests binary disagreement, while T91 compares two nestings and T25 detects a majority.

## Evidence

[Locked MML 5.106.1517](../provenance/mml-source.lock.json), Library Committee, © Association of Mizar Users. Rank 4, `xboole_1.miz` SHA-256 `6561c5eb6f3b401ff4520cb68d934981d1cc53ff97fb17930c56d2be08378fc6`. Line spans are inclusive. Hashes cover the original statement with line endings and the passing native file respectively.

| Item | Statement / item / abstract | SHA-256 |
| --- | --- | --- |
| [T25](../doc/design/first100/items-01-25.tsv#L83) | 305–306 / 305–319 / 102–103 | `240725fdaa6ee7275e4e7742325115a2b66e8f4656937b9b469b613f9cf09c9b`<br>`c92a2238cf8d1747caea33f3ae061bda9fcd091e6627c176bf384a1d262512e6` |
| [T91](../doc/design/first100/items-01-25.tsv#L152) | 1174–1175 / 1174–1194 / 304–305 | `6de2528bcfdfe18618231fca2e626168e610494b246bfef93fb2a3216c658bbb`<br>`c692502e4393b80a8ce91f55fe738c3ce53ef76d543400ee7f5bdea5ff4c41a0` |
| [T107](../doc/design/first100/items-01-25.tsv#L170) | 1311–1312 / 1311–1316 / 354–355 | `916d273e8f1fda3439428e37b94d788bba89e27f457a15ec4eb939bfecb9f1e3`<br>`5db2a71a661c118c78fea5dd7d0d962fdf65692952a7d85af254be3be45fce3b` |

[Same binary and Base inputs](function_agreement.md#locked-sources-and-outcomes), comparator `b909a5faba5cb31877c17e0d6f6359db3972eb55`, Base `5686bd5733c05520f8a81a61c43126ba437923dc`. Sequential `cargo-mizar mizar verify --locked --offline --message-format json`, CPU 6, 55 CPU seconds, 59 wall seconds, 2 GiB address space, one job, debug and incremental off, fresh targets.

Each exit went from 1 to 0 with a byte-identical header. T25 and T107 first returned `subset.source.unsupported_or_inconsistent`. T91 returned `unsupported theorem dependencies`. Structured proofs in this profile require an explicit witness. Each correction supplied the relevant intersections, with T91 also importing Base. Wall times in seconds were 0.12 → 0.14, 0.06 → 0.15 and 0.15 → 0.15 respectively.

Separate scripts audited 20 source spans, the abstracts, six Base blobs, commands, limits, streams and library copies. A parser compared both sides of each native header to set operations on four points in 36,864 cases. This was a bounded translation check with no comparator replay or separate human review. Local evidence `/tmp/el-sets.pl1Ce1OM/raw.tar.gz` SHA-256 `cbfecc06aedc37c565aff5ecc99dc19fe188b7655bfc63d2b0cbc9828ed7f309` includes the screen, all packages, audit, demo and separate GPL excerpts.
