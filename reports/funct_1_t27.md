# FUNCT_1 T27 · Cancellation detects injectivity

29 December 2026 JST · MML #48 `01647b022f826439ea8a707981ed2651704a33df`

**[InjectiveCancellation](../mathematics/set_theory/functions/injective_cancellation.miz#L90-L113) passed bounded comparison after one proof correction.** No formal admission, certificate, item or article credit, axiom or pin change.

## What the test detects

A function F is injective iff for every pair of functions G and H with the same domain and both ranges contained in dom F, equality F ∘ G = F ∘ H implies G = H.

For a listing F, this asks whether the values read at two selections of indices determine the selections themselves. For instance, if two different indices a and b both list w, the maps w ↦ a and w ↦ b give the same loop w ↦ w after composition. Their disagreement witnesses failure of cancellation. The [reverse implication](../mathematics/set_theory/functions/injective_cancellation.miz#L280-L664) builds those two maps by pairing, including the case where a or b equals w. Conversely, [follow any G-edge](../mathematics/set_theory/functions/injective_cancellation.miz#L116-L277) through F. The matching H-path ends at the same value, so injectivity identifies the intermediate indices. Interchange G and H to recover all edges. This direction uses both range bounds. Without them, distinct maps into two missing inputs of F can have identical empty composites.

## Correspondence and dependency screen

[Locked MML 5.106.1517](../provenance/mml-source.lock.json), Czesław Byliński, *Functions and Their Basic Properties*, © Association of Mizar Users. [T27](../doc/design/first100/items-01-25.tsv#L1098) at 853–855 matches abstract 194–196. Full item 853–920, bytes [20171,22035), SHA-256 `8abdda95f0dec61849dedada5110db72091b36071779c010a302e086f31f9735`.

* The [reserves and function definition](../doc/design/first100/items-01-25.tsv#L1056-L1064) require a [relation](../doc/design/first100/items-01-25.tsv#L798-L800) with unique outputs. Each graph has both clauses. Coordinates and members range over objects. On defined inputs the edge gives the unique value, so [D4](../doc/design/first100/items-01-25.tsv#L1094) is exactly uniqueness of the source at a shared output.
* [Projections](../doc/design/first100/items-01-25.tsv#L332-L333) turn each range bound into existence of a following edge and domain equality into agreement on occupied rows. [RELAT_1 composition](../doc/design/first100/items-01-25.tsv#L835-L836) and [function notation](../doc/design/first100/items-01-25.tsv#L1077) place G or H first. [Relation equality](../doc/design/first100/items-01-25.tsv#L804) compares all pairs. The two composites are compared by existence of paths with the same endpoints. No supplied composites or totality assumptions enter the statement.
* Only the unchanged [Base pair declarations](https://github.com/aabaa/mizar-evo-base/blob/5686bd5733c05520f8a81a61c43126ba437923dc/foundation/src/relations.miz#L8-L18) are used. Pairing and extensionality give unordered pairs and the Kuratowski encoding. Membership in {x,x} imposes no condition on x. All predicates are private abbreviations. Declaration admission remains pending.

The screen covered 366 numbered theorem abstracts across FUNCT_1/2, FINSET_1 and FINSEQ_1, 299 prior headers and 231 reports and screening records. [FINSEQ_1 T95](../doc/design/first100/items-78-100.tsv#L3614) needs the chosen canFS and a one-based Seg of cardinal length. [Base #54](https://github.com/aabaa/mizar-evo-base/pull/54) reverses a supplied zero-based listing. Its comparison supplies no premise here. T27 applies to arbitrary functions and constructs no inverse.

[The stabilizer law T28](funct_1_identity_composites.md) fixes one comparator to identity on the whole domain. T27 permits unrelated source sets and many-to-one selections. [T26](funct_1_injective_factors.md) needs the composite itself to be injective, which fails for a constant selection on two points. Base surjection cancellation removes a common first map. Transposing to use it would already require F's converse to be functional. The [T74 exclusion](funct_1_t70.md) concerns the singleton-fiber criterion. Here the singletons are chosen input graphs. Neither their range equality nor a general constant composite is requested. RELAT_1 T163 compares composite domains with a common first relation. It does not recover the incoming maps. All earlier exclusions, including PARTFUN1 and RELSET_1 stops, remain closed.

## Comparison evidence

Comparator `b909a5faba5cb31877c17e0d6f6359db3972eb55`, Base `5686bd5733c05520f8a81a61c43126ba437923dc`. Two fresh isolated packages ran sequentially with `cargo-mizar mizar verify --locked --offline --message-format json`, CPU 5, one job, 55 CPU seconds, 59 wall seconds and 2 GiB address space each. Both stderr streams were empty. No solver, full gate or replay.

| Attempt | Exit | Wall seconds | Native source SHA-256 |
| --- | --- | --- | --- |
| 01 | 1 | 0.55 | `50a65e2a446d17c6a4b1dec3dd67905831edfbeb12a3e206d688c998957bf8c6` |
| 02 | 0 | 0.59 | `f1723e34791cd24abc353ad57638aded08cad093c401b8e24b95eb5f605a5cb3` |

The first diagnostic, `kernel.theorem.unproved`, identified no step. Some inferences exceeded the [six-atom Boolean check](https://github.com/aabaa/mizar-evo/blob/b909a5faba5cb31877c17e0d6f6359db3972eb55/crates/mizar-kernel/src/checker.rs#L4992-L5001). The correction split those premises and delayed expanding singleton membership until the coordinates were fixed. The statement stayed byte-identical. The run does not isolate the effect of either change.

A separate read-only review checked the original, scope, dependency boundary, both runs and retained bytes. It found no discrepancies. An offline parser compared every guard and the conclusion against tables on two points for 9,216 triples, including candidates with nonpair members. A second check covered all 262,144 triples of partial maps on three points. Each of the 30 noninjective functions had a one-edge witness pair. These finite checks are diagnostics only.

Local evidence at `/tmp/mml48.DlTnfRTq/raw.tar.gz` preserves both packages, streams, commands, source spans, screening and audit records. GPL reference material stays outside the library.
