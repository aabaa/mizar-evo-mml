# SETFAM_1 T23 and T28 · Pairwise intersections of two families

For arbitrary families F and G let C = {X ∩ Y ∣ X ∈ F, Y ∈ G}.
Both [native proofs](../mathematics/set_theory/families/family_intersections.miz)
passed together on the second isolated comparison.

| Original | Hypothesis | Equality |
| --- | --- | --- |
| [T23](../doc/design/first100/items-01-25.tsv#L735) | F and G share a member | (meet F) ∩ (meet G) = meet C |
| [T28](../doc/design/first100/items-01-25.tsv#L740) | None | ⋃C = (⋃F) ∩ (⋃G) |

## Correspondence

[SETFAM_1 D5](../doc/design/first100/items-01-25.tsv#L730) identifies
every member of C with an intersection from a pair and includes every
such intersection. Quantifying over the pairs therefore gives the same
universal and existential tests as quantifying over C, even with repeated
outputs. C is inhabited exactly when both families are inhabited. An
empty intersection still counts as a member. The proofs compare membership
at every object by [TARSKI T1–T2](../doc/design/first100/items-01-25.tsv#L4-L5)
and use only Base `SetIntersectionDef`. They do not construct C or a
general union. D5 existence via XFAMILY stays outside the comparison.

[T23](../mathematics/set_theory/families/family_intersections.miz#L29-L117)
keeps the shared set Z required by XBOOLE_0 T3, even when Z = ∅.
[Meet membership](../doc/design/first100/items-01-25.tsv#L706) requires
an inhabited family and a point common to all its members. A point common
to both families lies in every X ∩ Y. Conversely, testing X ∩ Z and
Z ∩ Y recovers membership in each X and each Y.

[T28](../mathematics/set_theory/families/family_intersections.miz#L142-L229)
uses [TARSKI D4](../doc/design/first100/items-01-25.tsv#L9) twice.
A witness pair splits into two union witnesses. Conversely, independently
chosen witnesses X and Y give a pair containing the point in its
intersection. If either family is empty, both sides are empty.

For F = {{0,1}} and G = {{1,2}}, C = {{1}} while F ∩ G = ∅.
[EQREL_1 T62](eqrel_1_t62.md) uses F ∩ G inside a partition.
T55, T61 and T63 concern subfamily bounds and complements.
[#61](funct_2_t102_t103.md) and [#62](setfam_1_t13_t14.md) compare
families by inclusion or containment witnesses. Neither law here assumes
such a comparison. The screen covered 375 distinct headers and 301 records
including local MML and Base refs. SETFAM_1 T2 and all prior HOLD, STOP
and NO-RETEST decisions stand.

## Source and evidence

[Locked MML 5.106.1517](../provenance/mml-source.lock.json),
[article 12](../doc/design/first100/articles.tsv#L13), *Families of Sets*,
Beata Padlewska, © Association of Mizar Users. [MML owns the family laws](../doc/design/first100/subjects.tsv#L13).
Source line 218 reserves the family variables as sets. Archive, inner
archive, article and abstract digests matched. Both unlabelled statements
matched the numbered abstracts. Statement hashes include the theorem
line and final LF.

| Item | Statement / item / abstract lines | Statement SHA-256 |
| --- | --- | --- |
| T23 | 536–537 / 536–592 / 138–139 | `6d5f201a953768bcc202c271a05c59ee60a83c9758224fa0d732d770da4023a6` |
| T28 | 769–770 / 769–802 / 153–154 | `4e2514413edccdb58ea0742c1b7d1d7874bde1e6bf73933ea13fc22272297087` |

An exhaustive check over three points materialized C and compared the
membership tests with its meet and union. All 58,975 eligible T23 cases
and all 65,536 T28 cases passed. Substituting F ∩ G for C broke 29,162
and 25,992 cases respectively.

Parent `7a6793179a3a0e3c8c5873e3a1b40818b0a9c8ae`, prebuilt processor
`b909a5faba5cb31877c17e0d6f6359db3972eb55`, six Base files from
`0d82903a376c94240a7d4e94b98809c341434107`.
[Fixed hashes](eqrel_1_t8_t30_t40.md#isolated-comparison-evidence)
matched before and after each command. Fresh package, home, Cargo home,
target and temporary directory per invocation on CPU 6 with one job,
55 CPU seconds, 59 wall seconds and 2 GiB address space.

`cargo metadata --locked --offline --format-version 1` found only local
MML and Base (exit 0, 0.03 s). Both group comparisons used
`cargo-mizar mizar verify --locked --offline --message-format json`.
All stderr streams were empty.

| Attempt | Exit / wall seconds | Entry SHA-256 |
| --- | --- | --- |
| 01 | 1 / 0.23 | `6eeb1cd42eab7f102156ac17c011e3510e4b5c6d2105939db1d4f2bbb9297df7` |
| 02 | 0 / 0.26 | `30cab0f53a1bc5e7785105821149a726ad4f853b30ded9c37a7ecc6dd1fa21f9` |

The first result was `subset.source.unsupported_or_inconsistent` without
a step location. T23 repeated the existential binder in an assumption.
The checker assigns [distinct slots](https://github.com/aabaa/mizar-evo/blob/b909a5faba5cb31877c17e0d6f6359db3972eb55/crates/mizar-checker/src/source_sequent.rs#L3198-L3207)
and requires [structural identity](https://github.com/aabaa/mizar-evo/blob/b909a5faba5cb31877c17e0d6f6359db3972eb55/crates/mizar-checker/src/source_sequent.rs#L3607-L3621).
The correction used a private overlap predicate inside the proof and
unfolded it to recover the witness. Both headers and T28 stayed
byte-identical. The second result was JSON success with null error.
Local evidence including both packages and streams is in
`/tmp/mml-struct.diktIWuf/comparison.tar.gz`. No build, solver, full
suite, pin change, formal admission or coverage credit.
