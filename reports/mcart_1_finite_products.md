# Draft · Enumerating small Cartesian products

Five MCART_1 originals passed their first standalone comparisons on
1 January 2027 JST. Scope follows [MML #3](https://github.com/aabaa/mizar-evo-mml/issues/3#issuecomment-8269080920)
and [processor #30](https://github.com/aabaa/mizar-evo/issues/30#issuecomment-8269103864).
Independent saved audit remains open. There is no formal admission, article
credit, new import approval, signature or pin change.

## What the equalities say

Every letter below denotes an arbitrary object under [A28](../doc/design/first100/items-01-25.tsv#L1711).
The first three coordinates are a, b, c. In the two-choice products d is
the alternative at the indicated position. In T61 it is the fourth coordinate.
There are no hypotheses. The output lists give **all** members of each product.

| Index | Source / abstract lines | Native proof | Factors | Members |
| --- | --- | --- | --- | --- |
| [T35](../doc/design/first100/items-01-25.tsv#L1739) (Th25) | 356–362 / 150–151 | [SingletonTriple](../mathematics/set_theory/products/singleton_triple.miz) | {a} × {b} × {c} | (a,b,c) |
| [T36](../doc/design/first100/items-01-25.tsv#L1740) | 364–370 / 153–154 | [TripleFirstChoice](../mathematics/set_theory/products/triple_first_choice.miz) | {a,d} × {b} × {c} | (a,b,c), (d,b,c) |
| [T37](../doc/design/first100/items-01-25.tsv#L1741) | 372–378 / 156–157 | [TripleMiddleChoice](../mathematics/set_theory/products/triple_middle_choice.miz) | {a} × {b,d} × {c} | (a,b,c), (a,d,c) |
| [T38](../doc/design/first100/items-01-25.tsv#L1742) | 380–386 / 159–160 | [TripleLastChoice](../mathematics/set_theory/products/triple_last_choice.miz) | {a} × {b} × {c,d} | (a,b,c), (a,b,d) |
| [T61](../doc/design/first100/items-01-25.tsv#L1770) | 856–863 / 285–286 | [SingletonQuadruple](../mathematics/set_theory/products/singleton_quadruple.miz) | {a} × {b} × {c} × {d} | (a,b,c,d) |

A repeated choice leaves one member. T35 is the coincidence case of
each of T36–T38. The converse requires handling two distinct choices.
The three positions give different results even on the same two objects.
Setting a, b and c equal and choosing a different d puts d at three
different positions. T61 extends a triple by one more coordinate.

## Proof and dependency boundary

Both products and tuples associate to the left by [ZFMISC_1 D2–4](../doc/design/first100/items-01-25.tsv#L414-L416)
and [XTUPLE_0 D4](../doc/design/first100/items-01-25.tsv#L300),
[D8](../doc/design/first100/items-01-25.tsv#L314). A singleton uses the
same argument twice in an unordered pair by [TARSKI D1–2](../doc/design/first100/items-01-25.tsv#L6-L7).
Base implements the [ordered pair](../doc/design/first100/items-01-25.tsv#L13)
in its existing relations module.

* T35 and T61 use just the product and unordered-pair definitions. Testing
  membership fixes each witness in turn. Both sides reduce to equality
  with the same nested pair.
* T36–T38 also use Base's [product membership theorem](../doc/design/first100/items-01-25.tsv#L516).
  Each proof supplies both listed points as witnesses. T38 can reuse one
  prefix. T36 and T37 check two prefixes. For an arbitrary object p, expanding
  product membership leaves one binary choice. Either choice makes p one of
  the two points. The resulting membership equivalence gives set equality.

The [six-atom bound](https://github.com/aabaa/mizar-evo/blob/b909a5faba5cb31877c17e0d6f6359db3972eb55/crates/mizar-kernel/src/checker.rs#L5460-L5496)
applies per Boolean inference. Singleton comparisons reduce to one equality.
Two adjacent product tests use at most five memberships since they share the
prefix test. The exhaustion step has two possible coordinate equalities,
two possible tuple equalities and at most two equations for the prefix and
outer pair before substitution. The membership equivalence uses one input
membership, two tuple equalities and two established point memberships.
These are static bounds. Each block proof uses explicit witnesses.

The offline screen included 576 distinct theorem headers and 954 other
records across available Base and MML histories, local work and saved
results. [ZFMISC_1 T29–30](../doc/design/first100/items-01-25.tsv#L458-L459)
enumerate binary products and occur in the original citations. Substituting
a pair for one object still leaves a singleton or doubleton as the first
factor. These new equalities have a product as that factor. No prior MML
proof or sibling file was imported. MCART_1 T68/T79 extract coordinates
from a given member. The present results also construct the complete list.

All earlier exclusions stand, including MCART_1 T34 STOP and T54 HOLD
on power cancellation, prior projection and disjointness results, the
set-family, union, difference, inverse and range branches, RELAT_1 T34,
A124, FUNCT_1 T110 and BINOP_1 T19. No previous comparison was replayed.

## Reproducibility

Parent `6d00c7bc19892fb449888031d4f12c8abbd1de57`. The [lock](../provenance/mml-source.lock.json),
first 100 names in mml.lar, [rank 21](../doc/design/first100/articles.tsv#L22),
both members, reservations, definition chain and complete clauses matched
Mizar 8.1.15 / MML 5.106.1517. Reference work by Andrzej Trybulec,
*Tuples, Projections and Cartesian Products*. GPL material stays outside
this MIT checkout.

| Input | SHA-256 |
| --- | --- |
| Distribution | `2ca6aa03a8a19aa1d96e4d80c15e32b59bd789c9aff7b0ca9168834c468e8637` |
| mizshare.tar.gz | `53873cb4336200642f1927f8c2bb4a5307ad015ea95e1940f89af639ef272622` |
| ./mml/mcart_1.miz | `900a9f7bba3734d1ceb88dc9553278138196fcce75600a645016c5a85b987483` |
| ./abstr/mcart_1.abs | `1b67d97e517781f3ead4d06d54d7d1355b1b4c9c9f750358aa94af877e46a36f` |
| relations.miz | `2ccec4aa046dedb0b3b47b67d0a38837c4a8694687466b7fef136a72fc0031ae` |
| product_membership.miz | `31aef4ee96a405cee2be10d99914c330079deac2b609c5165b224af2be04f9f4` |
| Prebuilt dev1 cargo-mizar | `d4f752059d3ae98b2dff32e336921e0898db7e2ed8a49cb0fcd8860c8b4df03d` |

Base comparison inputs matched `26a2ba810460922ecd94ccf0ed925c7df26ff093`.
Processor `b909a5faba5cb31877c17e0d6f6359db3972eb55` ran
`cargo-mizar mizar verify --locked --offline --message-format json`
after a separate locked offline metadata check for each input. Each fresh
MML package had an empty Rust library, one theorem and only local Base.
Runs used private home, Cargo, temporary and target directories, CPU 4,
one job, 55 CPU seconds, 59 wall seconds and a 2 GiB address limit.
No build, solver, network or retry.

| Run order | Exit | Wall s | Native source SHA-256 |
| --- | --- | --- | --- |
| T35 | 0 | 0.13 | `610c4b9c1a79e1db6b2eb18b9b78137c8f68f893916e79b5919d97e70f5525c1` |
| T61 | 0 | 0.13 | `5c5206302b4b71cc90a18ee74213ddc76384f61f9cc49649c8c81ffc2c12c5e4` |
| T38 | 0 | 0.21 | `b07ff43bf02b79ac6c8b4a58bcc24bfe3e13363a46d9921a8c1cb370ea65acc7` |
| T36 | 0 | 0.22 | `ae2a4c930d2ca15796fbeffc2ffad1cfeb767899b8a6dd935e9b0933f7d27510` |
| T37 | 0 | 0.22 | `07b6b7a27ba350411b75a699a32a100a79c7a2bb46ec83db12de78388dcabbf5` |

Each run returned one JSON success record and empty stderr. A separate
archive read and header parser checked both sides structurally. The
1,088 additional four-value assignments included 64 coincidences per
two-choice law. These checks carry no proof credit. A read-only check
matched all delivered bytes, commands, order and streams against the
frozen inputs. The private bundle `../mcart-finite-products-evidence.tar.gz`
preserves the original records under SHA-256
`3a8247aaca3a8de4109c0dc1141ab5999b357a812818bc3c07cff6454e49c101`.
