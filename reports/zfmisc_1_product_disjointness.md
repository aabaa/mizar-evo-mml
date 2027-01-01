# Draft · Disjoint products and labelled slices

ZFMISC_1 T104 and T108 passed separate first comparisons on 1 January
2027 JST. This is local Draft evidence under [MML #3](https://github.com/aabaa/mizar-evo-mml/issues/3#issuecomment-8269080920)
and [processor #30](https://github.com/aabaa/mizar-evo/issues/30#issuecomment-8269103864).
Independent owner review remains open. No formal acceptance, article credit,
signature, pin, constructor, axiom or downstream import approval follows.

## What the two proofs establish

| Original and index | Source / abstract lines | Native statement |
| --- | --- | --- |
| [T104](../doc/design/first100/items-01-25.tsv#L536), local Th103 | 1623–1633 / 419–420 | [ProductDisjointness](../mathematics/set_theory/products/product_disjointness.miz) separates A × B from C × D if A and C are disjoint **or** B and D are disjoint. |
| [T108](../doc/design/first100/items-01-25.tsv#L540) | 1654–1660 / 431–432 | [DisjointSlices](../mathematics/set_theory/products/disjoint_slices.miz) takes distinct objects x, y. The rows {x} × X and {y} × Y are disjoint, **and** so are the columns X × {x} and Y × {y}. |

[A26](../doc/design/first100/items-01-25.tsv#L407) reserves arbitrary sets
and object coordinates. T104 uses A, B, C, D for X₁, Y₁, X₂, Y₂ respectively.
In T108 the free coordinates can coincide, even with a label. Neither
result requires a nonempty factor, a common carrier or a relation.

By [XBOOLE_0 D7](../doc/design/first100/items-01-25.tsv#L24),
[A94](../doc/design/first100/items-01-25.tsv#L28) and
[T3–4](../doc/design/first100/items-01-25.tsv#L38-L39), disjointness
excludes every common object. [ZFMISC_1 D2](../doc/design/first100/items-01-25.tsv#L414)
gives all members of the first product as pairs of its coordinates.
Thus checking each such pair against the second product is equivalent
to checking the entire intersection. The T104 proof tests membership
in C × D using both coordinates. Either factor exclusion rules it out.
An empty first product has no coordinates to test.

For T108, [TARSKI D1](../doc/design/first100/items-01-25.tsv#L6) fixes
the singleton coordinate by equality. For an arbitrary object p, membership
in the first row means p = (x,a) for some a in X. Exclusion from the second
means p differs from (y,b) for every b in Y. The column test reverses
the two positions. Pair injectivity would force x = y in either collision.
This tests both implications even for nonpairs and empty X or Y.
The two source conclusions follow mathematically from T104 and
[T11](../doc/design/first100/items-01-25.tsv#L430). The standalone T108
proof instead compares representatives directly, with no T104 dependency.

## Scope and dependencies

The offline screen covered the fixed parent, available Base and MML histories,
saved working files, comparison inputs and STOP records. It found 546 distinct
header strings and 688 other records, including failures and variants.
Neither exclusion occurred as an earlier result. In particular:

- T85, T100, T101 and T113 describe the coordinates or set of common pairs.
  T104 turns either of two exclusions into disjointness. The index cites
  T85 and XBOOLE_0 T4. Neither is imported.
- T28–30 enumerate small products or test a single pair. T105–106
  test one slice. T108 compares **two** slices in both orientations with
  arbitrary free factors. The common-row range law fixes a shared label.
- The XBOOLE_1 T68 hold (dual of stopped T67) and T69, T74, T75, T77
  remain excluded. T89, T90, T103, T115 and the previous family, union,
  difference, inverse, RELAT_1 T34, A124, FUNCT_1 T110 and BINOP_1 T19
  decisions remain unchanged.

Base comparison tree `ff3cb69b27cd76a24e68a6fc949460851dfbb008` at
`26a2ba810460922ecd94ccf0ed925c7df26ff093` supplied only the package
files and the three modules below. These modules also match the earlier
T29–30 dependency `2bca74b41cd0e6f9017772feb1d6c5017af3c67e` byte for byte.
Both proofs import relations for the existing [TARSKI D5](../doc/design/first100/items-01-25.tsv#L13)
pair representation. Only T104 imports product_membership
([T87](../doc/design/first100/items-01-25.tsv#L516)). Only T108 imports
ordered_pair_injectivity ([XTUPLE_0 T1](../doc/design/first100/items-01-25.tsv#L291)).
There is no new definition, shared private lemma or MML import.

The [six-atom limit](https://github.com/aabaa/mizar-evo/blob/b909a5faba5cb31877c17e0d6f6359db3972eb55/crates/mizar-kernel/src/checker.rs#L5460-L5496)
applies per Boolean inference. In T104 the explicit pair test has three
atoms. Before splitting the disjunction there are two universal alternatives,
the guarded test, two input memberships and one product membership. After
instantiation the two factor tests and the product test use five memberships
in total. In T108 the two coordinate equalities and two pair equalities
suffice for both comparisons. Each final implication opens one representative
and applies the rule to two memberships. These are static bounds.

## Identity and evidence

Parent `6d00c7bc19892fb449888031d4f12c8abbd1de57`. The original
[lock](../provenance/mml-source.lock.json), first 100 names in mml.lar,
[rank 9](../doc/design/first100/articles.tsv#L10), both complete members,
reservations and theorem clauses matched. Mizar 8.1.15 / MML 5.106.1517,
Czesław Byliński, *Some Basic Properties of Sets*. GPL reference material
remains outside this MIT checkout.

| Input | SHA-256 |
| --- | --- |
| Distribution | `2ca6aa03a8a19aa1d96e4d80c15e32b59bd789c9aff7b0ca9168834c468e8637` |
| mizshare.tar.gz | `53873cb4336200642f1927f8c2bb4a5307ad015ea95e1940f89af639ef272622` |
| ./mml/zfmisc_1.miz | `e43fd7c6d607240fd9abd952e2c64b9fec268c8fe7d3bcff7618e4ae7e1009c9` |
| ./abstr/zfmisc_1.abs | `d272adef2ef0c7d95363d00846f5ed0f61762ef8de8baa4b27cd1ecafd31ffca` |
| relations.miz | `2ccec4aa046dedb0b3b47b67d0a38837c4a8694687466b7fef136a72fc0031ae` |
| product_membership.miz | `31aef4ee96a405cee2be10d99914c330079deac2b609c5165b224af2be04f9f4` |
| ordered_pair_injectivity.miz | `ebc372ef465cbadce795c7270b739b3c8f7b6c18ac62708889241a8c670767dc` |
| Prebuilt cargo-mizar | `d4f752059d3ae98b2dff32e336921e0898db7e2ed8a49cb0fcd8860c8b4df03d` |

The prebuilt dev1 processor at `b909a5faba5cb31877c17e0d6f6359db3972eb55`
ran `cargo-mizar mizar verify --locked --offline --message-format json`
once per source in order. Each fresh MML package had one theorem file,
an empty Rust library and only the local Base dependency. Locked offline
metadata ran separately. Private home, temporary, Cargo and target directories,
CPU 4, one job, 55 CPU seconds, 59 wall seconds and 2 GiB address space
per process. No build, solver, replay or retry.

| Order | Exit | Wall (s) | Source SHA-256 |
| --- | --- | --- | --- |
| T104 | 0 | 0.18 | `bc10aa49026fdea8e10dfa2ea224b12c4cf4a0a0408c9083c95096e05099202f` |
| T108 | 0 | 0.19 | `d59f51cacff978c152a1439503738eb1790c5faf57511c642f43a78799c4033b` |

Both commands emitted one JSON success record and empty stderr.
A separate read of the archive checked the indexed spans and clauses.
On three points, parsed headers matched direct product tests for 4,096
factor assignments and 6,912 label, factor and object cases respectively.
These finite checks carry no proof credit.

A saved-record check matched the delivered bytes, commands, hashes, order
and streams. Its initial empty-target assertion overlooked Cargo's
`.rustc_info.json`. The corrected check verified that sole metadata file
in each target directory without running the processor. The local bundle
`../product-disjointness-evidence.tar.gz` preserves the checks, raw inputs
and logs. SHA-256 `454062c8a4023ceaf65b67e5b2918db0308056a01cee376cf180a145db8a4257`.
