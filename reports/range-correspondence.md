# Second projection and relation range

[RangeUniqueness](../mathematics/set_theory/projections/range_uniqueness.miz)
passed the native development check for **XTUPLE_0 D13 uniqueness only**.
The comparison also identifies three exact formulas already in Base.
No RELAT_1 item receives credit here.

For arbitrary sets R and X, `range_law(R, X)` abbreviates

> ∀ object b, b ∈ X ⇔ ∃ object a, ordered_pair(a,b) ∈ R.

If X1 and X2 satisfy this law for R, each membership test is equivalent
to the same condition on b. Thus the sets agree on every object.
The proof takes X2 itself as the witness for Y = X2 with
`same_members(X1, Y)`, then applies Base
[SetExtensionality](https://github.com/aabaa/mizar-evo-base/blob/2bca74b41cd0e6f9017772feb1d6c5017af3c67e/foundation/src/extensionality.miz#L10-L12).
The predicates name formulas only. The argument uses `ordered_pair` from
`base.relations` without using `graph_range` or citing `GraphRangeDef`.
It allows nonpair members of R and requires no witness that R has a pair.

## Fixed sources

[Mizar 8.1.15 / MML 5.106.1517](../provenance/mml-source.lock.json),
archive SHA-256 `2ca6aa03a8a19aa1d96e4d80c15e32b59bd789c9aff7b0ca9168834c468e8637`.
Both supplied raw members of `mizshare.tar.gz` match
[articles.tsv](../doc/design/first100/articles.tsv). These articles are
outside the lock's selected items. Only the existing member bytes were
checked. The GPL sources remain in external evidence.

| Rank · row | Member | Bytes | SHA-256 |
| --- | --- | ---: | --- |
| 6 · 7 | `./mml/xtuple_0.miz` | 19896 | `cb82ec1330d39c29b6441266771b0bbb92c20e5c213341e608c7c7f5b4fc5b5a` |
| 13 · 14 | `./mml/relat_1.miz` | 68025 | `bb589ca43c0846d48e7184960168b4fad73863f3eed2c599eaca682144a4c951` |

D and T numbers follow [items-01-25.tsv](../doc/design/first100/items-01-25.tsv),
including canceled slots. A keys are local locators. Rows count the header.
Source lines are one-based inclusive. Byte intervals are zero-based,
start inclusive and end exclusive, including the final LF of each span.

### XTUPLE_0

Objects are reserved at line 30 [1076,1138), sets at 324 [6663,6696).
The set binder at 353 [7258,7274) covers D13. Write π₂ for the second
projection on arbitrary sets.

| Item · row | Lines | Raw bytes | Correspondence |
| --- | --- | --- | --- |
| D13 · 333 | 384–413 | [8022,8769) | Constructor 6.K10 has two separate obligations. |
| D13 membership | 384–386 | [8022,8092) | Exact [GraphRangeDef](https://github.com/aabaa/mizar-evo-base/blob/2bca74b41cd0e6f9017772feb1d6c5017af3c67e/foundation/src/relations.miz#L26-L31) membership criterion. |
| D13 existence | 387–400 | [8092,8458) | **Hold.** The original bounds the second coordinate by ⋃⋃R using T7 and separates inside that set using XBOOLE_0 S1. General union existence remains open. |
| D13 uniqueness | 401–413 | [8458,8769) | New proof above. At most one candidate satisfies the criterion. |
| T9 · 335 | 428–438 | [8994,9212) | R ⊆ S ⇒ π₂(R) ⊆ π₂(S). Exact [RangeMonotonicity](https://github.com/aabaa/mizar-evo-base/blob/2bca74b41cd0e6f9017772feb1d6c5017af3c67e/foundation/src/range_bounds.miz#L7-L37). |
| T28 · 367 | 702–715 | [15006,15340) | π₂(R ∩ S) ⊆ π₂(R) ∩ π₂(S). Exact [IntersectionRangeInclusion](https://github.com/aabaa/mizar-evo-base/blob/2bca74b41cd0e6f9017772feb1d6c5017af3c67e/foundation/src/range_projection.miz#L46-L49). |

### RELAT_1

D1 (row 798, lines 34–36 [1216,1297)) requires every member to be
an ordered pair. A41 and A44 (lines 45 [1388,1426) and 48 [1432,1468))
introduce the Relation mode and reserve P and R as relations.
The synonyms for dom and rng bind a **Relation**. A105 (row 813,
line 216 [5049,5078)) names proj1. A112 (row 814, line 223 [5150,5179),
context 220–224 [5119,5184)) names proj2. X and Y are sets and y is
an object by line 30 [1126,1187).

In the table Q denotes the original restriction of R to second coordinates
in Y. D12 is labeled locally `Def10`, and T84, T86 and T88 carry labels
`Th78`, `Th80` and `Th82`. The result of D12 must itself be a Relation.
All six consequences T84–T89 remain on hold with this constructor and type.
A conditional law for a supplied set of pairs or an intersection with an
ambient product cannot supply that constructor.

| Item · row | Lines | Raw bytes | Statement and status |
| --- | --- | --- | --- |
| T11 · 819 | 319–320 | [7591,7665) | P ⊆ R ⇒ (dom P ⊆ dom R ∧ rng P ⊆ rng R). T9 matches only the range conjunct. Domain and the typed bridge remain open. |
| T13 · 821 | 325–326 | [7722,7778) | rng(P ∩ R) ⊆ rng P ∩ rng R. T28 restricted to relations. Typed transfer remains open. |
| D12 · 916 | 1444–1468 | [31287,31954) | Q is a Relation with (x,y) ∈ Q ⇔ y ∈ Y ∧ (x,y) ∈ R. Unresolved. |
| T84 · 918 | 1481–1499 | [32126,32624) | y ∈ rng Q ⇔ y ∈ Y ∧ y ∈ rng R |
| T85 · 919 | 1501–1502 | [32625,32659) | rng Q ⊆ Y |
| T86 · 920 | 1504–1505 | [32660,32696) | Q ⊆ R |
| T87 · 921 | 1507–1508 | [32697,32746) | rng Q ⊆ rng R |
| T88 · 922 | 1510–1524 | [32747,33154) | rng Q = rng R ∩ Y |
| T89 · 923 | 1526–1532 | [33155,33292) | Y ⊆ rng R ⇒ rng Q = Y |
| T159 · 1002 | 2583–2590 | [55956,56136) | rng(X × Y) ⊆ Y for any sets X,Y. Specialization below. |
| T160 · 1003 | 2594–2619 | [56173,56960) | (X ≠ ∅ ∧ Y ≠ ∅) ⇒ (dom(X × Y) = X ∧ rng(X × Y) = Y). Both guards and both equalities are essential to the recorded statement. Blocked. |

[ProductSubsetRange](https://github.com/aabaa/mizar-evo-base/blob/2bca74b41cd0e6f9017772feb1d6c5017af3c67e/foundation/src/range_bounds.miz#L39-L62)
proves R ⊆ X × Y ⇒ π₂(R) ⊆ Y. Its local step `Second` (lines 54–58)
already proves the product bound inside that proof. To obtain the
unconditional T159 formula at set level from the exported theorem, take
R = X × Y and discharge reflexive inclusion by
[SubsetRefl](../mathematics/set_theory/inclusion/subset_refl.miz).
This is a static specialization, with no new theorem or typed registration.
Base `CartesianProductRange` retains an existential first coordinate.
If X is empty, that criterion fails for every b. It cannot establish
the complete T160 statement.

## Verification record

MML parent `f0e940b9d4b82f44d2150223268cd3098a7fa552`.
Base #10 `2bca74b41cd0e6f9017772feb1d6c5017af3c67e`.
All 7 files in the prior `range-1` package and all 11 in `monotone-1`
match their recorded inputs and the corresponding Base bytes, including
the root lock. Both contain `relations.miz` with SHA-256
`2ccec4aa046dedb0b3b47b67d0a38837c4a8694687466b7fef136a72fc0031ae`.
Both final receipts have exit 0, JSON success and empty stderr.
The prior packages were inspected without rerunning them.

| Prior entry | Source SHA-256 | verify.json SHA-256 |
| --- | --- | --- |
| range-1 · range_projection.miz | `257686431ac545bcc3d724bb61eaec2340bf330719ccbcb6eb7e43a32981ac92` | `163f0fef9ea25c8a06660cf289be11c748f29d27c6ad6659b2abe7c4fb2af7bd` |
| monotone-1 · range_bounds.miz | `a2d237c2440da6768a190bda9c84df67684a93fc522df111f65f591d3eb061ad` | `1641b58a3686f5c39c29da8b719f23ade86360289fe4d0946097dccff6f4d267` |

The new isolated package used Base Foundation by path and one MML module.
Processor `b909a5faba5cb31877c17e0d6f6359db3972eb55`, prebuilt cargo-mizar
SHA-256 `d4f752059d3ae98b2dff32e336921e0898db7e2ed8a49cb0fcd8860c8b4df03d`.
Each package used a fresh target, CPU 8, one job, 55 CPU seconds,
59 wall seconds plus one second to kill, and a 2 GiB address-space limit.
Both ran `cargo generate-lockfile --offline` followed by
`cargo-mizar mizar verify --locked --offline --message-format json`.

| 2026-12-26 UTC | Package entry under src | Outcome | verify.json SHA-256 |
| --- | --- | --- | --- |
| 04:39:09.881162–04:39:09.923176 | set_theory/projections/range_uniqueness.miz | Exit 1 before proof checking | `54168349f3a39cc705a3b3ab657d94c95313f212ef9985e8024d0834fbb6fbf5` |
| 04:39:40.076358–04:39:40.316653 | range_uniqueness.miz | Exit 0, JSON success, empty stderr | `bb121c9815ab57531daa0755f3d4b681ee51b471974330a3764d44dff57d9f68` |

The [driver](https://github.com/aabaa/mizar-evo/blob/b909a5faba5cb31877c17e0d6f6359db3972eb55/crates/mizar-driver/src/bin/cargo-mizar.rs#L1285-L1290)
rejects a sole nested module with `expected a top-level 2026 module`.
Only the staged module path changed. Both entries and the repository file
have SHA-256 `15634865a25d71fd2f776e767820bf5a2d1157477861e26e50f32adeb1433429`.
Both locks have SHA-256 `8c364e27a6850850d477ab4608f2898ef7c2cba9c4b2c0869457c91fddd401cb`.

This package result leaves independent audit, individual certification,
constructor admission, official pins and article completion open. No domain
or composition development, Relation attribute, registration, empty-set or
difference work, Kernel, trust or axiom changes are included.
