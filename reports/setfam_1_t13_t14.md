# SETFAM_1 T13–T14 · Union and meet under family comparison

Both [native proofs](../mathematics/set_theory/families/family_bounds.miz)
passed together on the second isolated comparison. The families F and G
are arbitrary sets. The two hypotheses choose witnesses in opposite directions.

| Original | Hypothesis | Conclusion |
| --- | --- | --- |
| [T13](../doc/design/first100/items-01-25.tsv#L722) | For each X ∈ F there is Y ∈ G with X ⊆ Y | ⋃F ⊆ ⋃G |
| [T14](../doc/design/first100/items-01-25.tsv#L723) | G ≠ ∅ and for each Y ∈ G there is X ∈ F with X ⊆ Y | meet F ⊆ meet G |

For F = {{0}} and G = {{0,1},{1}}, every source has a superset,
yet 0 drops out of the meet. For F = {{0},{1}} and G = {{0}}, every
target contains a source, yet 1 drops out of the union. Even the correct
witness direction in T14 is insufficient when G = ∅. Take F = {{0}}.
The witness condition is vacuous and meet G = ∅.

## Correspondence

[SETFAM_1 D2 and D3](../doc/design/first100/items-01-25.tsv#L719-L720)
give the two quantifier orders. Source lines 30 and 218 bind the set
variables. The proofs expand inclusion at every object p, using only
`base.subset` and its `SubsetDef` for the inner inclusion.
[TARSKI D3–D4](../doc/design/first100/items-01-25.tsv#L8-L9) justify
the pointwise test and the union witness. [T13](../mathematics/set_theory/families/family_bounds.miz#L41-L85)
starts with a member X containing p and exhibits a possibly different
member Y containing p.

[SETFAM_1 D1](../doc/design/first100/items-01-25.tsv#L706) makes
membership in meet F equivalent to F ≠ ∅ and membership in every X ∈ F.
The F ≠ ∅ clause belongs to this membership test. The only family
nonemptiness premise in [T14](../mathematics/set_theory/families/family_bounds.miz#L88-L145)
is G ≠ ∅. For each Y ∈ G the proof exhibits one X ∈ F satisfying both
p ∈ X and X ⊆ Y. It follows that p belongs to every Y. The guard on G
then gives membership in its meet.

The screen covered 372 distinct prior headers and 300 records, including
local MML and Base refs and STOP records. [Earlier meet work](https://github.com/aabaa/mizar-evo-mml/blob/d6ab016ac38ce4899b14d9f200ad0407735247c9/reports/family_meet.md)
treats a single family and its bounds. [#61](funct_2_t102_t103.md)
keeps a map and an argument fixed across nested families. Here neither
family need include the other. There is no map, carrier, cover, partition
or selected subfamily. No prior comparison supplies a premise. General
union construction, SETFAM_1 T2, XFAMILY, #930 and all other HOLD, STOP
and NO-RETEST decisions remain closed.

## Source and evidence

[Locked MML 5.106.1517](../provenance/mml-source.lock.json),
[article 12](../doc/design/first100/articles.tsv#L13), *Families of Sets*,
Beata Padlewska, © Association of Mizar Users. [MML owns the family laws](../doc/design/first100/subjects.tsv#L13).
The archive, inner archive, articles and abstracts matched their recorded
digests. Both unlabelled source statements matched the numbered abstracts.
Statement hashes include the theorem line and final LF.

| Item | Statement / item / abstract lines | Statement SHA-256 |
| --- | --- | --- |
| T13 | 233–234 / 233–248 / 90–91 | `ff0a29e6c4224945ef69dc6ede6c99da9d2b9b7639025188997ae353c0c662cd` |
| T14 | 250–251 / 250–273 / 93–94 | `ccd09abcf1d3fb00f03083659c2b0979ab20ade2a2c9b99063b659ea17e47350` |

A finite cross-check compared membership tests with set operations on
all 65,536 ordered pairs of families over three points. All 39,147 T13
and 38,891 T14 instances satisfying the respective hypotheses passed.
Swapping the witness direction with G nonempty gave 5,527 failures for
each law. Dropping the T14 nonemptiness guard gave 37 failures.

Parent `29d43a1c721f35162c370c638e5614ff56a1cc12`, processor
`b909a5faba5cb31877c17e0d6f6359db3972eb55`, six Base files from
`0d82903a376c94240a7d4e94b98809c341434107`.
[Fixed hashes](eqrel_1_t8_t30_t40.md#isolated-comparison-evidence)
matched before and after each command. Each used a fresh package, home,
Cargo home, target and temporary directory on CPU 6, one job, 55 CPU
seconds, 59 wall seconds and 2 GiB address space.

`cargo metadata --locked --offline --format-version 1` found only local
MML and Base (exit 0, 0.03 s). The prebuilt processor ran
`cargo-mizar mizar verify --locked --offline --message-format json`.
All stderr streams were empty.

| Attempt | Exit / wall seconds | Entry SHA-256 |
| --- | --- | --- |
| 01 | 1 / 0.14 | `36c736a8a1d546004d93a4f1abbbf72a90871f2b412246208bd1f2b0e0b853a6` |
| 02 | 0 / 0.17 | `550349e02e48291e75c58aed73953bfe6402e484bca718a69a9aa596117bd5bb` |

The first result was `subset.source.unsupported_or_inconsistent` without
a step location. T14 lacked the explicit witness required by the
[structured proof check](https://github.com/aabaa/mizar-evo/blob/b909a5faba5cb31877c17e0d6f6359db3972eb55/crates/mizar-checker/src/source_sequent.rs#L3996-L4006).
The correction introduced the joint witness above. Both headers, their
definitions and the T13 proof stayed byte-identical. The second result
was JSON success with null error. Both packages and raw streams are in
`/tmp/mml-laws.8uyQ4mqD/comparison.tar.gz`. No build, solver, full suite,
formal admission, pin change or coverage credit.
