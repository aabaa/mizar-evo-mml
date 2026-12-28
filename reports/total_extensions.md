# Total extensions of a partial map

29 December 2026 JST · MML parent `933fa6e2d890b038467c68a05e01bdbafb68b0a2`

**Two originals passed isolated comparison after one correction each.** No admission, certificate, pin change or coverage credit.

## What the extension class tells us

[PARTFUN1 T72](../mathematics/set_theory/functions/sole_total_extension.miz#L53-L68) says that a partial map F from X to Y is total iff its class of total extensions is **{F}**. Uniqueness alone would give the wrong test. On a one-point source and one-point target the empty map has exactly one completion, which differs from the empty map.

Every member of either side is a partial map on these carriers. The comparison tests every such H, including nontotal candidates. Both graphs consist of pairs, so equality tests every edge in both directions. If F is total, a compatible total H has the same output in each row. Conversely, equality with F transfers coverage and gives agreement by right uniqueness. For the reverse implication of T72, [test H = F](../mathematics/set_theory/functions/sole_total_extension.miz#L300-L327). Membership forces F to be total without assuming a completion exists.

[FUNCT_2 T84](../mathematics/set_theory/functions/empty_graph_extensions.miz#L63-L77) identifies the extensions of the empty graph restricted to X and Y with **Funcs(X,Y)**. Both classes contain only sets. The comparison tests arbitrary H, including sets with nonpair members. A typed total graph has domain X and range contained in Y. Conversely, each edge witnesses membership in both projections. The empty cut has no edge that can conflict with H. When X is nonempty and Y empty there are no completions. When X is empty the empty graph is the only one.

## Correspondence and exclusions

The [partial map type](../doc/design/first100/items-01-25.tsv#L1603) uses PARTFUN1 line 149 and RELSET_1 line 38. Pair shape and the two coordinate bounds express inclusion in X × Y. Thus [totality](../doc/design/first100/items-01-25.tsv#L1646) requires coverage of X. [Agreement](../doc/design/first100/items-01-25.tsv#L1662) compares outputs of edges at a common input, exactly the overlap test for single-valued graphs. The [extension definition](../doc/design/first100/items-01-25.tsv#L1681) and [Funcs definition](../doc/design/first100/items-01-25.tsv#L1866) take H itself as witness. The [empty cut](../doc/design/first100/items-01-25.tsv#L1627) retains both coordinate tests from RELAT_1 D11 and D12. Neither proof constructs an arbitrary graph or family. Both import only `base.relations` and cite only definitions and local steps.

The screen matched 357 live theorem numbers across GRFUNC_1, FUNCT_1, FUNCT_2 and PARTFUN1 against the fixed inventory. It included 272 distinct prior header texts, 104 hashed reports and screens, and a separate concurrent row-class plan. FUNCT_1 D2/T1 was already stopped. Subgraph recovery, agreement on covered rows, compatible union and the previous inverse, image and singleton-range branches stayed closed.

The uniqueness step in T72 overlaps [FUNCT_1 T95](function_agreement.md) on X. T95 assumes coverage of both graphs and does not test whether F belongs to its own extension class. PARTFUN1 T67 transfers compatibility through a third total map. FUNCT_2 T88 orders extension classes under inclusion. At the empty lower graph it bounds the other classes, without identifying the upper class by its domain and range. T84 tests all candidates independently of F. No prior theorem was invoked.

## Evidence

[Locked MML 5.106.1517](../provenance/mml-source.lock.json), Czesław Byliński, *Partial Functions* and *Functions from a Set to a Set*, © Association of Mizar Users. Line ranges are inclusive. Each first attempt exited 1 with `kernel.theorem.unproved` and no step location. Each correction exited 0 with JSON success. Headers stayed byte-identical and all stderr streams were empty.

| Original | Statement / item / abstract | Wall seconds | Passing input SHA-256 |
| --- | --- | --- | --- |
| [PARTFUN1 T72](../doc/design/first100/items-01-25.tsv#L1686) | 1409–1410 / 1409–1435 / 392–393 | 0.30 → 0.33 | `4750504b36a9a42f79bc20746ce04dee8fa3c0eb9a0f7dd1863cd4ad2ec22c6b` |
| [FUNCT_2 T84](../doc/design/first100/items-01-25.tsv#L1964) | 1438–1439 / 1438–1467 / 535–536 | 0.25 → 0.28 | `5387877bb35cb0536c5cc968f3a18192c04419502037d056f6920334a3564eb9` |

T72 separated definedness and extension membership and gave explicit output witnesses. T84 separated the two membership tests and the projection and empty-edge steps. Comparator `b909a5faba5cb31877c17e0d6f6359db3972eb55`, Base `5686bd5733c05520f8a81a61c43126ba437923dc`. Sequential `cargo-mizar mizar verify --locked --offline --message-format json` with fresh targets, CPU 6, one job, 55 CPU seconds, 59 wall seconds and 2 GiB address space per attempt. Peak RSS 35,640 KiB.

An independent read-only reviewer checked the frozen statements, exclusions, raw runs and library copies. A separate parser checked the header clauses on three points over 65,536 carrier and candidate combinations, including a possible nonpair, and 8,296 partial-map pairs. Of 406 partial maps counted with carriers, 57 had a unique completion while nontotal. These bounded checks confer no proof status.

Local handoff `/tmp/graph-laws.B1ZvXhJ7/raw.tar.gz` includes all four packages and streams, the screen, 45 indexed reference spans, `raw/results.tsv` and `raw/independent-review.txt`. Original excerpts remain in `reference-GPL` outside the library.
