# Draft · Testing subsets on their carrier

Three SUBSET_1 originals passed separate first comparisons on 1 January
2027 JST. Only these native files enter the library. Independent review
is pending. No formal admission, item credit or article credit follows.

| Index row | Source / abstract lines | Native proof | Exit | Wall time |
| --- | --- | --- | ---: | ---: |
| [T2](../doc/design/first100/items-01-25.tsv#L614) | 211–223 / 115–116 | [Inclusion](../mathematics/set_theory/inclusion/carrier_inclusion.miz) | 0 | 0.10 s |
| [T3](../doc/design/first100/items-01-25.tsv#L615) | 225–226 / 118–119 | [Equality](../mathematics/set_theory/inclusion/carrier_equality.miz) | 0 | 0.10 s |
| [T6](../doc/design/first100/items-01-25.tsv#L625) | 360–380 / 159–161 | [Intersection](../mathematics/set_theory/inclusion/carrier_intersection.miz) | 0 | 0.16 s |

## Why testing on E suffices

[A26](../doc/design/first100/items-01-25.tsv#L590) leaves E arbitrary.
[A113](../doc/design/first100/items-01-25.tsv#L613) ranges A, B and C
over subsets of E. By [A62 and D1](../doc/design/first100/items-01-25.tsv#L600)
and [the power set definition](../doc/design/first100/items-01-25.tsv#L412),
these are precisely inclusion guards. Even the power set of the empty
set contains the empty subset.

For inhabited E, the original element test ranges over exactly its members.
[TARSKI T1](../doc/design/first100/items-01-25.tsv#L4) allows object
quantification. For empty E, D1 instead selects the empty set as test
object. Every subset is then empty. At that object T2 tests false implying
false, T3 tests agreement of two false values, and T6 compares false with
the conjunction of two false values. Each test is true, just as under
vacuous quantification over E. All three conclusions still apply.

- **T2.** Assume membership in A implies membership in B at each point
  of E. Any member of A is in E, so the implication proves A ⊆ B.
  This uses the reasoning of [L154](../doc/design/first100/items-01-25.tsv#L607)
  directly through the subset definition.
- **T3.** Assume A and B agree inside E. Each direction starts with a
  member of one subset, so each can use the corresponding carrier bound.
  The conclusion is agreement at every object, equivalent to A = B by
  [extensionality](../doc/design/first100/items-01-25.tsv#L5).
- **T6.** Assume that inside E, membership in A agrees with simultaneous
  membership in B and C. The proof represents any member of A by itself
  in E. Conversely a member of [the intersection](../doc/design/first100/items-01-25.tsv#L21)
  is already in E through B. Thus A = B ∩ C. The original C ⊆ E guard
  remains even though the reverse direction needs only B ⊆ E.

The index cites T2 in both T3 and T6. Each proof independently derives
its transfers. No file imports another comparison. Older extensionality
and intersection uniqueness results start from global membership laws.
Subset transitivity takes two inclusions. Here the premise about membership
transfer or agreement is local to E. T6 also relates to T3 by taking the
second subset to be an intersection.

## Prior results and separate stop

The local screen covered 561 distinct headers and 707 other records,
including the preceding saved screen. All earlier exclusions stand,
including the XBOOLE_1, ZFMISC_1, XTUPLE_0 and RELAT_1 saves, XBOOLE_1
T67/T68, MCART_1 T34/T54, RELAT_1 T29/T34, D12, T84–T90, A124, FUNCT_1
T110, BINOP_1 T19 and the family, union, difference and inverse branches.
SUBSET_1 T15 and the earlier T23/T26 comparison were excluded.

In a separate group, [RELSET_1 T18](../doc/design/first100/items-01-25.tsv#L1564)
tested whether restricting a relation in X × Y to sources in U places
it in U × Y, for arbitrary U. Its only comparison exited 1 in 0.15 s
with `subset.source.unsupported_or_inconsistent`. **STOP, no retry.**
The diagnostic gives no location. Static inspection found that the
[fixed source checker](https://github.com/aabaa/mizar-evo/blob/b909a5faba5cb31877c17e0d6f6359db3972eb55/crates/mizar-checker/src/source_sequent.rs#L3996-L4008)
requires a `take` step in explicit theorem blocks. T18 and
[T19](../doc/design/first100/items-01-25.tsv#L1565) lack one.
The frozen schedule stopped there. T19 and [T5/T6](../doc/design/first100/items-01-25.tsv#L1537-L1538)
remain **HOLD**, metadata only. The latter two use direct justifications.
No verifier result is inferred for any held file.

## Comparison record

[MML #3](https://github.com/aabaa/mizar-evo-mml/issues/3#issuecomment-8269080920)
and [processor #30](https://github.com/aabaa/mizar-evo/issues/30#issuecomment-8269103864).
Parent `6d00c7bc19892fb449888031d4f12c8abbd1de57`.
Checked the [release lock](../provenance/mml-source.lock.json), first 100
names, index rows, full clauses, reserves and definitions against actual
Mizar 8.1.15 / MML 5.106.1517 members. See [SUBSET_1 by Zinaida Trybulec](../doc/design/first100/articles.tsv#L11)
and [RELSET_1 by Edmund Woronowicz](../doc/design/first100/articles.tsv#L20).

| Input | SHA-256 |
| --- | --- |
| archive.tar | `2ca6aa03a8a19aa1d96e4d80c15e32b59bd789c9aff7b0ca9168834c468e8637` |
| mizshare.tar.gz | `53873cb4336200642f1927f8c2bb4a5307ad015ea95e1940f89af639ef272622` |
| ./mml/subset_1.miz | `5520e80f001ae28687d7b9e1ab46d903469474dd1eaa601101ac60eea4d239b5` |
| ./abstr/subset_1.abs | `7f309c4c11b8840420f7fd026f56846c4489bc87f1d17b013e0a989018df7458` |
| ./mml/relset_1.miz | `b6529a2cffeed585b3304e92b18d5dd5f310743a50043503e8a1a32afc6f7ce0` |
| ./abstr/relset_1.abs | `210cd39836141a24321e19a8832bb64885f3816cc7353a4193e65633be42bd30` |
| Prebuilt dev1 cargo-mizar | `d4f752059d3ae98b2dff32e336921e0898db7e2ed8a49cb0fcd8860c8b4df03d` |

Base `26a2ba810460922ecd94ccf0ed925c7df26ff093` supplied `base.subset`
and, for T6, the intersection in `base.relations`. Under the
[six-atom limit](https://github.com/aabaa/mizar-evo/blob/b909a5faba5cb31877c17e0d6f6359db3972eb55/crates/mizar-kernel/src/checker.rs#L5458-L5501),
T2 and T3 start with three quantified premises and at most two membership
atoms. T6 introduces the representative using three bounds and two
memberships. Its final transfer uses three quantified facts and at most
three memberships. Instantiating a bound replaces it with the carrier
membership, and the local test specializes to the same point.

Processor `b909a5faba5cb31877c17e0d6f6359db3972eb55` ran
`cargo-mizar mizar verify --locked --offline --message-format json`.
Each isolated package contained one theorem and an empty Rust library.
Metadata and comparison used fresh homes, targets and temporary directories,
CPU 4, one job, 55 CPU seconds, 59 wall seconds and 2 GiB address space.
No build, solver, network, old proof replay, pin or checker change.

The local archive `../carrier-evidence.tar.gz` has SHA-256
`9ded387067ffb1c5d81d18c225f3b638319e763fedeff1ae78be88169419d245`.
It preserves source checks, frozen inputs, commands, output, errors,
timings and statuses. Read-only checks matched the delivered proofs to
their runs. Each PASS has one success record and empty stderr.
A supplementary four-point check agreed on 625, 625 and 6,561 admissible
tuples respectively. The finite check supplies no proof credit.
