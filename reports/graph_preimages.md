# Draft · Preimages of images and graph inclusions

Five originals passed separate first comparisons on 1 January 2027 JST.
The two FUNCT_1 statements use **arbitrary relations**. A row can have
several outputs, and a preimage needs only one of them. This distinction
determines the direction of the intersection law below.

| Fixed row | Source / abstract lines | Native proof | Indexed references | Exit | Wall time |
| --- | --- | --- | --- | ---: | ---: |
| [FUNCT_1 T76](../doc/design/first100/items-01-25.tsv#L1158) | 2034–2046 / 407–408 | [Covered inputs](../mathematics/set_theory/relations/covered_image_preimage.miz) | XTUPLE_0 D12, RELAT_1 D13/D14 | 0 | 0.13 s |
| [FUNCT_1 T81](../doc/design/first100/items-01-25.tsv#L1163) | 2116–2130 / 422–423 | [Keep a target test](../mathematics/set_theory/relations/preimage_image_intersection.miz) | XBOOLE_0 D4, RELAT_1 D14/D13 | 0 | 0.14 s |
| [RELAT_1 T141](../doc/design/first100/items-01-25.tsv#L979) | 2294–2308 / 691–692 | [Separate two target tests](../mathematics/set_theory/relations/preimage_intersection_inclusion.miz) | XBOOLE_0 D4, D14 | 0 | 0.14 s |
| [RELAT_1 T144](../doc/design/first100/items-01-25.tsv#L982) | 2336–2345 / 700–701 | [Enlarge the graph](../mathematics/set_theory/relations/preimage_graph_inclusion.miz) | D14 | 0 | 0.16 s |
| [RELAT_1 T145](../doc/design/first100/items-01-25.tsv#L983) | 2347–2353 / 703–704 | [Enlarge graph and target](../mathematics/set_theory/relations/preimage_joint_inclusion.miz) | T143, T144 | 0 | 0.17 s |

## Mathematical correspondence

[FUNCT_1 A26 and A53](../doc/design/first100/items-01-25.tsv#L1056)
and [RELAT_1 A26, D1, A41 and A44](../doc/design/first100/items-01-25.tsv#L797)
give arbitrary sets X and Y and relations P and R. Each relation guard
requires every member to be an ordered pair of objects. All coordinates
are objects. There is no carrier bound, totality, single-valuedness or
inhabitedness assumption.

Write R(x,y) for membership of the ordered pair. By
[XTUPLE_0 D12](../doc/design/first100/items-01-25.tsv#L332) and
[RELAT_1 A105](../doc/design/first100/items-01-25.tsv#L813), x lies in
the domain when some R(x,y) holds. Write I(R,X) for the
[image](../doc/design/first100/items-01-25.tsv#L946) of X and B(R,Y) for
the [preimage](../doc/design/first100/items-01-25.tsv#L968) of Y.
The former collects outputs of edges starting in X. The latter collects
inputs of edges ending in Y. Neither requires an inverse function.

The proofs expand [inclusion](../doc/design/first100/items-01-25.tsv#L8)
at every object and [intersection](../doc/design/first100/items-01-25.tsv#L21)
as two membership tests. An existential edge in an antecedent becomes
an arbitrary edge satisfying its conditions. This uses
(∃y H(y)) ⇒ K iff ∀y (H(y) ⇒ K) when y is absent from K.
All output witnesses remain existential.

- **T76** gives X ⊆ B(R,I(R,X)) provided X ⊆ dom R. For each x in X,
  coverage supplies an edge. Its target witnesses the outer preimage
  and x witnesses the inner image. The direct theorem check discharges
  both existentials from that edge without a named lemma. With R empty
  and X inhabited the conclusion fails, so coverage matters.
- **T81** gives X ∩ B(R,Y) ⊆ B(R,I(R,X) ∩ Y). There is no coverage
  hypothesis. Start with a successful edge into Y. Its source already
  belongs to X, so its target also belongs to I(R,X).
- **T141** gives B(R,X ∩ Y) ⊆ B(R,X) ∩ B(R,Y). Use the common target
  twice. Applied to T81, this separates the image test from the Y test.
  Reversing T141 fails when one row hits two disjoint singleton targets.
- **T144** gives B(P,Y) ⊆ B(R,Y) for P ⊆ R. Transfer the edge and keep
  the target. **T145** gives B(P,X) ⊆ B(R,Y) for P ⊆ R and X ⊆ Y.
  Transfer both facts about the same witness. Its indexed argument
  combines T144 with [T143](../doc/design/first100/items-01-25.tsv#L981).
  The standalone proof uses the two inclusions directly. Setting X = Y
  recovers T144. In particular T145 can transport T81's conclusion
  to a larger graph and a larger target set.

## Selection and limits

The offline comparison covered 568 distinct native headers and 713 other
records from available histories, local drafts and stored results. These
include all 561 headers and 707 records of the preceding screen.
The earlier bounded preimage operations already cover target monotonicity
on a fixed graph, so T143 was left out. T144 and T145 vary the graph.
The earlier functionality criterion for preservation of intersections
concerns equality for every target pair. T141 remains valid on rows that
violate that equality. FUNCT_1 T70 moves a source test through a preimage.
T90 extends paths across two graphs. Neither supplies the one-graph image
witness in T76 or T81. The stopped EQREL_1 T46 and withheld FUNCT_1 T113
test a bound on every output. T81 allows other outputs outside Y.

The injectivity candidates remained unrun. In particular PARTFUN1 T37
uses the excluded target restriction through its D1. All prior exclusions
stand, including the saved set, tuple, relation and subset groups,
XBOOLE_1 T67/T68, MCART_1 T34/T54, RELSET_1 T18/T19/T5/T6,
RELAT_1 T29/T34, D12 and T84–T90, A124, FUNCT_1 T110, BINOP_1 T19,
inverses, families, unions and differences.

## Evidence

[MML #3](https://github.com/aabaa/mizar-evo-mml/issues/3#issuecomment-8269080920)
and [processor #30](https://github.com/aabaa/mizar-evo/issues/30#issuecomment-8269103864)
govern this local Draft on `6d00c7bc19892fb449888031d4f12c8abbd1de57`.
Checked the [release lock](../provenance/mml-source.lock.json), first 100
names in order, [ranks 13 and 14](../doc/design/first100/articles.tsv#L14),
both members for each article, declaration spans and complete clauses
against the numbered abstracts. Mizar 8.1.15 / MML 5.106.1517.
RELAT_1 is by Edmund Woronowicz and FUNCT_1 by Czesław Byliński.

| Input | SHA-256 |
| --- | --- |
| archive.tar | `2ca6aa03a8a19aa1d96e4d80c15e32b59bd789c9aff7b0ca9168834c468e8637` |
| mizshare.tar.gz | `53873cb4336200642f1927f8c2bb4a5307ad015ea95e1940f89af639ef272622` |
| ./mml/funct_1.miz | `9a61e41d3f4b33e56a1f0195448bb9826f75552e0289cc2dee79dc766150c222` |
| ./abstr/funct_1.abs | `e93d23617ff57589741d06a839e2560287ed5623d594666635c36a629d54f865` |
| ./mml/relat_1.miz | `bb589ca43c0846d48e7184960168b4fad73863f3eed2c599eaca682144a4c951` |
| ./abstr/relat_1.abs | `f3529cc88d24b7fb6024d4e4a03a1a64acc44c5a6004bdc6afc30c96a32216c3` |
| Base relations | `2ccec4aa046dedb0b3b47b67d0a38837c4a8694687466b7fef136a72fc0031ae` |
| Base subset | `5981a51bd130df2239ca66040e84593e65c5db8c806b26c44700c142f78c1f27` |
| Prebuilt dev1 cargo-mizar | `d4f752059d3ae98b2dff32e336921e0898db7e2ed8a49cb0fcd8860c8b4df03d` |

Base `26a2ba810460922ecd94ccf0ed925c7df26ff093` supplies ordered pairs,
intersection and, only in T144/T145, inclusion. Each package has one
native theorem. No definitions or sibling imports.

For the [six-atom bound](https://github.com/aabaa/mizar-evo/blob/b909a5faba5cb31877c17e0d6f6359db3972eb55/crates/mizar-kernel/src/checker.rs#L4963-L5009),
quantified subformulas count as individual atoms. T76 starts with two
universal facts, membership and an existential. Specialization replaces
coverage by the outgoing edge after witness elimination. T81 uses three
memberships and at most two copies of an existential. T141 expands to
three memberships and closes the split with at most four existential
atoms. T144/T145 specialize one inclusion at a time and combine at most
four memberships. Closing each explicit proof uses at most two relation
guards and two copies of the result universal. These are static bounds.

The fixed processor `b909a5faba5cb31877c17e0d6f6359db3972eb55` ran
`cargo-mizar mizar verify --locked --offline --message-format json`
once per file after separate locked offline metadata checks. Fresh home,
Cargo, target and temporary directories, one job on CPU 4, 55 CPU seconds,
59 wall seconds and 2 GiB address space per invocation. Each verification
emitted one success record with empty stderr. No build, solver, network,
retry or prior comparison replay.

The local bundle `../graph-preimage-evidence.tar.gz` has SHA-256
`1ed73c4b27afb42bb6d9906421a60e1c000e887910277c01569381682b4a914d`.
It preserves the screen, source checks, frozen files and single-run logs.
Stored inputs match the delivered proofs byte for byte. Supplementary
two-point checks compared guards and conclusions on 5,696 assignments.
Independent review remains pending. No formal admission, article credit,
pin, signature, Kernel or TCB change.
