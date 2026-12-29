# FUNCT_2 T13 · When a composite relation covers its source

[QuasiTotalComposition](../mathematics/set_theory/relations/quasi_total_composition.miz#L40-L56)
passed isolated comparison on attempt 02. Let F from X to Y and G from Y
to Z be quasi-total relations. **If Y is empty, require Z or X to be
empty.** Then F followed by G is quasi-total from X to Z.

## Exact interpretation and proof

[FUNCT_2 D1](../doc/design/first100/items-01-25.tsv#L1849) requires the
domain to equal the source when the target is inhabited. Otherwise the
relation must be empty. By [RELSET_1](../doc/design/first100/items-01-25.tsv#L1527),
F is a subset of X × Y. The [subset type](../doc/design/first100/items-01-25.tsv#L600-L601)
uses an inhabited power set since the product itself belongs to it.
[Product membership](../doc/design/first100/items-01-25.tsv#L414) means
every member is a pair and every edge has coordinates in the stated
carriers. Thus an empty target forces an empty graph. Otherwise
[domain equality](../doc/design/first100/items-01-25.tsv#L332) reduces to
an output in Y for each x in X. The same reasoning applies to G.

[RELSET_1](../doc/design/first100/items-01-25.tsv#L1552) types the
[RELAT_1 D8 product](../doc/design/first100/items-01-25.tsv#L835-L836)
as a relation from X to Z. Its edges are exactly paths F(x,y), G(y,z).
[Bounds](../mathematics/set_theory/relations/quasi_total_composition.miz#L75-L97)
puts x in X and z in Z, excluding every path when Z is empty.

For [coverage](../mathematics/set_theory/relations/quasi_total_composition.miz#L99-L167),
fix x in X and c in Z. The guard supplies an inhabitant of Y. Hence F
has an edge from x to some y in Y. Since c inhabits Z, G has an edge from
that y to some z in Z. This gives a path from x. Neither y nor z has to
equal the inhabitant that enabled its choice. When X is empty there is
no x to check. Conversely, with X and Z inhabited but Y empty, both
empty relations are quasi-total and their composite misses every input.

## Independence

* [RELAT_1 T27](https://github.com/aabaa/mizar-evo-mml/blob/51ae0935ce20c1eee7a6a0e765b0ec885bbe1680/reports/composition_laws.md)
  and [FUNCT_1 T90](funct_1_image_laws.md#t90--extending-a-preimage-witness)
  require rng F ⊆ dom G. Take X = Y = {0}, F = {(0,0)} and Z = G = ∅.
  T13 applies even though the composite loses the entire domain.
* [Stopped FUNCT_1 T101](funct_1_composite_restrictions.md#stopped-comparisons)
  tests a biconditional for functions on an arbitrary input set.
  For relations, paths from every input need not extend every intermediate
  value. Take F = {(a,b),(a,d)}, G = {(b,c)} with b ≠ d. The path from a
  exists but d has no successor. T13 obtains the second edge from G's
  own quasi-totality when Z is inhabited.
* [Base composition stops](https://github.com/aabaa/mizar-evo-base/blob/0d82903a376c94240a7d4e94b98809c341434107/foundation/composite_paths.md)
  concern constructing a total function or preserving surjectivity.
  T13 allows multivalued rows and unused targets. Only ordered pairs from
  Base `relations` occur in the proof. The five private predicates abbreviate
  the expanded statement. No prior theorem runs as a dependency.

The screen covered 326 prior header texts and found no renamed match.
All HOLD, STOP and NO-RETEST decisions stand. A separate two-object
diagnostic checked 512 typings including a nonpair, then all 64 carrier
triples. All 247 guarded cases passed, including 137 with a multivalued
factor. All nine cases violating the guard failed the conclusion.

## Source and comparison evidence

[Locked MML 5.106.1517](../provenance/mml-source.lock.json),
[article 23](../doc/design/first100/articles.tsv#L24), *Functions from
a Set to a Set*, Czesław Byliński, © Association of Mizar Users.
The archive, inner archive, article and abstract hashes matched.
[Th13](../doc/design/first100/items-01-25.tsv#L1875) uses the set
reserve at line 34. Hashes include the final LF.

| Text | Lines | SHA-256 |
| --- | --- | --- |
| Statement | 381–383 | `97b7005b4f096a223a8f71550281a258a6fe18d273b0d525e41f99cfa4bb9b07` |
| Item, bytes [9366,9850) | 381–399 | `1521a525d7c03faacd2bc11bf94ec77b00a063b46b0410982cb918a999a74127` |
| Abstract | 152–154 | `09e7d8512bf6fdba2d52643a422a53563c49c0b192368a85ca06883a78588cdf` |
| Native statement, both attempts | 40–56 in 02 | `e4fc2f989b2230f459ea4c320a0aa9fb2c3a38ccd58afaac03a42a6d99a05216` |

MML `bd44c8f3ab994e1aa38ebb2f642eba91fabcba58`, processor
`b909a5faba5cb31877c17e0d6f6359db3972eb55`, six Base files from
`0d82903a376c94240a7d4e94b98809c341434107`.
All [15 fixed hashes](funct_2_t32_t34.md#isolated-comparison-evidence)
matched before and after. Each command used a fresh package, home,
Cargo home, target and temporary directory, CPU 6, one job, 55 CPU
seconds, 59 wall seconds and 2 GiB address space.

`cargo metadata --locked --offline --format-version 1` exited 0 in 0.03 s
with only local MML and Base. The prebuilt `cargo-mizar` ran
`mizar verify --locked --offline --message-format json`. All stderr
streams were empty.

| Attempt | Exit and JSON result | Wall | Input SHA-256 |
| --- | --- | --- | --- |
| 01 | 1 · `subset.source.unsupported_or_inconsistent` | 0.23 s | `c589af89e192497cb59a2a835e54d5d4196a67f9949930e64e3b47db51064cc9` |
| 02 | 0 · success, null error | 0.24 s | `9b412694750a488051ef87596c3621cc6b886a398debe1de06aaa1e43406d121` |

The diagnostic gave no location. In 01 the local assumption repeated
a quantified guard. The checker assigns [distinct slots](https://github.com/aabaa/mizar-evo/blob/b909a5faba5cb31877c17e0d6f6359db3972eb55/crates/mizar-checker/src/source_sequent.rs#L3203-L3207)
to the two occurrences and [compares ordinary assumptions structurally](https://github.com/aabaa/mizar-evo/blob/b909a5faba5cb31877c17e0d6f6359db3972eb55/crates/mizar-checker/src/source_sequent.rs#L3614-L3619).
The sole correction named that guard [privately](../mathematics/set_theory/relations/quasi_total_composition.miz#L33-L38)
and unfolded it at use. The public statement stayed byte-identical.

Local evidence in `/tmp/mml-cut.3o6Rd2ay/raw.tar.gz` preserves both inputs,
the diff, commands, streams, resource logs and independent review.
Package comparison only. No admission, certificate, pin change or article credit.
