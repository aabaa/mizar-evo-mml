# FUNCT_1 · Identity and composition

29 December 2026 JST · MML parent `9022c3dfbc8612bfbe667ee1b53c4c5b50d25d34`

**Comparison only.** Three independent original statements passed in five isolated invocations. Both failures are preserved. This supplies no certificate, normal admission, formal or Stage2 credit. The [official pin and accounting](../doc/design/first100.md#x-order-receipt) are unchanged.

## Statements and proofs

Use the [#614 graph conventions](funct_1_image_laws.md#shared-correspondence). F and G are partial functions, X and Y arbitrary sets. All coordinates and graph members are objects. Write F(x,y) for ordered-pair membership. The domain and range tests are existence of an outgoing and incoming edge respectively. Injectivity says that two sources of the same output coincide. Every graph equality tests **both directions** at all ordered pairs.

FUNCT_1 444–445 reverses the relation notation for functions. Thus G ∘ F goes through F first, then G ([RELAT_1 504–506, 535](../doc/design/first100/items-01-25.tsv#L835-L836)). The identity on X has precisely the edges x ∈ X and x = y (RELAT_1 871–873). Under injectivity, [FUNCT_1 1026–1034](../doc/design/first100/items-01-25.tsv#L1106) defines the inverse as the converse, whose edge test flips coordinates (RELAT_1 398–400).

* [T22](../doc/design/first100/items-01-25.tsv#L1092) · [IdentityComposition](../mathematics/set_theory/functions/identity_composition.miz#L11-L14). **id X ∘ id Y = id (X ∩ Y)**. A path from x through t to z gives x = t = z, x ∈ Y and t ∈ X. Conversely use x as the intermediate point. This includes disjoint and empty sets.
* [T28](../doc/design/first100/items-01-25.tsv#L1099) · [InjectiveStabilizer](../mathematics/set_theory/functions/injective_stabilizer.miz#L51-L66). **dom F = X, dom G = X, rng G ⊆ X, F injective and F ∘ G = F imply G = id X**. For G(x,t), choose z with F(t,z) using the range bound and dom F. The composite gives F(x,z), so injectivity gives x = t. The domain of G locates every such loop in X and supplies one at every point of X.
* [T41](../doc/design/first100/items-01-25.tsv#L1119) · [LeftInverseOnRange](../mathematics/set_theory/functions/left_inverse_on_range.miz#L45-L59). **F injective, rng F = dom G and G ∘ F = id (dom F) imply G = F⁻¹**. Every path through y returns to its source. Given G(y,x), choose an incoming F-edge at y. Its source must be x. Given F(x,y), choose an outgoing G-edge at y. Its target must be x. The domain equality supplies both choices. Extending the inverse by an edge outside rng F leaves the composite unchanged and breaks the conclusion.

Only `base.relations` is imported. Private predicates name quantified premises. Internal witness guards t ∈ {t,t} follow from `UnorderedPairDef` for every object. T41 uses `GraphRangeDef`. No supplied composite, inverse, previous result or sibling theorem is assumed. The original T41 proof uses a local lemma and earlier inverse laws. The comparison proves the same statement directly from edges. Its source label is Th40 and its numbered abstract is T41.

## Equivalence screen and audit

Before invocation, the [#614 comparison and withheld T113](funct_1_image_laws.md#selection-and-independence) supplemented its 222-header map and stop ledger. The shared archive records the screen, the three native header hashes and timestamp before the first run.

* **T22 versus units.** Specializing the stopped Base unit laws to diagonals requires X ⊆ Y or Y ⊆ X. Swapping or reversing leaves the incomparable case open. For X = {0,1}, Y = {1,2} the product retains only (1,1). [RELSET_1 T16](relset_1_t16.md) concerns projections under diagonal containment. T99/T100 move restrictions through a path and still leave the composite to evaluate. Neither constructing one diagonal nor cutting a supplied graph twice computes this product.
* **T28 versus coverage.** Apply [T29 and T101](funct_1_composite_restrictions.md#stopped-comparisons) to G followed by F. With F the identity and G a nontrivial permutation, the range and domain tests pass while F ∘ G differs from F. T87 reflects image inclusion and supplies no fixedness equation. Cancellation after a common surjection has the common factor on the other side. Transposing arbitrary G would require its converse to be functional. The converse of a unit law without injectivity fails for constant F.
* **T41 versus cancellation and reversal.** With F a three-cycle, T28 requires G = id whereas T41 requires G = F⁻¹. Both choices pass the prior range, path and image tests, even with the factors swapped or reversed. Inverse exchange and uniqueness already assume an inverse law. Cancellation after F would require a second candidate and a separate proof of its composite equation. Reversing a supplied composite does not determine G. An isolated-edge inverse constructs one graph instead of identifying an arbitrary left inverse.
* **Stopped image bound.** Specializing [EQREL_1 T46](eqrel_1_t46_t57.md#t46--image-bound) to a singleton gives T113's reverse direction. Applying that direction to each edge recovers T46. This tests one row against a target set. It stays true for every function while the two factor equations above vary. Neither this stop nor any earlier input ran.

A standalone parser checked every premise and conclusion against set operations on three points before comparison, across 64 set pairs, 32,768 function/function/set triples and 4,096 function pairs. It also checked T46/T113 on all 64 two-point relation/target pairs. A second implementation using partial-map tables checked the solution sets, converse tests and separating examples. These are bounded audits of the translation and exclusions. The general arguments are above.

## Source and run evidence

Czesław Byliński, *Functions and Their Basic Properties*, © Association of Mizar Users. Reused [#614's locked MML 5.106.1517 members](funct_1_image_laws.md#locked-source). Each statement matched its numbered abstract modulo markers, layout and the terminating semicolon. Lines include both endpoints. Byte intervals cover the full source item including proof and final LF.

| Item | Statement / full item / abstract lines | Item bytes | Item SHA-256 |
| --- | --- | --- | --- |
| T22 | 744–745 / 744–763 / 170–171 | [17676,18167) | `2372832cdcd6b101a91dbe8fb988404bebebb4d3a7ca6fe4c8671e9023282df7` |
| T28 | 922–924 / 922–939 / 198–200 | [22036,22417) | `181a04c46f2f4b4c05c3a2e4ff6291328e6e1327f56c52dffa7a976a785dcbba` |
| T41 | 1233–1234 / 1233–1241 / 274–275 | [28754,28998) | `b414ecd1d6988eb1ef69ff8fae123c987bfc30fa7bedf53dba0f48b6a68ee487` |

The [#614 runner and fixed files](funct_1_image_laws.md#isolated-comparison-evidence) matched before and after. Read-only comparator `b909a5faba5cb31877c17e0d6f6359db3972eb55`, binary SHA-256 `d4f752059d3ae98b2dff32e336921e0898db7e2ed8a49cb0fcd8860c8b4df03d`. Six Base files matched `5686bd5733c05520f8a81a61c43126ba437923dc`. Sequential fresh packages, locked and offline, CPU 5 only, 55 CPU seconds, 59 wall seconds and 2 GiB address space per invocation.

| Item | Exits | Wall seconds | Successful source SHA-256 |
| --- | --- | --- | --- |
| T22 | 0 | 0.16 | `0f8dec13d471054bb271f14501a35ca9dca7927087fd65b24ccc8094835095f8` |
| T28 | 1, 0 | 0.24, 0.26 | `0f643fa66dd5a9ec2cf45c26dd43fe935a3fa88ad524656160f27f9c21dc950b` |
| T41 | 1, 0 | 0.23, 0.24 | `d0b8215833ae06a44557e041df9e08682fb8fa100aec67d38b2dd2e0d1231b9d` |

Both failures reported `kernel.theorem.unproved` without a step location. Each correction introduced the endpoints earlier, separated path and domain facts and made ordered-pair equality explicit. Headers remained byte-identical. Each success returned one JSON record with `success: true`. All stderr streams were empty. Each library file matches its passing input.

Local handoff `/tmp/ev-laws.e0Zsp87n/raw.tar.gz`, SHA-256 `42c9147c049d4aca4f839e3ad2a40e4ef05eeb68f4cbcfc2f0ba6db9f2bec082`. See `screen.md`, `raw/audit`, `raw/distinctions`, `raw/spans.tsv`, `raw/results.tsv` and `manifest.sha256`. The archive preserves all packages, streams, commands, timings and hashes. Source excerpts and notices stay under `reference-GPL` outside the library.
