# XTUPLE_0 · Tracking changes in the second projection

29 December 2026 JST · MML parent `24da83abaf92b22a16bd14983f0886523492ee3c`

**[T30](../doc/design/first100/items-01-25.tsv#L369) passed bounded comparison after one proof correction.** No ordinary or formal acceptance, certificate, item or article credit, axiom or pin change.

## What changes when pairs change

For any sets X and Y, **proj₂(X) △ proj₂(Y) ⊆ proj₂(X △ Y)**. A value gained or lost from the second projection must occur as the second coordinate of a changed pair. The converse can fail. For distinct a and b, let X = {⟨a,y⟩} and Y = {⟨b,y⟩}. Both projections equal {y}, yet both pairs changed. The left side is empty and the right side is {y}.

The [native statement](../mathematics/set_theory/relations/second_projection_difference.miz#L13-L16) expands [inclusion](../doc/design/first100/items-01-25.tsv#L8) at an arbitrary object y. By [XBOOLE_0 D3, D5 and D6](../doc/design/first100/items-01-25.tsv#L20-L23), membership in a symmetric difference means disagreement of the two membership tests. [XTUPLE_0 D13](../doc/design/first100/items-01-25.tsv#L333) expands the right side to existence of an object x with that disagreement at ⟨x,y⟩. Nonpairs contribute nothing. Neither input needs to be a relation or inhabited.

[The proof](../mathematics/set_theory/relations/second_projection_difference.miz#L20-L73) keeps y fixed. Take a source x from whichever projection contains y. If the pair belonged to both inputs, x would witness both projection memberships, contradicting disagreement. Thus the same pair witnesses the conclusion. The guard x ∈ {x,x} admits every object. The private predicate abbreviates exactly the existential conclusion and is unfolded at the end.

## Dependencies and overlap

The only import is [Base relations at 5686bd57](https://github.com/aabaa/mizar-evo-base/blob/5686bd5733c05520f8a81a61c43126ba437923dc/foundation/src/relations.miz#L8-L31). Pairing and extensionality give the unordered pair and hence the [Kuratowski pair](../doc/design/first100/items-01-25.tsv#L13). For any set R, ⟨x,y⟩ ∈ R places {x,y} in ⋃R and y in ⋃⋃R. Separating that bound by the incoming pair test gives `graph_range(R)`, unique by extensionality. The [Base record](https://github.com/aabaa/mizar-evo-base/blob/5686bd5733c05520f8a81a61c43126ba437923dc/foundation/relations.json) traces separation to the inherited basis. Declaration admission remains pending. No comparison theorem, including [#47](mcart_1_t68_t79.md), T27 or T29, serves as a premise.

The screen covered 152 live theorem abstracts in MCART_1, DOMAIN_1 and XTUPLE_0, 296 prior headers and 135 reports and screening records. All prior stops stayed closed.

* T68/T79 split one nested product member. [RELSET_1 T4 and stopped T8](relset_1_t4_t8.md) bound one graph or its field. T30 compares two arbitrary sets and preserves a specified target through a change.
* Base [#25](https://github.com/aabaa/mizar-evo-base/pull/25) constructs a bounded symmetric difference. [#29](https://github.com/aabaa/mizar-evo-base/pull/29) tests whether some edge survives deletion. An absent edge at one source allows another source to reach y. T30 starts with absence at every source on one side. [FUNCT_1 T64](../mathematics/set_theory/functions/image_difference.miz) uses one injection, whereas distinct pairs can project to the same value here.
* Projection monotonicity and the intersection bound transfer existing memberships. Neither detects disagreement. The two orientations of the difference argument and the one-sided T29 were left out as separate results.

## Comparison and audit

[Locked MML 5.106.1517](../provenance/mml-source.lock.json), [article 6](../doc/design/first100/articles.tsv#L7), *Kuratowski Pairs. Tuples and Projections*, Grzegorz Bancerek, Artur Korniłowicz and Andrzej Trybulec, © Association of Mizar Users. Source statement 732–733, full item 732–739, abstract 327–328. The statement matched the numbered abstract.

| Attempt | Exit | Wall seconds | Native source SHA-256 |
| --- | --- | --- | --- |
| 01 | 1 | 0.17 | `bdd81b2d85d83873d2348033eacdc53e338e639c3519811afd6cf71f759409d3` |
| 02 | 0 | 0.17 | `ee5f311bbf0dd6df2808e2e765fd4a0710ced2388903789821ff1c095ba24cd3` |

Attempt 01 returned `kernel.theorem.unproved` without locating a step. Attempt 02 shared the witness argument and used the private abbreviation to combine the cases. The public statement stayed byte-identical. No replay.

Comparator `b909a5faba5cb31877c17e0d6f6359db3972eb55`, Base `5686bd5733c05520f8a81a61c43126ba437923dc`. Two sequential isolated `cargo-mizar mizar verify --locked --offline --message-format json` invocations on CPU 6 with fresh targets, one job, 55 CPU seconds, 59 wall seconds and 2 GiB address space each. Peak RSS was 35,648 KiB. Both stderr streams were empty. No solver or full run.

A separate offline audit checked the archive spans, screen inputs, dependency bytes, commands, streams and retained source. A finite check compared the parsed header with direct set operations. It covered all 65,536 choices of X and Y from a universe of six ordered pairs and two nonpairs. An independent bit model confirmed 28,672 differing target memberships and 57,792 strict inclusions. These diagnostics grant no proof credit.

Local evidence at `/tmp/product-transport.vmSvT6dG/raw.tar.gz` includes both packages, the proof diff, raw streams, screen, 35 indexed reference spans and audit scripts. GPL reference material remains outside the library.
