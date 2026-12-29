# Inverse functions on the original carriers

**PARTFUN1 T9 and FUNCT_2 T25 passed together** on the first fixed
comparison. [T9](../mathematics/set_theory/functions/inverse_carriers.miz#L117-L350)
says that the inverse of an injective partial function from X to Y is a
partial function from Y to X. [T25](../mathematics/set_theory/functions/inverse_carriers.miz#L365-L450)
says that if f is a Function of X,Y, is one-to-one and has range Y,
then its inverse is a Function of Y,X.

## Fixed originals

Mizar 8.1.15, MML 5.106.1517, Czesław Byliński, *Partial Functions* and
*Functions from a Set to a Set*, © Association of Mizar Users.
Before extracting articles, the [inventory](../doc/design/first100/articles.tsv)
gave ranks 13, 14, 20 and 23 for RELAT_1, FUNCT_1, PARTFUN1 and FUNCT_2.
The [locked archive](../provenance/mml-source.lock.json), inner distribution
and order matched. The first 100 names with LF hashed to
`a1421960e8f582aa96f185d31f031adace82bc292eff0029b1a93c975ea93d43`.
All four source and abstract hashes matched their inventory rows.
The two statements agree with their abstracts after removing labels,
terminators and whitespace differences. Digests include the theorem line
and final LF in the source.

| Rank and item | Source statement / item / abstract lines | Statement SHA-256 |
| --- | --- | --- |
| [20 · PARTFUN1 T9](../doc/design/first100/items-01-25.tsv#L1613) | 333–334 / 333–344 / 103–104 | `8e90f6882592ccf1a02fc37410f28824fda01648ec050fe197fa527231477d1d` |
| [23 · FUNCT_2 T25](../doc/design/first100/items-01-25.tsv#L1888) | 594–596 / 594–624 / 211–213 | `b49dc4e3b1d5787fc0a427f8114f994062e680d1c447422f934a6a656824e6be` |

X,Y are arbitrary sets (reserves PARTFUN1 33 and FUNCT_2 34). F and I
are sets. Coordinates and tested members are objects. PARTFUN1 149,
RELSET_1 38 and FUNCT_1 34–36 give the product bound and right uniqueness.
Write F(x,y) for membership of the ordered pair. FUNCT_1 D4 at 784–786
becomes F(x,y) ∧ F(z,y) ⇒ x = z. Each edge ensures definedness, and
FUNCT_1 T1 at 156–157 identifies its value in both directions.

Under precisely that injection guard, FUNCT_1 D5 at 1027–1033 takes the
converse (RELAT_1 D7 at 398–400). [FUNCT_1 T32](../doc/design/first100/items-01-25.tsv#L1107),
local Th31, characterizes it by dom I = rng F and exchange of the defined
values. With this domain, its value test is exactly I(y,x) ⇔ F(x,y).
The product bound excludes every nonpair, so any two witnesses have the
same members. The existential in each header therefore denotes the
specified inverse. Neither the inverse nor its domain is an input.

## Dependency and reconstruction

The [application at lines 125–130](../mathematics/set_theory/functions/inverse_carriers.miz#L125-L130)
uses the whole [Base #84 DirectedUnionInverse](https://github.com/aabaa/mizar-evo-base/blob/1fb57e0f9645c70f287cc065a6f803a2d5a2680e/foundation/src/directed_union_inverse.miz#L113-L149).
The graph F can have arbitrarily many edges. Only its family of stages
is a singleton. The proof establishes the #82 and #83 data directly.

1. Cut S out of X by existence of a local F-edge. The product bound
   places every such input in X and every output in Y. Thus S is the
   exact domain and rng F ⊆ Y. No choices are collected.
2. Take H = {F}. Its union is F on every object. Each member lies in F
   and F itself extends any two members, even when F is empty. Its
   sources are exactly S and targets exactly rng F. Local injectivity
   is equivalent to injectivity of F and both hold.
3. [Open the witness from #84](../mathematics/set_theory/functions/inverse_carriers.miz#L254-L347).
   It supplies single-valued I, exchange, dom I = rng F and the bound
   I ⊆ rng F × S. Split each member of I into its two coordinates and
   transport that same pair to Y × X. Both inclusions can be strict,
   as with F = {0 ↦ 1} on X = Y = {0,1}.
4. T25 applies T9. FUNCT_2 89 and [D1 at 39–42](../doc/design/first100/items-01-25.tsv#L1849)
   require dom F = X when Y is inhabited and F = ∅ otherwise.
   The reversed test changes the target to X. Range equality gives
   dom I = Y. If X = ∅ the product Y × X forces I = ∅. When only Y
   is empty, F = I = ∅ and dom I = Y still holds. The proof retains
   the forward type even though the last step only needs surjectivity.

The preselection screen included the earlier 458-header inventory,
local Git history and report blobs, and subsequent STOP decisions.
[Inverse composites](funct_1_injective_factors.md) compute identity
products. Left inverses test a supplied factor or infer injectivity.
BoundedInverse alone gives no right uniqueness. IsolatedEdgeInverse
selects edges of a cut with two uniqueness tests. It would still require
identifying every original edge and establishing the inverse type on the
declared carriers. T9 needs neither a listing nor surjectivity. With
X = {0}, Y = {0,1} and F = {0 ↦ 0}, T9 holds but the reverse graph
fails quasi-totality, showing the role of the extra range hypothesis in T25.

No composition, finite listing or preorder is given or needed.
The separate directed restriction STOP remains closed, as do the
compatibility, projection-family and FINSET_1 exclusions. All existing
HOLD, STOP and NO-RETEST decisions stand.

## Obligation audit

The [fixed Boolean rule](https://github.com/aabaa/mizar-evo/blob/b909a5faba5cb31877c17e0d6f6359db3972eb55/crates/mizar-kernel/src/checker.rs#L5458-L5497)
counts a quantified formula as one atom. The table covers all 61
`thus thesis` sites by source line. The bounds concern local Boolean
steps after specialization and definition expansion where used.
Complete quantified laws match structurally. The CLI reports a package
result only, so this is a source audit.

| Justification | Lines in inverse_carriers.miz |
| --- | --- |
| Whole quantified law | 127, 349, 378, 449 |
| Universal instance | 146, 166, 192, 261, 388, 429 |
| Quantifier, witness or product, ≤6 per local step | 138, 148, 158, 170, 176, 184, 196, 204, 210, 218, 227, 233, 238, 248, 270, 296, 309, 330, 334, 338, 345, 347, 397, 433, 445, 447 |
| ≤4 | 168, 172, 194, 244, 252, 265, 288, 304, 322, 326, 332, 343, 407, 411, 415, 422, 431, 437, 443 |
| ≤5 | 222, 280, 284, 292, 392 |
| 6 | 256 |

Line 256 uses the stage data, domain, sources, targets, injection and
local injection. The biconditional reuses the last two atoms.
At 334 the split keeps one pair, with both membership guards and
the equality to the original member. At 347 and 447 the existential
and its elimination use the same witness. The self-membership guards
I ∈ {I}, x ∈ {x} and y ∈ {y} hold for every admissible witness.

## Isolated comparison

MML parent `3f46123a0bf7f8c1bf6bc4b0b36debf70135b444`, Base #89
`1b0c44e92bf7a88d27f23e6bf201e4c063e2c19a`. The #84 blob is
`aa9d8a9d245d66b53f8c922008321f34da11bced`. All 11 staged Base files
matched Git. Only the seven ordinary modules in the import closure
were present, including bounded_inverse, extensionality and
membership_agreement. No earlier input ran separately.

The existing b909a5f driver matched SHA-256
`d4f752059d3ae98b2dff32e336921e0898db7e2ed8a49cb0fcd8860c8b4df03d`.
Fresh package, home, Cargo home, target and temp per invocation.
CPU 4, one job, 55 CPU seconds, 59 wall seconds, 2 GiB address space.
The first metadata preflight exited 101 because a scratch reference
manifest enclosed the package. Moving the reference files aside left
the staged inputs unchanged. Locked offline metadata then resolved
only local mml → base 0.1.0.

One `cargo-mizar mizar verify --locked --offline --message-format json`
exited 0 in 1.87 s, peak RSS 59,744 KiB, empty stderr, success true
and error null. Verified source SHA-256
`a0c0250736b8d684d08000783e3530682e8e2fe89dcdcc17f315e24a6d790916`.

Independent finite controls used three coordinates and a nonpair.
Of 65,536 carrier and graph combinations, 286 satisfied T9 and 41
satisfied T25. Exhausting 292,864 inverse candidates gave one exact
witness per injection. Both carrier bounds were strict in 148 cases.
Removing injectivity gave 120 nonfunctional converses. Dropping range
equality admitted 45 failures of reverse quasi-totality.

Comparison only. No build, solver, full suite, admission, article
completion, credit or pin change.
