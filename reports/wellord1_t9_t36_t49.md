# WELLORD1 · Predecessor segments and isomorphisms

29 December 2026 JST · MML parent `bf350e2426041e44101ec1be5fe83d0c484fbb26`

**T9 passed. T36 and T49 stopped.** Only [SegmentField](../mathematics/set_theory/orders/segment_field.miz) enters the library. No new axiom, pin, admission, certificate, item or article credit.

## Statements and dependencies

[T9](../doc/design/first100/items-01-25.tsv#L1475) puts every strict predecessor of a in the field of R. Expand the [segment](../doc/design/first100/items-01-25.tsv#L1459) as the [inverse image](../doc/design/first100/items-01-25.tsv#L968) of the singleton via [Coim](../doc/design/first100/items-01-25.tsv#L1008), excluding a. The target of the witnessing edge equals a. Taking a in the first projection proves membership in the [union of the projections](../doc/design/first100/items-01-25.tsv#L823). For a single edge x → a with x distinct from a, x lies outside the range. No well-order, supplied domain or cut is required.

[T36](../doc/design/first100/items-01-25.tsv#L1505) transports an edge with distinct endpoints through an isomorphism. [T49](../doc/design/first100/items-01-25.tsv#L1520) asks for a target field point whose strict predecessors are exactly the image of the source segment. The target witness stays existential. The proof tries the image of a. Reflection and range coverage matter for the reverse inclusion. For instance, map the single loop at a to a loop at b and add both edges between b and a new target point v. The map preserves and reflects edges on its domain. The source segment is empty, but both target points have a strict predecessor. [T50](../doc/design/first100/items-01-25.tsv#L1521) uses T9 and T49 together. It remains outside this comparison.

Each graph satisfies [Relation](../doc/design/first100/items-01-25.tsv#L798). The two map headers include [single-valuedness](../doc/design/first100/items-01-25.tsv#L1057), both exact field equalities and [injectivity](../doc/design/first100/items-01-25.tsv#L1094). The graph form of [D7](../doc/design/first100/items-01-25.tsv#L1504) tests edge equivalence on every pair of F-values. This suffices because a source edge puts both endpoints in the field and hence in dom F. Conversely any two F-inputs already belong to that field. On this domain, a graph pair supplies the [function value](../doc/design/first100/items-01-25.tsv#L1064) and entails the domain test in [image membership](../doc/design/first100/items-01-25.tsv#L1139). Equality of images is pointwise over objects. No image set is constructed.

The screen covered 268 distinct header texts and 100 hashed reports and screening notes. It included [T14, ORDERS_1 T41 and the two closed extrema branches](wellord1_t14_orders_1_t41.md). T14 compares two segments across a cut. T41 reverses a graph on a fixed carrier. Neither handles transport between fields. All previous holds and stops stand, including T12 and its equivalent T13. Every input imports only `base.relations`. No earlier comparison is invoked as a theorem.

## Raw results

[Locked MML 5.106.1517](../provenance/mml-source.lock.json), WELLORD1 by Grzegorz Bancerek, © Association of Mizar Users. Inclusive spans give the statement, full item and abstract. P means exit 0 with JSON success. S and U mean exit 1 with `subset.source.unsupported_or_inconsistent` and `kernel.theorem.unproved` respectively. Elapsed times are wall seconds.

| Item | Spans | Runs in order | Last source SHA-256 |
| --- | --- | --- | --- |
| T9 | 275–276 / 275–282 / 104–105 | P 0.15 | `0cb9d3b70578b59cfbd4acdd286cbaecbe2abd179528d512001e17d61bfc9bf9` |
| T36 | 878–880 / 878–892 / 211–213 | S 0.19 → S 0.20 · STOP | `7b7a124bbe27b87720fd01711c7d0d9a2177ba64262aa1407fbfd087b1af361a` |
| T49 | 1378–1380 / 1378–1426 / 279–281 | S 0.22 → U 0.25 → U 0.29 · STOP | `c4e50dae63bd8e5b7013252f0ae8bf0559839f6a327bd7599bd7f30f588e3598` |

T36 moved the point binders before the local deductions and isolated a common value. T49 separated the clauses into private predicates and supplied the target and preimage witnesses, then specialized the edge and equality tests and supplied both singleton witnesses. Neither diagnostic localized a failure. Headers stayed byte-identical within each series. Both branches are closed.

Comparator `b909a5faba5cb31877c17e0d6f6359db3972eb55`, Base `5686bd5733c05520f8a81a61c43126ba437923dc`. Six sequential `cargo-mizar mizar verify --locked --offline --message-format json` calls on CPU 5, one job with fresh isolated targets, 55 CPU seconds, 59 wall seconds and 2 GiB address space per call. Peak RSS 35,640 KiB. All stderr streams were empty.

A separate parser evaluated the frozen statements on binary graphs. Among 1,048,576 triples of a four-point graph, endpoint and candidate predecessor, 393,216 were strict predecessor cases. Replacing the field by the range lost 24,576 cases. Of 134,217,728 three-point graph triples, 3,058 satisfied D7 and the graph hypotheses. They gave 9,216 strict edges and 8,919 field endpoints. No counterexample occurred. Omitting range equality produced 5,436 failing triples for T49. These finite checks give no proof status.

Local evidence in `/tmp/order-cut.wEBzS9OY/raw.tar.gz` includes all attempts, commands, streams, timings, hashes, screen, audit scripts and 42 separately labeled GPL reference spans.
