# RELAT_1 T44 and T179 · Disjoint projections

Both [native proofs](../mathematics/set_theory/relations/disjoint_projections.miz)
passed together on the first isolated comparison. The two hypotheses
exclude different kinds of overlap.

| Original | Disjoint sets | Consequence | Later use |
| --- | --- | --- | --- |
| [T44](../doc/design/first100/items-01-25.tsv#L864) | rng R and dom P | Following R by P gives the empty relation. | [FUNCT_4 T103](../doc/design/first100/items-26-53.tsv#L419) |
| [T179](../doc/design/first100/items-01-25.tsv#L1039) | dom R and dom S | R and S have no common member. | [RELAT_1 T187](../doc/design/first100/items-01-25.tsv#L1051), [FUNCT_4 T119–120](../doc/design/first100/items-26-53.tsv#L448-L449) |

Take R = {(0,1)}. With P = R the composite is empty despite the
shared edge. With S = {(1,2)} the sources are disjoint but the path
0 → 1 → 2 exists. Even disjoint graphs can have a common source, as
R and {(0,2)} do.

## Statement fidelity

Both results quantify over arbitrary [relations](../doc/design/first100/items-01-25.tsv#L798-L800),
including empty and multivalued ones. The [projection tests](../doc/design/first100/items-01-25.tsv#L332-L333)
use object witnesses. [Disjointness](../doc/design/first100/items-01-25.tsv#L24)
means no object belongs to both sets. Only `base.relations` is imported.
No comparison theorem is assumed.

* [DisjointMiddle](../mathematics/set_theory/relations/disjoint_projections.miz#L30-L77)
  expands [composition](../doc/design/first100/items-01-25.tsv#L835-L836)
  at every triple. A composite member must be a pair, and its middle
  witness y would have both an incoming R edge and an outgoing P edge.
  Excluding every such triple is exactly emptiness.
* [DisjointSources](../mathematics/set_theory/relations/disjoint_projections.miz#L86-L159)
  takes any member p of R. Its coordinates a,b give a row at a in R.
  If p also belonged to S, b would witness a row there too. The tests
  a ∈ {a} and b ∈ {a,b} hold for every choice of coordinates.
  Without pair shape a shared nonpair could escape the domain test.

## Independence and checks

The screen included 365 live theorem statements in the five requested
articles, prior MML and Base headers, reports and retained attempts.
The earlier composition bounds require coverage. The stopped RELAT_1
T34 compares paths after subtraction. T44 uses neither subtraction nor
coverage. The withheld FUNCT_1 T112 goes from disjoint subgraphs of
one function to disjoint domains. T179 goes in the other direction
without a common function. Neither result concerns product maps.
All HOLD, STOP and NO-RETEST decisions stand.

A separate finite check compared the expanded tests with materialized
paths and intersections on all 262,144 ordered pairs of three-point
relations. Each premise held in 3,375 cases. Swapping the premises
gave 1,890 counterexamples for T44 and 1,248 for T179.

## Source and comparison

[Locked MML 5.106.1517](../provenance/mml-source.lock.json),
[article 13](../doc/design/first100/articles.tsv#L14), *Relations and
Their Basic Properties*, Edmund Woronowicz, © Association of Mizar Users.
Archive, inner archive, article and abstract hashes matched.
Lines 30 and 48 reserve objects and relations. T179 has local label
Th169. Statement hashes include the theorem line and final LF.

| Item | Statement / item / abstract lines | Statement SHA-256 |
| --- | --- | --- |
| T44 | 828–829 / 828–840 / 290–291 | `93615e2e2a03721d5d63d1e1f34747d9268d5a5376523bad31dd75225edb60fb` |
| T179 | 2966–2967 / 2966–2979 / 968–969 | `75b9ae1c6b9ae11e134ec16f62aceb519c0f61bd3a89acc1409d7af7b51ee370` |

MML parent `653e3e2d58d44a2bfd9c7bc5d6e909612c8e0f4c`, prebuilt
processor `b909a5faba5cb31877c17e0d6f6359db3972eb55`, six Base files
from `0d82903a376c94240a7d4e94b98809c341434107`.
[Fixed input hashes](eqrel_1_t8_t30_t40.md#isolated-comparison-evidence)
matched before and after each command. Each had a fresh package, home,
Cargo home, target and temporary directory, CPU 6, one job, 55 CPU
seconds, 59 wall seconds and 2 GiB address space.

* `cargo metadata --locked --offline --format-version 1` found only
  local MML and Base in 0.03 s.
* `cargo-mizar mizar verify --locked --offline --message-format json`
  returned success with null error in 0.22 s. Both commands exited 0
  with empty stderr. Native SHA-256
  `e1bcdbf18b27a2a4ab68a310d5f05cae68132af1360cbace5633344e61dea742`.

Local evidence is in `/tmp/mml-relation-group.hMVf7wSB/first.tar.gz`.
No build, solver, full suite, pin change, admission or coverage credit.
