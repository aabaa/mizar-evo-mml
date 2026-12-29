# RELSET_1 · Projection bounds and field containment

29 December 2026 JST · MML parent `175a1948cc3372840cdaf951b83998c8709c420a`

**T4 passed bounded comparison. T8 stopped after a repeated source diagnostic.** Only [ProjectionBounds](../mathematics/set_theory/relations/projection_bounds.miz#L26-L33) entered the library. No admission, certificate, article or item credit, or pin change.

## Two uses of the carriers

[T4](../doc/design/first100/items-01-25.tsv#L1536) allows a relation R to be used as a relation from X to Y whenever dom R ⊆ X and rng R ⊆ Y. For example, a source may have two targets and another source may have none. Requiring a function or equality of the domain with X would exclude this example.

The proof takes an arbitrary member p of R. [Relation shape](../doc/design/first100/items-01-25.tsv#L798) gives p = ⟨a,b⟩. Without this hypothesis a nonpair could evade both projection tests. The same edge witnesses a ∈ dom R and b ∈ rng R. Apply each bound and put p in [X × Y](../doc/design/first100/items-01-25.tsv#L414). The [typed mode](../doc/design/first100/items-01-25.tsv#L1527) means [inclusion](../doc/design/first100/items-01-25.tsv#L601) in that product. The [power set](../doc/design/first100/items-01-25.tsv#L412) contains the empty subset even when the product is empty.

[T8](../doc/design/first100/items-01-25.tsv#L1548) starts with R ⊆ X × Y and concludes field R ⊆ X ∪ Y. The [field](../doc/design/first100/items-01-25.tsv#L823) and both [unions](../doc/design/first100/items-01-25.tsv#L20) expand to disjunctions. The conclusion loses orientation. With X = {a}, Y = {b} and a ≠ b, the single edge b → a passes the field test and violates both bounds in T4.

Both headers quantify over objects in the [projection tests](../doc/design/first100/items-01-25.tsv#L332-L333). They use only definitions from `base.relations` and `base.subset`. The unordered pair guards a ∈ {a,a} and b ∈ {a,b} allow every choice of coordinates. Neither comparison constructs a domain, field or union, or relies on a previous comparison proof.

## Overlap check

The screen covered 76 live theorem abstracts across RELSET_1, RELAT_2 and GRFUNC_1, 292 distinct prior headers and 122 reports and screening records. It included [PARTFUN1 T72 and FUNCT_2 T84](total_extensions.md), the FUNCOP_1 T87/T17 and PARTFUN2 T42 stops and later Base work. The subgraph, compatible union, diagonal, restriction and image branches stayed closed.

* T4 types the entire relation from two upper bounds. EdgeProjections starts with an edge and a supplied domain. ProductSubsetProjections extracts coordinates from an existing product bound. Product monotonicity needs the additional inclusion of R in the product of its own projections to yield T4. The original proof uses that route. The comparison [works directly with p](../mathematics/set_theory/relations/projection_bounds.miz#L56-L130).
* The stronger oriented coordinate result implies T8 by cases. Stopped WELLORD1 T12 also requires transfer from a square cut to its parent field. Applying it here would first require identifying R with the cut on X ∪ Y. Applying T8 to a square cut gives only the carrier bound. Neither earlier input was run.

## Comparison evidence

[Locked MML 5.106.1517](../provenance/mml-source.lock.json), [article 19](../doc/design/first100/articles.tsv#L20), *Relations Defined on Sets*, Edmund Woronowicz, © Association of Mizar Users. Both source statements matched their numbered abstracts. Lines are inclusive.

| Item | Statement / item / abstract | Exit and wall seconds | Final input SHA-256 |
| --- | --- | --- | --- |
| T4 | 138–139 / 138–146 / 74–75 | 1 · 0.19 → 0 · 0.21 | `ee029d45abec2d20e6acddb38f8765d963ddb8f880a51d5e7282d69032896615` |
| T8 | 238–239 / 238–243 / 120–121 | 1 · 0.18 → 1 · 0.19 | `d087c860ea6dd7298635f73f711033ec40a0b4a00254413ac3bd4e43d6b9a2b4` |

T4 initially returned `kernel.theorem.unproved`. The correction kept the arbitrary member fixed through decomposition and instantiated each bound at its coordinate. T8 isolated the incidence disjunction and bound the point explicitly. Both T8 attempts returned identical `subset.source.unsupported_or_inconsistent` records. **STOP / NO-RETEST.** Neither diagnostic located a step. Both headers stayed byte-identical.

Comparator `b909a5faba5cb31877c17e0d6f6359db3972eb55`, Base `5686bd5733c05520f8a81a61c43126ba437923dc`. Four sequential isolated `cargo-mizar mizar verify --locked --offline --message-format json` invocations on CPU 6. Each had a fresh target, one job, 55 CPU seconds, 59 wall seconds and 2 GiB address space. Peak RSS was 35,636 KiB. All stderr streams were empty.

A separate parser compared the header clauses with direct set operations on three points over 65,536 combinations of carriers and graphs, including an optional nonpair. All clauses matched. Among relations, 13,082 cases satisfied the field bound without the product bound. This finite check grants no proof status.

Local evidence at `/tmp/relset-laws.DBEmubuR/raw.tar.gz` includes the four packages, commands, streams, 42 indexed reference spans, `raw/results.tsv`, the T8 stop record and separate independent review. Original excerpts remain under `reference-GPL` outside the library.
