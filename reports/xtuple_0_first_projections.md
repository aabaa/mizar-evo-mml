# Draft · First projections of pairs, triples and quadruples

Six XTUPLE_0 theorems passed separate first comparisons on 1 January
2027 JST. Each concerns arbitrary sets X and Y. The first law at each
arity transfers a first coordinate along inclusion. The second projects
an intersection into the intersection of the projections.

| Arity | Monotonicity | Intersection bound |
| --- | --- | --- |
| 2 | [T8](../mathematics/set_theory/projections/first_projection_monotonicity.miz) | [T24](../mathematics/set_theory/projections/first_projection_intersection.miz) |
| 3 | [T10](../mathematics/set_theory/projections/triple_first_projection_monotonicity.miz) | [T32](../mathematics/set_theory/projections/triple_first_projection_intersection.miz) |
| 4 | [T16](../mathematics/set_theory/projections/quadruple_first_projection_monotonicity.miz) | [T40](../mathematics/set_theory/projections/quadruple_first_projection_intersection.miz) |

## Exact statements and proofs

Write Pₙ(S) for the first projection at arity n, just in this report.
[XTUPLE_0 D12](../doc/design/first100/items-01-25.tsv#L332) tests whether
a pair starting at the specified object occurs in S. [D14](../doc/design/first100/items-01-25.tsv#L336)
applies that projection twice and [D16](../doc/design/first100/items-01-25.tsv#L345)
applies it three times. Substituting the intermediate pairs gives

- x ∈ P₂(S) iff some y has (x,y) ∈ S.
- x ∈ P₃(S) iff some y,z have ((x,y),z) ∈ S.
- x ∈ P₄(S) iff some y,z,w have (((x,y),z),w) ∈ S.

[D4](../doc/design/first100/items-01-25.tsv#L300) and
[D8](../doc/design/first100/items-01-25.tsv#L314) fix this nesting.
[A26](../doc/design/first100/items-01-25.tsv#L285) reserves objects and
[A180](../doc/design/first100/items-01-25.tsv#L329) reserves sets.
The Base pair represents [TARSKI D5](../doc/design/first100/items-01-25.tsv#L13)
with a repeated element for the singleton. Intermediate pairs are sets
usable as objects. There is no relation, nonemptiness or product bound.

**T8, T10, T16.** X ⊆ Y implies Pₙ(X) ⊆ Pₙ(Y). By
[TARSKI D3](../doc/design/first100/items-01-25.tsv#L8), test each x.
The native hypothesis takes an arbitrary completion of x in X. This
preserves the existential input because (∃t E(t)) ⇒ Q is equivalent to
∀t (E(t) ⇒ Q) when t is absent from Q. The output binds fresh coordinates.
Specialize inclusion to the entire tuple, then use its trailing coordinates
as the witnesses in Y.

**T24, T32, T40.** Pₙ(X ∩ Y) ⊆ Pₙ(X) ∩ Pₙ(Y), with no premise on X or Y.
The same quantifier equivalence opens a completion in X ∩ Y.
[XBOOLE_0 D4](../doc/design/first100/items-01-25.tsv#L21) gives membership
in each input. Separate existential conclusions allow different completions.
The proof can use the common one twice. The reverse bound would fail
when the two inputs have different, disjoint completions of the same x.

These tests include empty sets and sets containing objects of unrelated
shapes. They require no projection constructor. A tuple of the next arity
has a pair in the earlier first position. Applying the lower-arity law
directly would retain that pair and still require projecting it again.

## Source and dependency checks

[MML #3](https://github.com/aabaa/mizar-evo-mml/issues/3#issuecomment-8269080920)
and [processor #30](https://github.com/aabaa/mizar-evo/issues/30#issuecomment-8269103864)
limit this work to Draft comparisons. Parent
`6d00c7bc19892fb449888031d4f12c8abbd1de57`. The [lock](../provenance/mml-source.lock.json),
inner distribution, first 100 names, indexed members, reservations,
definitions and complete theorem clauses were checked locally against
Mizar 8.1.15 / MML 5.106.1517. [XTUPLE_0](../doc/design/first100/articles.tsv#L7)
is by Grzegorz Bancerek, Artur Korniłowicz and Andrzej Trybulec.

| Index row | miz / abs lines | Indexed references | Exit | Wall (s) |
| --- | --- | --- | ---: | ---: |
| [T8](../doc/design/first100/items-01-25.tsv#L334) | 416–426 / 204–205 | D12 | 0 | 0.15 |
| [T24](../doc/design/first100/items-01-25.tsv#L363) | 653–658 / 309–310 | T8, XBOOLE_1 T17, T19 | 0 | 0.14 |
| [T10](../doc/design/first100/items-01-25.tsv#L339) | 454–459 / 224–225 | T8 | 0 | 0.15 |
| [T32](../doc/design/first100/items-01-25.tsv#L371) | 748–754 / 333–334 | T10, XBOOLE_1 T17, T19 | 0 | 0.14 |
| [T16](../doc/design/first100/items-01-25.tsv#L349) | 521–526 / 257–258 | T10, T8 | 0 | 0.16 |
| [T40](../doc/design/first100/items-01-25.tsv#L379) | 826–832 / 357–358 | T16, XBOOLE_1 T17, T19 | 0 | 0.15 |

Each proof stands alone. All import only Base relations, with Base subset
added for monotonicity. The comparison uses unchanged files from
`26a2ba810460922ecd94ccf0ed925c7df26ff093`. No proof imports an indexed
predecessor, another comparison, or a private definition.

For the [six-atom bound](https://github.com/aabaa/mizar-evo/blob/b909a5faba5cb31877c17e0d6f6359db3972eb55/crates/mizar-kernel/src/checker.rs#L4963-L5000),
specialization uses one universal and two memberships. The witness step
uses the two memberships. Splitting an intersection uses at most three
memberships, and combining two existential conclusions uses at most four
quantified atoms even counting separately bound copies. Nesting changes
the terms inside these atoms. These are static bounds per inference.

The offline screen covered the parent, available MML and Base histories,
working files, saved attempts and STOP records (548 distinct headers and
696 other records, including variants). T9 and T28 concern second
coordinates. Interchanging coordinates in a pair need not preserve
membership in the input set. T30 concerns a change in second projection.
MCART_1 T68 and T79 extract all coordinates from a product member.
Domain uniqueness and bounded constructions require supplied sets or
bounds. None supplies these first-coordinate conclusions on arbitrary sets.

All earlier exclusions stand, including XBOOLE_1 T68 (HOLD, dual of
stopped T67), T69, T74, T75, T77 and ZFMISC_1 T104, T108. The set-family,
union, difference, inverse, XTUPLE_0 T3/T5/D7, RELAT_1 T34/A124,
FUNCT_1 T110 and BINOP_1 T19 branches remain untouched.

## Separate MCART_1 stop

[MCART_1](../doc/design/first100/articles.tsv#L22) by Andrzej Trybulec,
[A28](../doc/design/first100/items-01-25.tsv#L1711), reserves arbitrary
sets. [T34](../doc/design/first100/items-01-25.tsv#L1737) (330–336 /
147–148) recovers equality of sets from equality of their cubes.
[T54](../doc/design/first100/items-01-25.tsv#L1759) (645–651 / 239–240)
does so for fourth powers. Both are left nested by
[ZFMISC_1 D3–4](../doc/design/first100/items-01-25.tsv#L415-L416).
Neither assumes an inhabitant. The square law T92 cannot supply either
premise by substitution, since squaring a square groups the four slots
as two pairs. Both drafts used relations and product_membership only.

**T34 STOP.** The sole comparison exited 1 in 0.19 s with
`subset.source.unsupported_or_inconsistent`. The diagnostic gives no step.
Static inspection found that [the source profile](https://github.com/aabaa/mizar-evo/blob/b909a5faba5cb31877c17e0d6f6359db3972eb55/crates/mizar-checker/src/source_sequent.rs#L3998-L4005)
requires an explicit witness introduction in these blocks. Both drafts
lack one. **T54 HOLD** had metadata only. Neither draft enters the library.
The separate projection proofs have existential outputs with explicit
witnesses. No retry or prior comparison replay occurred.

## Saved evidence

| Input | SHA-256 |
| --- | --- |
| Archive | `2ca6aa03a8a19aa1d96e4d80c15e32b59bd789c9aff7b0ca9168834c468e8637` |
| mizshare.tar.gz | `53873cb4336200642f1927f8c2bb4a5307ad015ea95e1940f89af639ef272622` |
| ./mml/xtuple_0.miz | `cb82ec1330d39c29b6441266771b0bbb92c20e5c213341e608c7c7f5b4fc5b5a` |
| ./abstr/xtuple_0.abs | `b76737b882f9cb27ae9c521dbf100bb721b29262ce47d071e4484ee89739107f` |
| ./mml/mcart_1.miz | `900a9f7bba3734d1ceb88dc9553278138196fcce75600a645016c5a85b987483` |
| ./abstr/mcart_1.abs | `1b67d97e517781f3ead4d06d54d7d1355b1b4c9c9f750358aa94af877e46a36f` |
| Base relations | `2ccec4aa046dedb0b3b47b67d0a38837c4a8694687466b7fef136a72fc0031ae` |
| Base subset | `5981a51bd130df2239ca66040e84593e65c5db8c806b26c44700c142f78c1f27` |
| Base product_membership (STOP branch) | `31aef4ee96a405cee2be10d99914c330079deac2b609c5165b224af2be04f9f4` |
| Prebuilt dev1 cargo-mizar | `d4f752059d3ae98b2dff32e336921e0898db7e2ed8a49cb0fcd8860c8b4df03d` |

Processor `b909a5faba5cb31877c17e0d6f6359db3972eb55` ran
`cargo-mizar mizar verify --locked --offline --message-format json`.
Each fresh package had one theorem file, an empty Rust library and only
the local Base dependency. Separate locked offline metadata checks,
private home, Cargo, target and temporary directories, CPU 4, one job,
55 CPU seconds, 59 wall seconds and 2 GiB address space per process.
No build, solver or network access.

The local bundle `../tuple-projection-evidence.tar.gz` has SHA-256
`94ddd7c4e6df4c801798ccc185dd4b55bfe8c42e57bd7477e9bf7c7dda7c30c9`.
It retains both branches, source and header checks, the historical screen,
frozen inputs, exact commands, source digests, streams, timings and exits.
A saved-record check matched the six delivered files byte for byte and
confirmed one JSON record and empty stderr per comparison. A supplementary
finite check compared repeated projections with the expanded tests on
65,536 input pairs per law. It carries no proof credit.

Independent review remains open. No formal admission, article credit,
pin, signature, constructor, axiom, Kernel or TCB change follows.
