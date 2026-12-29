# SETFAM_1 T9 and T11 · Decomposing family meets

Both [native proofs](../mathematics/set_theory/families/meet_decomposition.miz)
passed together on the second isolated comparison.

| Original | Guard | Equality |
| --- | --- | --- |
| [T9](../doc/design/first100/items-01-25.tsv#L715) | F ≠ ∅ and G ≠ ∅ | meet (F ∪ G) = (meet F) ∩ (meet G) |
| [T11](../doc/design/first100/items-01-25.tsv#L717) | None | meet {X,Y} = X ∩ Y |

## Correspondence

The proofs compare membership at every object by [TARSKI T1–T2](../doc/design/first100/items-01-25.tsv#L4-L5).
[SETFAM_1 D1](../doc/design/first100/items-01-25.tsv#L706) requires both
an inhabited family and membership in every member. Thus meet ∅ = ∅.
Only `base.relations` is imported.

[T9](../mathematics/set_theory/families/meet_decomposition.miz#L22-L118)
uses [ordinary binary union and intersection](../doc/design/first100/items-01-25.tsv#L20-L21).
F ∪ G is inhabited if either family is inhabited. A common point of
F ∪ G passes the test for every member of F and every member of G.
Both original guards are needed to turn those tests into meet membership.
Conversely, for X ∈ F ∪ G choose H from {F,G} containing X. The point
belongs to meet H, hence to X. EQREL_1 line 1710 uses T9 to combine two
families of equivalence classes.

[T11](../mathematics/set_theory/families/meet_decomposition.miz#L121-L193)
uses [TARSKI D2](../doc/design/first100/items-01-25.tsv#L7).
`UnorderedPairDef` puts X and Y in the pair and exhausts its members.
X witnesses nonemptiness even if X = Y = ∅. The two point tests give
binary intersection membership by `SetIntersectionDef`.

## Distinctness and guard checks

For F = {{0,1}} and G = {{1,2}}, T9 applies although F and G have
no shared member. Their union has meet {1}. [#63 T23 and T28](setfam_1_t23_t28.md)
use the family of pairwise intersections, here {{1}}, and T23 requires
a shared member. [#62 T13 and T14](setfam_1_t13_t14.md) use containment
witnesses. [Earlier meet proofs](https://github.com/aabaa/mizar-evo-mml/blob/d6ab016ac38ce4899b14d9f200ad0407735247c9/reports/family_meet.md)
establish existence, uniqueness and bounds. [EQREL_1 T62](eqrel_1_t62.md)
and stopped #930 T55/T61/T63 concern subfamily unions, bounds and complements.
The screen covered 382 distinct native headers and 362 records including
local MML and Base history and stops. All HOLD, STOP and NO-RETEST decisions
stand, including general union, T2 and XFAMILY.

Over three points, all 65,025 eligible ordered family pairs passed T9,
including 6,050 disjoint pairs. Removing either guard separately gave
37 failures each. Take F = ∅ and G = {{0}} or interchange them.
All 64 ordered pairs of subsets passed T11, including eight equal pairs.

## Source and comparison evidence

[MML 5.106.1517](../provenance/mml-source.lock.json), [article 12](../doc/design/first100/articles.tsv#L13),
*Families of Sets*, Beata Padlewska, © Association of Mizar Users.
[Sets / families](../doc/design/first100/subjects.tsv#L13) owns both laws.
Line 30 reserves the variables as sets. The archive, inner archive, article
and abstract hashes matched. The unlabelled statements matched the numbered
abstracts. Statement hashes include the theorem line and final LF.

| Item | Statement / item / abstract lines | Statement SHA-256 |
| --- | --- | --- |
| T9 | 164–165 / 164–187 / 64–65 | `62dd15db82ec32e5f05cca8476f7c55fc0a221c68b323a87f0eededa86cb02a1` |
| T11 | 204–205 / 204–216 / 70–71 | `fa4d80757b266623c008992d56e1e539a5f8321b8c7c25025c383b5278a3cdb4` |

Parent `98485870200c68b492f3d83b56cbef98ce5a90f3`, prebuilt processor
`b909a5faba5cb31877c17e0d6f6359db3972eb55`, six files from Base
`0d82903a376c94240a7d4e94b98809c341434107`.
[Fixed hashes](eqrel_1_t8_t30_t40.md#isolated-comparison-evidence)
matched before and after each command. Fresh packages, homes, Cargo homes,
targets and temporary directories on CPU 6, one job, 55 CPU seconds,
59 wall seconds and 2 GiB address space.

`cargo metadata --locked --offline --format-version 1` found only local
MML and Base (exit 0, 0.03 s). Both runs used
`cargo-mizar mizar verify --locked --offline --message-format json`.
All stderr streams were empty.

| Attempt | Exit / wall seconds | Entry SHA-256 |
| --- | --- | --- |
| 01 | 1 / 0.21 | `fea2734cd40b51e511439d69a4cc98f93b29fadf9dd070d20c81e18d8455aed4` |
| 02 | 0 / 0.23 | `cff2c087d9fe406d015e1bd537b248e3e71a847f55dfd87989729bce26180ef5` |

The first result was `kernel.theorem.unproved` without a step location.
T9 now eliminates each witness within its branch and uses a
[guard on H](https://github.com/aabaa/mizar-evo/blob/b909a5faba5cb31877c17e0d6f6359db3972eb55/crates/mizar-kernel/src/checker.rs#L7114-L7145).
T11 specializes the empty-set implication after
[variable substitution](https://github.com/aabaa/mizar-evo/blob/b909a5faba5cb31877c17e0d6f6359db3972eb55/crates/mizar-kernel/src/checker.rs#L6901-L6919).
The headers and definitions stayed byte-identical. The second result was
JSON success with null error. Both packages and streams are preserved in
`/tmp/mml-bounded.8jttyNa3/comparison.tar.gz`. No build, solver, full suite,
formal admission, pin change or coverage credit.
