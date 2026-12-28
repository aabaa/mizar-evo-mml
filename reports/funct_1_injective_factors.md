# FUNCT_1 · Injective factors and inverse equations

29 December 2026 JST · MML parent `aa89ad385756c9d34ee9e4fba0b1012bba75c566`

**Comparison only.** Three original statements passed in six isolated invocations. Each passed on its first correction with an unchanged statement. No certificate, ordinary admission, formal or article credit, Stage2 or release change. The [official pin and accounting](../doc/design/first100.md#x-order-receipt) are unchanged.

## Three proofs

Use the [#614 graph conventions](funct_1_image_laws.md#shared-correspondence) and [#616 composition and inverse definitions](funct_1_identity_composites.md#statements-and-proofs). F and G are partial functions. F(x,y) denotes ordered-pair membership. All coordinates and graph members are objects. G ∘ F follows F first. Domain and range membership mean existence of an outgoing and an incoming edge respectively. An injective function has at most one source for each output.

* [T26](../doc/design/first100/items-01-25.tsv#L1097) · [InjectiveFactors](../mathematics/set_theory/functions/injective_factors.miz#L38-L54). **If G ∘ F is injective and rng F = dom G, then F and G are both injective.** Extend two F-edges ending at the same point by a common G-edge. Injectivity of the composite identifies their sources. For two G-edges ending at the same point, lift each source through F. The two paths start at the same point, so functionality of F identifies the G-sources. The two arguments use opposite directions of the range equality.
* [T31](../doc/design/first100/items-01-25.tsv#L1102) · [LeftInverseInjectivity](../mathematics/set_theory/functions/left_inverse_injectivity.miz#L38-L51). **If there exists a Function G with G ∘ F = id (dom F), then F is injective.** For F(x,z) and F(y,z), the identity supplies a path from x to x. Functionality of F forces its middle point to be z. Now y goes through z to x, so y = x. G is existentially quantified, with no bound on its domain.
* [T39](../doc/design/first100/items-01-25.tsv#L1114) · [InverseComposites](../mathematics/set_theory/functions/inverse_composites.miz#L40-L52). **If F is injective, then F⁻¹ ∘ F = id (dom F) and F ∘ F⁻¹ = id (rng F).** The first product relates sources sharing an output, the second relates outputs sharing a source. Injectivity and functionality give the respective equalities. Each incident edge also gives the required return path, so both identities have their full support. FUNCT_1 1026–1034 defines the inverse under the stated guard as the converse. The source label here is Th38.

Each proof imports only `base.relations`. Private predicates name parts of the expanded formulas. Internal tests t ∈ {t,t}, including for the witness G, follow from `UnorderedPairDef`. No composition, inverse, named MML result or sibling theorem is supplied as an extra premise.

## Equivalence screen before invocation

The local record `screen.md` supplements the #614 header inventory and stop ledger with #614 and #616 results. No prior input ran.

* **T26 and Base CompositionInjectivity.** The prior implications recover injectivity of F from the composite and prove sufficiency of two injective factors. Take F = {0 ↦ 0} and G = {0 ↦ 0, 1 ↦ 0}. Both implications hold, yet G merges two inputs. T26 requires the missing coverage and recovers G as well. Reversing the order changes the path, and taking functional converses would assume injectivity. [T29 and T101](funct_1_composite_restrictions.md#stopped-comparisons) test range or domain conditions. With F the identity and G constant on two points, coverage and equal ranges hold while the product fails injectivity.
* **T31 and T41.** For F = {0 ↦ 1}, G = {1 ↦ 0, 2 ↦ 0} witnesses T31 but fails the domain match of both T26 and [T41](funct_1_identity_composites.md#equivalence-screen-and-audit). T41 starts with injectivity and identifies G. T31 cannot identify G. Even a proof via typed composition would first need to establish coverage from the identity. A condition on singleton fibers or images supplies no such function witness without a separate construction.
* **T39 and earlier inverses.** Substituting the converse in T41 presupposes the first equation. Inverse exchange and uniqueness concern edges of a supplied inverse. The isolated-edge construction gives conditional returns on a cut. To obtain T39 one must still identify that cut and its reverse and prove coverage of both projections. For F = {0 ↦ 1, 1 ↦ 2} the products have distinct supports {0,1} and {1,2}. Neither input is an identity as in the unit laws or T22. T28 tests whether a composite equals a factor.
* **Other exclusions.** The [T113 and EQREL_1 T46 equivalence](funct_1_image_laws.md#selection-and-independence) tests row closure under a target condition. A constant function on two points satisfies that condition but has no left inverse and fails the first diagonal equation. The image, restriction and projection comparisons T63/64/87/90, T99/100 and RELSET_1 T16/23 do not test these factor or inverse equations.

Before invocation, a separate parser compared every expanded guard and conclusion with graph operations on three points, including 4,096 pairs of partial functions for T26 and 64 functions each for T31 and T39. A second check used row tables for all two-point relations, including nonfunctions, on the passing headers. These bounded checks audit the translation.

## Source and comparison evidence

Czesław Byliński, *Functions and Their Basic Properties*, © Association of Mizar Users. Reused [#614’s locked FUNCT_1 members](funct_1_image_laws.md#locked-source) and #616’s definition spans. Each original matched its numbered abstract modulo theorem markers, layout and the final semicolon. Lines are inclusive. Full item byte intervals include the proof and final LF.

| Item | Statement / full item / abstract lines | Item bytes | Original item SHA-256 |
| --- | --- | --- | --- |
| T26 | 829–830 / 829–851 / 191–192 | [19510,20170) | `a7da3d4fbca2a58558648bb819cc9459665d7b82278ef10cc5b4cc21310241ed` |
| T31 | 980–981 / 980–988 / 212–213 | [23124,23318) | `453820ef62d6d5d42ca326df267b4974f2d10d1192784c7b047668f7b62f8100` |
| T39 | 1178–1179 / 1178–1199 / 261–262 | [27516,28044) | `794b8b4f52cc41d7a7701e2c5716c6cce44fc14f3caa9ae0b3ec9c28fd8d407f` |

The [#614 isolated runner](funct_1_image_laws.md#isolated-comparison-evidence) used CPU 6 here. Read-only comparator `b909a5faba5cb31877c17e0d6f6359db3972eb55`, binary SHA-256 `d4f752059d3ae98b2dff32e336921e0898db7e2ed8a49cb0fcd8860c8b4df03d`. The six Base files matched `5686bd5733c05520f8a81a61c43126ba437923dc`. Identities matched before and after. Sequential fresh packages ran locked and offline, one job, debug and incremental off, 55 CPU seconds, 59 wall seconds and 2 GiB address space per invocation.

| Item | Exits | Wall seconds | Original statement SHA-256 | Passing native file SHA-256 |
| --- | --- | --- | --- | --- |
| T26 | 1, 0 | 0.27, 0.29 | `9f3c57d099ecc4d01863207a3b52c6a9f86e991f9b193a4686c5e42832607654` | `56c8cd969b170cffcf534c5b7e3c0d2f2bf25196d0e9f74aa8aaeaa469088779` |
| T31 | 1, 0 | 0.21, 0.22 | `5c29c5e04923a99b8785c4d4d53c279333b31eec36bf8b03a2a70ec7c99a8b78` | `b96309dacedd42076f5ba27051b5a6348b3cfac6278741e58d007f717cd88413` |
| T39 | 1, 0 | 0.23, 0.26 | `191a031dab0d68b9d766d12747544f95ce3379d7b6cc78a52eb2f7de7081b040` | `f9e9eefec1a31a63b90da1ea47cedcae0679b0500e21f7f541894e68e7137e0a` |

T26 and T31 first reported `kernel.theorem.unproved` without a step location. T26 specialized the range test separately at both sources. T31 exposed the function and intermediate witnesses with explicit membership guards. T39 first reported `subset.source.unsupported_or_inconsistent`. Its correction named the quantified tests privately and separated each direction of both equations. Each success returned one JSON record with `success: true`. All stderr streams were empty. The three library files match the passing inputs byte for byte.

Independent read-only review found no issues in the original statements, proofs, exclusions or six raw results. The local handoff `/tmp/ev-inverses.Z5KUBCln/raw.tar.gz` (SHA-256 `bea8c8ed775659f50e2641bb0ea8d25671fa8202dea12773d0a19b61307b8728`) includes `screen.md`, `raw/spans.tsv`, `raw/audit`, `raw/results.tsv`, `raw/independent-review.txt`, all six packages and streams, and `manifest.sha256`. Original excerpts and notices remain under `reference-GPL` outside the library.
