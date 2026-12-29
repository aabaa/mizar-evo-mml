# SETFAM_1 T43–T44 · Intersection relative to a carrier

Both [proofs](../mathematics/set_theory/families/relative_intersection.miz)
passed together after one proof correction. Write Iₓ(R) for the original
`Intersect R` with carrier X. X and the families may be empty.

| Original | Hypotheses | Conclusion |
| --- | --- | --- |
| [T43](../doc/design/first100/items-01-25.tsv#L776) | X and x are sets, R is a family of subsets of X, x ∈ X | x ∈ Iₓ(R) iff x ∈ Y for every Y ∈ R |
| [T44](../doc/design/first100/items-01-25.tsv#L777) | H and J are families of subsets of X, H ⊆ J | Iₓ(J) ⊆ Iₓ(H) |

## Correspondence

[Subset-Family](../doc/design/first100/items-01-25.tsv#L743) means a
subset of the power set. Hence `family_on(R,X)` tests Y ⊆ X for each Y ∈ R
by [SUBSET_1 D1 and A62](../doc/design/first100/items-01-25.tsv#L600-L601)
and [ZFMISC_1 D1](../doc/design/first100/items-01-25.tsv#L412).
The power set always contains X. Every object is a set by
[TARSKI T1](../doc/design/first100/items-01-25.tsv#L4), so set variables
exhaust all members and all points of the [T44 inclusion](../doc/design/first100/items-01-25.tsv#L8).

[The private membership test](../mathematics/set_theory/families/relative_intersection.miz#L11-L28)
keeps the two branches of [D9](../doc/design/first100/items-01-25.tsv#L775).
A family with a member uses [D1](../doc/design/first100/items-01-25.tsv#L706)
and tests every member. The empty family returns X. Thus Iₓ({∅}) = ∅
even when Iₓ(∅) = X is nonempty.

[T43](../mathematics/set_theory/families/relative_intersection.miz#L31-L71)
uses any Y ∈ R as evidence of inhabitation. Conversely, a common point
in X passes either branch. Outside X the universal test alone would admit
every point for empty R.
[T44](../mathematics/set_theory/families/relative_intersection.miz#L74-L160)
first proves x ∈ X. In the inhabited case a member of J contains x and
lies inside X by Base `SubsetDef`. In the empty case D9 gives the bound
directly. T43 then converts membership for J into a universal test, which
restricts to H. A second application gives membership for H.

For X = {0}, H = ∅ and J = {{0}}, both relative intersections equal X.
Ordinary meet would give {0} ⊈ ∅. [T14](setfam_1_t13_t14.md) requires
an inhabited target and compares containment witnesses.
[T9/T11](setfam_1_t9_t11.md) and [T23/T28](setfam_1_t23_t28.md) combine
families or their members. The earlier Base preimage and closure laws
and the stopped lower-set construction use relative intersections inside
relation or order constructions. These proofs compare D9 with the
universal test and reverse inclusion for arbitrary nested families.
They require no relation, cover, partition, supplied output or construction.
All prior HOLD, STOP and NO-RETEST decisions stand.

## Source and comparison

[Locked MML 5.106.1517](../provenance/mml-source.lock.json),
[article 12](../doc/design/first100/articles.tsv#L13), *Families of Sets*
by Beata Padlewska, © Association of Mizar Users. Archive, inner archive,
article and abstract hashes matched. Each statement matched its numbered
abstract. Statement hashes include the theorem line and final LF.

| Original | Statement / item / abstract lines | Statement SHA-256 |
| --- | --- | --- |
| T43 (Th43) | 1302–1304 / 1302–1330 / 300–302 | `d65a2279fc6456d6e648f43e309ac44f69864a6884343115024f6af98816643c` |
| T44 | 1332–1334 / 1332–1344 / 304–306 | `06bfa3d2d7b6480e2ca6bf16b6e5c5559d694b4572077b03d37ce69a05e0ae5b` |

Across every carrier contained in a three-point set, 876 T43 instances
and 6,834 nested family pairs passed a finite check. Replacing D9 by
ordinary meet broke 12 and 55 cases respectively. Reversing the T44
conclusion broke 2,559 cases.

MML parent `042d41bd81e826bfafd211ae0c23d67b64db5052`. Prebuilt
`b909a5faba5cb31877c17e0d6f6359db3972eb55` and six Base files from
`0d82903a376c94240a7d4e94b98809c341434107` matched the
[fixed hashes](eqrel_1_t8_t30_t40.md#isolated-comparison-evidence).
Each invocation had a fresh package, home, Cargo home, target and temporary
directory on CPU 6 with one job, 55 CPU seconds, 59 wall seconds and
2 GiB address space. Locked offline Cargo metadata found only local MML
and Base. Both comparisons used
`cargo-mizar mizar verify --locked --offline --message-format json`.
All stderr streams were empty.

| Attempt | Exit / wall seconds | Native SHA-256 |
| --- | --- | --- |
| 01 | 1 / 0.16 | `3f5f5c056e62997aa96dfd2be19cbaeb51e46b1d6a26cba40ed943ed28c7db2e` |
| 02 | 0 / 0.18 | `0d47982f4289d39f2c30661a0accb602a13c3f6033fb07641d8df3a2e4462930` |

The first comparison returned `subset.source.unsupported_or_inconsistent`
without a step location. T44 lacked the [explicit witness required per
structured theorem](https://github.com/aabaa/mizar-evo/blob/b909a5faba5cb31877c17e0d6f6359db3972eb55/crates/mizar-checker/src/source_sequent.rs#L3996-L4006).
Only the carrier proof changed. It now exhibits Y ∈ J with x ∈ Y ⊆ X.
Both headers, all definitions and T43 stayed byte-identical. The second
comparison returned JSON success with null error. Both packages and raw
streams are preserved in `/tmp/setfam-distinct.fmKrZBOp/comparison.tar.gz`.
No build, solver, full suite, pin change, admission or coverage credit.
