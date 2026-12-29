# FUNCT_3 T72 and T73 · Images of rectangles under product maps

Both [native proofs](../mathematics/set_theory/functions/product_rectangles.miz)
passed together on the first isolated comparison. Let H = F × G for
arbitrary functions F and G. Let B and A be arbitrary sets, in that order.

| Original | Equality | Use with G = id Z |
| --- | --- | --- |
| [T72](../doc/design/first100/items-26-53.tsv#L96) | H[B × A] = F[B] × G[A] | [EQREL_1 T59](../doc/design/first100/items-78-100.tsv#L3796) carries the second subset through unchanged. |
| [T73](../doc/design/first100/items-26-53.tsv#L97) | H⁻¹[B × A] = F⁻¹[B] × G⁻¹[A] | [EQREL_1 T60](../doc/design/first100/items-78-100.tsv#L3797) computes the fiber at (y,z) as F⁻¹[{y}] × {z}. |

EQREL_1 lines 2231 and 2241 cite these laws directly. Inverse images
require no injectivity.

## Exact membership tests

Both headers retain the [pair shape](../doc/design/first100/items-01-25.tsv#L798)
and [right uniqueness](../doc/design/first100/items-01-25.tsv#L1057-L1060)
of each function. By [D8](../doc/design/first100/items-26-53.tsv#L88),
H has domain dom F × dom G. It sends (x,y) to (u,v) exactly when
(x,u) ∈ F and (y,v) ∈ G. These two edges put the inputs in the required
domains and identify their [values](../doc/design/first100/items-01-25.tsv#L1064).
There is no condition on B or A relative to those domains or ranges.

* [T72](../mathematics/set_theory/functions/product_rectangles.miz#L29-L121)
  fixes (u,v). An [image](../doc/design/first100/items-01-25.tsv#L1139)
  witness (x,y) ∈ B × A splits into one input per factor. Conversely,
  independently chosen inputs form a witness in B × A.
* [T73](../mathematics/set_theory/functions/product_rectangles.miz#L139-L231)
  fixes (x,y). The [preimage](../doc/design/first100/items-01-25.tsv#L1149)
  test now selects outputs (u,v) ∈ B × A. The same two edges certify
  domain membership even when a rectangle extends beyond the ranges.

Both sides contain only ordered pairs by D8 and
[product membership](../doc/design/first100/items-01-25.tsv#L414).
Testing every pair therefore suffices by [extensionality](../doc/design/first100/items-01-25.tsv#L5).
Only `base.relations` is imported. The proofs unfold D8 at an edge and
leave product graph construction and uniqueness outside this comparison.

## Independence

Take F = {0 ↦ 2}, G = {1 ↦ 3}. The image of {0} × {1} is {(2,3)}
and its preimage under H is {(0,1)}. The stopped D7 pairing on a
common input has empty domain here. RestrictedRangeSquare also uses a
shared key. RectangularComposition joins two edges at a middle value,
and RectangularPreimageDifferences cuts a single relation. None has the
two independent inputs of D8. [SETFAM_1 T28](setfam_1_t23_t28.md)
tests a single point common to two sets.

The screen matched 336 live theorem statements in RELAT_2, FUNCT_3,
FUNCT_2, PARTFUN1 and GRFUNC_1 to the numbered abstracts. It covered
385 distinct prior headers and 402 records across local MML and Base
history and retained attempts. All HOLD, STOP and NO-RETEST decisions
stand, including the paired graph, T93/T101 and set-family exclusions.

Over three points, materializing H for every pair of partial maps and
every ordered pair of subsets gave 262,144 cases per law. Both passed
all cases, including 67,663 with an empty graph or rectangle side.
Forcing equal input coordinates broke T72 in 111,276 cases. Forcing
equal output coordinates broke T73 in 96,792 cases.

## Source and comparison

[Locked MML 5.106.1517](../provenance/mml-source.lock.json),
[article 26](../doc/design/first100/articles.tsv#L27), *Basic Functions
and Operations on Functions*, Czesław Byliński, © Association of Mizar
Users. [Functions / products and restrictions](../doc/design/first100/subjects.tsv#L27)
owns both laws. Line 34 reserves A and B as sets. Archive, inner archive,
article and abstract hashes matched. Statement hashes include the theorem
line and final LF.

| Item | Statement / item / abstract lines | Statement SHA-256 |
| --- | --- | --- |
| T72 | 2070–2071 / 2070–2118 / 408–409 | `62fedfb577b9e279870c0ccf9382c4ee6e807db3b2adc599098a8e3251fa1523` |
| T73 | 2120–2121 / 2120–2163 / 411–412 | `adcbaea91f6ae8c67663d2f835982510c1e79c8b2dcb182acb17ff55afb88388` |

Parent `bbe5b9bf7b20ff0a650a1e9130844f68f087a48f`, prebuilt processor
`b909a5faba5cb31877c17e0d6f6359db3972eb55`, six Base files from
`0d82903a376c94240a7d4e94b98809c341434107`.
[Fixed hashes](eqrel_1_t8_t30_t40.md#isolated-comparison-evidence)
matched before and after each command. Each used a fresh package, home,
Cargo home, target and temporary directory on CPU 6 with one job,
55 CPU seconds, 59 wall seconds and 2 GiB address space.

* `cargo metadata --locked --offline --format-version 1` found only local
  MML and Base (exit 0, 0.03 s).
* `cargo-mizar mizar verify --locked --offline --message-format json`
  returned success with null error (exit 0, 0.30 s). Both stderr streams
  were empty. Entry SHA-256
  `3e34441ab4c6ddf7b57fcc7abf48547a3deaa5ace71796baab4255c59c56a3a9`.

Local inputs, streams and screen are in
`/tmp/mml-relgroup.gNUHGVok/first.tar.gz`. No build, solver, full suite,
formal admission, pin change or coverage credit.
