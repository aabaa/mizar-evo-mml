# RELSET_1 T9 and T10 · When a projection fills its carrier

**Both originals passed one joint comparison after a proof correction.**
Let X and Y be arbitrary sets and R ⊆ X × Y.

* [T9](../mathematics/set_theory/relations/projection_tests.miz#L21-L24).
  Every x in X has an outgoing edge iff dom R = X.
* [T10](../mathematics/set_theory/relations/projection_tests.miz#L126-L129).
  Every y in Y has an incoming edge iff rng R = Y.

For X = {a}, Y = {b,c,d} with all four points distinct, take a → b and
a → c. The domain is full and d is missed. Reversing the edges and
exchanging the carriers gives full range with an unused source. If X is
empty, R is empty, so the domain is full and the range is full exactly
when Y is empty.

## Source and representation

The [rank 19 and 25 rows](../doc/design/first100/articles.tsv#L20-L26)
matched before extraction. The [locked archive](../provenance/mml-source.lock.json),
inner archive, published order and both pairs of source and abstract hashes
matched. Only rank 19 supplied goals. MML 5.106.1517, *Relations Defined on
Sets*, Edmund Woronowicz, © Association of Mizar Users. Lines are inclusive.
Statement hashes include the final LF.

| Item | Statement / item / abstract | Statement SHA-256 |
| --- | --- | --- |
| [T9](../doc/design/first100/items-01-25.tsv#L1549) | 245–247 / 245–266 / 123–125 | `90fa6fd8fbcf83e83deddb6147b377d8a340c2828bccce43b80f585d62018e69` |
| [T10](../doc/design/first100/items-01-25.tsv#L1550) | 268–270 / 268–289 / 127–129 | `fffbb660edb7469e3c01b26ecb4899abd4c7676e5f10d43a900687417e500f2d` |

The [reserves and mode](../doc/design/first100/items-01-25.tsv#L1526-L1530)
give the sole guard. A [subset](../doc/design/first100/items-01-25.tsv#L601)
of the product is an element of its [power set](../doc/design/first100/items-01-25.tsv#L412),
which always contains the empty subset. RELAT_1 lines 216 and 223 identify
dom and rng with the [two projections](../doc/design/first100/items-01-25.tsv#L332-L333).
Both headers use object witnesses and express equality by
[extensionality](../doc/design/first100/items-01-25.tsv#L5).

In each forward proof the given witnesses supply one inclusion. For the
other, the proof puts the same edge in the [product](../doc/design/first100/items-01-25.tsv#L414)
and reads off its [endpoint](../doc/design/first100/items-01-25.tsv#L516).
The internal test t ∈ {t,t} admits every object. The reverse proofs specialize
the membership equivalence at each carrier point. Only definitions from
`base.relations` and `base.subset` are imported.

## Distinctness and controls

The screen covered 441 distinct headers and 493 reports and notes. A prior
screen for [T4 and stopped T8](relset_1_t4_t8.md) set aside T9–11.
No prior attempt or standing exclusion was found for these biconditionals.
ProductSubsetProjections and ProductSubsetRange give upper bounds even
when a carrier point is missed. [T16](relset_1_t16.md) requires every
source loop. [T23](relset_1_t23.md) recovers the occupied projections
by nested images. [Stopped FUNCT_1 T101](funct_1_composite_restrictions.md)
tests extension through a second function. None supplies these two tests
on arbitrary multivalued relations. All HOLD, STOP and NO-RETEST decisions stand.

A separate parser evaluated both sides of the frozen headers against
direct projections of edge sets on three points. Of 32,768 graph and
carrier combinations, 1,193 met the product guard. Both projections were
full in 512, only the domain in 217, only the range in 217 and neither in
247. For each theorem, reversing the edge in the witness test gave 408
disagreements and replacing equality with the upper bound gave 464.
Dropping the product guard exposed 22,904 counterexamples per theorem.
These are finite controls only.

## Isolated comparison

MML parent `01f87bad411475e497e16197cd1d0a40e32274b2`, prebuilt processor
`b909a5faba5cb31877c17e0d6f6359db3972eb55`, six Base files from
`0d82903a376c94240a7d4e94b98809c341434107`. Fixed inputs matched before
and after each command. Each call used a fresh package, home, Cargo home,
target and temporary directory on CPU 6 with one job, 55 CPU seconds,
59 wall seconds and 2 GiB address space. Locked offline metadata resolved
only local MML and Base. Both `cargo-mizar mizar verify --locked --offline --message-format json`
runs had empty stderr and identical headers.

| Run | Exit / wall time | Native SHA-256 |
| --- | --- | --- |
| 01 | 1 / 0.25 s | `1a70f8cf8c281c2bf570367cd450e7eaa5515d3236a94d97b71ce595f51a3902` |
| 02 | 0 / 0.27 s | `a6e521f1d7cd7a5f4766b70f8149c92f8ee8c4f2a8489269bada9280bb4451ec` |

Run 01 returned `subset.source.unsupported_or_inconsistent` without a
location. Neither block had the explicit witness introduction required by
[the fixed checker](https://github.com/aabaa/mizar-evo/blob/b909a5faba5cb31877c17e0d6f6359db3972eb55/crates/mizar-checker/src/source_sequent.rs#L3998-L4006).
Run 02 explicitly chose the ordered pair in R and the product in both
proofs. It returned JSON success with null error. The library file matches
run 02. Both inputs and raw results are preserved in
`/tmp/fixed100-domain.OYdsjZdB/comparison.tar.gz`.
No solver, build, full run, pin change, formal admission or coverage credit.
