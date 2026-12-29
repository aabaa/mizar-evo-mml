# PARTFUN1 T48–T50 · Changing the carriers of partial maps

Both native files passed isolated comparison after one correction each.
No admission, certificate, pin change or coverage credit.

[PARTFUN1 D3](../doc/design/first100/items-01-25.tsv#L1654) puts a graph H
in PFuncs(X,Y) when it is a function with dom H ⊆ X and rng H ⊆ Y.
The domain can be smaller than X. For example, enlarging the target of
PFuncs({a},∅) to {b} keeps the empty graph and adds the graph {(a,b)}.
Enlarging the source to {a,c} then keeps both graphs without assigning
any value at c.

## Proof and correspondence

Both tests quantify over arbitrary candidate sets H. This suffices for
family equality and inclusion because every member of either family is
a set. In D3 the function witnessing H can only be H itself. No family
construction or supplied membership law is assumed.

* [T48 and T49](../doc/design/first100/items-01-25.tsv#L1659-L1660)
  give PFuncs(∅,Y) = {∅} and PFuncs(X,∅) = {∅}.
  [EmptyCarrierPartialMaps](../mathematics/set_theory/functions/empty_carrier_partial_maps.miz#L20-L25)
  combines them under a disjunction. A set without members equals ∅ by
  extensionality, so the two cases give the combined statement and
  substituting ∅ in either position recovers each original.
  Any member of H must give a pair with one coordinate in each carrier,
  impossible if either is empty. [Conversely](../mathematics/set_theory/functions/empty_carrier_partial_maps.miz#L95-L134),
  an empty H satisfies containment and right uniqueness vacuously.
  This proves membership of ∅ as well as exclusion of every other set.
* [T50](../doc/design/first100/items-01-25.tsv#L1661) gives
  PFuncs(X,Y) ⊆ PFuncs(A,B) for X ⊆ A and Y ⊆ B.
  [PartialMapMonotonicity](../mathematics/set_theory/functions/partial_map_monotonicity.miz#L23-L36)
  retains pair shape and right uniqueness. Each occupied row lies in X
  and hence in A. Each output lies in Y and hence in B.
  [The witness](../mathematics/set_theory/functions/partial_map_monotonicity.miz#L107-L112)
  is the unchanged graph.

The two membership tests agree. RELAT_1 lines 34–36 and FUNCT_1 lines
34–36, 54 require pair shape and right uniqueness. By XTUPLE_0 lines
354–356 and 384–386, an edge witnesses both projection memberships.
Thus the bounds put each member in X × Y. Conversely each product member
is a pair with those coordinate bounds by ZFMISC_1 lines 96–98 and
1176–1177. Taking witnesses for either projection gives the required
inclusion. TARSKI lines 29–34 and 71–73 supply extensionality, singleton
membership and inclusion. Only Base relations and subset are imported.
The [partial map results](../doc/design/first100/subjects.tsv#L21)
belong to MML.

## Comparison with earlier results

The screen covered 330 prior headers and 262 reports and notes.
[T84](total_extensions.md) identifies **total** extensions of the empty
graph. For X inhabited and Y empty there are none, while T49 gives one
partial map. [T88](function_agreement.md) varies the required subgraph
on fixed carriers. T50 varies the carriers and keeps each graph fixed.

The new statements test whole graphs. They are distinct from the Base
product statements under expansion of D3, but closely related to them.
An empty product rules out every nonempty graph in T48/T49. T50 can
also be derived by product monotonicity followed by subset transitivity,
retaining right uniqueness. Conversely, given a pair in X × Y, its
singleton is a partial map by ordered-pair injectivity. Applying T50 to
that singleton recovers the product inclusion. The native proof uses
the two projections directly and imports no such theorem. Independence
here means separate source items and proofs, without a claim of logical
independence from product laws.

No earlier input ran. All HOLD, STOP and NO-RETEST decisions stand. T40/T43/T44
were excluded because taking the second function in stopped
[FUNCT_1 T101](funct_1_composite_restrictions.md) to be the identity
on Y gives the same coverage criterion.

A finite check generated partial maps by choosing an optional output per
input on three points. Both predicates agreed with that construction in
65,536 cases, including a possible nonpair. Omitting pair shape from the
projection test admitted 406 extra candidates. Of 729 nested carrier
pairs, 627 gave strict inclusion. These checks carry no proof status.

## Fixed comparison

[Locked MML 5.106.1517](../provenance/mml-source.lock.json),
[article 20](../doc/design/first100/articles.tsv#L21), *Partial Functions*
by Czesław Byliński, © Association of Mizar Users. Archive, inner archive,
source and abstract digests matched. Line 33 reserves the carriers.
Item hashes include the final LF.

| Item | Statement / item / abstract lines | Item SHA-256 |
| --- | --- | --- |
| T48 | 1016–1017 / 1016–1032 / 284–285 | `2a72b95e3d1047de0a36aa1d8ea65429459aba315814bd87192fc69ee8248d18` |
| T49 | 1034–1035 / 1034–1050 / 287–288 | `0710f238609e232c845f21dc6746a84170231a7781460129b72410d64033e815` |
| T50 | 1052–1053 / 1052–1062 / 290–291 | `0dd1bd5ee74435222cbc082e9daede7111c6155a022e3d2c54d72b45ab0dfea7` |

MML parent `ce7064b7e77da2a3ab3355f85307118736d55cc9`,
processor `b909a5faba5cb31877c17e0d6f6359db3972eb55`, six Base files
from `0d82903a376c94240a7d4e94b98809c341434107`.
[Fixed input hashes](eqrel_1_t8_t30_t40.md#isolated-comparison-evidence)
matched before and after each command. Four separate
`cargo metadata --locked --offline --format-version 1` checks found only
local MML and Base. Prebuilt `cargo-mizar mizar verify --locked --offline --message-format json`
used one theorem per package. Each command had fresh home, Cargo home,
target, temporary directory and package, CPU 6, one job, 55 CPU seconds,
59 wall seconds and 2 GiB address space. No build, solver or full suite.

| Input | Exit | Wall seconds | Passing file SHA-256 |
| --- | --- | --- | --- |
| T48/T49 | 1 → 0 | 0.21 → 0.22 | `e44f124c44324c0cfccb37eb6488abb311de809273b27eb8314db72aa7781829` |
| T50 | 1 → 0 | 0.20 → 0.21 | `ffacf5852d70cea19226a83e46ea21821b95d9ee0558d96704d519fdababf5d5` |

Both first runs reported `subset.source.unsupported_or_inconsistent`
without step locations. Both lacked the [required explicit witness](https://github.com/aabaa/mizar-evo/blob/b909a5faba5cb31877c17e0d6f6359db3972eb55/crates/mizar-checker/src/source_sequent.rs#L3999-L4006).
Each correction supplied H for D3 with unchanged statement bytes.
Both returned JSON success with null error. All stderr streams were empty.
Local evidence in `/tmp/mml-cuts.1iqwBuTJ/raw.tar.gz` includes both
versions, commands, metadata, raw results, source spans and finite checks.
