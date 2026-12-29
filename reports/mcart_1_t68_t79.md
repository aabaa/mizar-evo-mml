# MCART_1 · Extracting coordinates from product members

29 December 2026 JST · MML parent `a5e739ff39f8bfca4069d615f1d72f05ab0dfc5a`

**T68 and T79 passed bounded comparison on their first attempts.** No admission, certificate, item or article credit, or pin change.

## Statements and proofs

The [reserves](../doc/design/first100/items-01-25.tsv#L1711) allow arbitrary sets as factors and arbitrary objects as members and coordinates. A consumer can recover typed witnesses from a membership test without knowing the shape of the input in advance.

* [T68](../doc/design/first100/items-01-25.tsv#L1779) takes p ∈ (A × B) × C. Split p as ⟨q,c⟩ with q ∈ A × B and c ∈ C. Split q as ⟨a,b⟩ with a ∈ A and b ∈ B. Substitution gives p = ⟨⟨a,b⟩,c⟩. [Return a, b, c](../mathematics/set_theory/products/triple_coordinates.miz#L31-L50) with all three memberships.
* [T79](../doc/design/first100/items-01-25.tsv#L1790) takes p ∈ ((A × B) × C) × D. Write p = ⟨r,d⟩ with r ∈ (A × B) × C and d ∈ D. Then r = ⟨q,c⟩ with q ∈ A × B and c ∈ C. Finally q = ⟨a,b⟩ with a ∈ A and b ∈ B. Substituting both equations gives p = ⟨⟨⟨a,b⟩,c⟩,d⟩. [Return a, b, c, d](../mathematics/set_theory/products/quadruple_coordinates.miz#L45-L69). The source uses Th54 (T68). This proof repeats the binary splits independently.

If any factor is empty, the required input membership is impossible. No nonemptiness or uniqueness assumption is needed. Left nesting follows [ZFMISC_1 D3–4](../doc/design/first100/items-01-25.tsv#L415-L416) for products and [XTUPLE_0 D4](../doc/design/first100/items-01-25.tsv#L300) and [D8](../doc/design/first100/items-01-25.tsv#L314) for tuples.

## Fixed dependencies and overlap

Both files import only [Base relations](https://github.com/aabaa/mizar-evo-base/blob/5686bd5733c05520f8a81a61c43126ba437923dc/foundation/src/relations.miz#L8-L25). Each split uses `CartesianProductDef`, whose membership condition agrees with [ZFMISC_1 D2](../doc/design/first100/items-01-25.tsv#L414). The [owner packet](https://github.com/aabaa/mizar-evo-base/blob/5686bd5733c05520f8a81a61c43126ba437923dc/foundation/relations.json) records an original supporting definition pending admission. Pairing and extensionality give the unordered pair. Repeating the first argument gives the singleton in [TARSKI D5](../doc/design/first100/items-01-25.tsv#L13). Ordered pairs are sets usable as objects. Replacement forms each row of pairs, then its family over the first factor. Union collects the rows and extensionality gives uniqueness. No comparison theorem serves as a premise.

The screen covered 152 live theorem abstracts across MCART_1, DOMAIN_1 and XTUPLE_0, 294 distinct prior headers and 126 reports and screening records.

* Binary product membership tests a supplied pair. ZFMISC_1 T84 and BoundedCoordinates can expose one pair from a product bound. Even with A × B as the first factor, the result still contains q. The additional splits and reconstruction recover every coordinate of the same p. We excluded the corresponding typed DOMAIN_1 variants, singleton products, factor recovery, product inclusion and intersection, including the T115 stop.
* [RELSET_1 T4](relset_1_t4_t8.md) derives a product bound on a whole relation from projection bounds. Stopped T8 bounds its field by a union. Neither produces the nested witnesses. The square restrictions, ordinal sequences, descent and enumeration results require different hypotheses and conclusions. All previous stops stayed closed.

## Comparison record

[Locked MML 5.106.1517](../provenance/mml-source.lock.json), [article 21](../doc/design/first100/articles.tsv#L22), *Tuples, Projections and Cartesian Products*, Andrzej Trybulec, © Association of Mizar Users. Both statements matched the numbered abstracts. Lines are inclusive.

| Item | Statement / full item / abstract | Exit | Wall seconds | Source SHA-256 |
| --- | --- | --- | --- | --- |
| T68 | 940–942 / 940–955 / 333–335 | 0 | 0.16 | `43261ac6d58d6ce55a4b30ea17b230a5cd97719d2e6044fe608e4c3acc70bfe1` |
| T79 | 1126–1128 / 1126–1141 / 406–408 | 0 | 0.19 | `a66c46c256f9c3e418069126d0c3371c3ed0f89fc41dde374cd85d3681cb0895` |

Comparator `b909a5faba5cb31877c17e0d6f6359db3972eb55`, Base `5686bd5733c05520f8a81a61c43126ba437923dc`. Two sequential isolated `cargo-mizar mizar verify --locked --offline --message-format json` runs on CPU 6 with fresh targets, one job, 55 CPU seconds, 59 wall seconds and 2 GiB address space each. Peak RSS was 35,452 KiB. Both stderr streams were empty.

A separate parser compared the frozen formulas with explicit tuples over all subsets of two points, including nonmembers and alternative bracketings. Membership and witness sets matched in 1,216 triple and 8,960 quadruple cases. This finite diagnostic grants no proof status.

Local evidence at `/tmp/cartesian.YFcuan3J/raw.tar.gz` includes the packages, commands, streams, offline audit, independent review, screen and 32 indexed source spans. GPL reference material stays outside the library.
