# Ordinal domains and square restrictions

Seven original statements passed in six isolated local comparisons.
The results concern membership, sequences and restriction of a Relation.
They establish neither existence of a well-order nor preservation of
the entire well-ordering attribute. Article and qualification credit
remain unchanged.

## Source and statements

The [release lock](../provenance/mml-source.lock.json) specifies Mizar
8.1.15 and MML 5.106.1517. The existing 55,941,120-byte archive matched
SHA-256 `2ca6aa03a8a19aa1d96e4d80c15e32b59bd789c9aff7b0ca9168834c468e8637`.
Both sources and abstracts from its mizshare member matched
[articles 17 and 18](../doc/design/first100/articles.tsv#L18).
Original texts remain in separate GPL reference evidence. Item numbers
below follow the inventory, including canceled slots. Line spans are
inclusive, source first and abstract second.

Write S(R,X) = R ∩ (X × X) for [WELLORD1 D6](../doc/design/first100/items-01-25.tsv#L1476).
The following statements have no finiteness or nonemptiness assumption.

| Original item | Lines | Native result |
| --- | --- | --- |
| [ORDINAL1 T10](../doc/design/first100/items-01-25.tsv#L1358) | 210–220 / 137–139 | [MembershipDescent](../mathematics/set_theory/orders/epsilon_transitivity.miz#L11) gives A ∈ C for sets A ∈ B ∈ C when C is epsilon-transitive. |
| [ORDINAL1 T30](../doc/design/first100/items-01-25.tsv#L1391) | 892–897 / 281–282 | [EmptySequence](../mathematics/set_theory/orders/empty_sequence.miz#L3) proves that ∅ is a Sequence of every set Z. |
| [ORDINAL1 T31](../doc/design/first100/items-01-25.tsv#L1393) | 901–902 / 286–287 | [SequenceOverRange](../mathematics/set_theory/orders/sequence.miz#L20) makes a Function F with ordinal domain a Sequence of rng F. |
| [ORDINAL1 T32](../doc/design/first100/items-01-25.tsv#L1395) | 910–919 / 294–295 | [EnlargeSequenceCodomain](../mathematics/set_theory/orders/sequence.miz#L28) keeps the same L when a Sequence of X is viewed as a Sequence of Y for X ⊆ Y. |
| [WELLORD1 T18](../doc/design/first100/items-01-25.tsv#L1486) | 432–444 / 138–139 | [SquareAntisymmetry](../mathematics/set_theory/orders/square_antisymmetry.miz#L11) constructs S(R,Y) as an antisymmetric Relation for every antisymmetric Relation R and set Y. |
| [WELLORD1 T19](../doc/design/first100/items-01-25.tsv#L1487) | 446–451 / 141–142 | [SquareMeet](../mathematics/set_theory/orders/square_meet.miz#L3) proves S(S(R,X),Y) = S(R,X ∩ Y). |
| [WELLORD1 T20](../doc/design/first100/items-01-25.tsv#L1488) | 453–458 / 144–145 | [SquareExchange](../mathematics/set_theory/orders/square_exchange.miz#L4) proves S(S(R,X),Y) = S(S(R,Y),X). |

## Guard and dependency checks

[ORDINAL1 A64, D2 and D3](../doc/design/first100/items-01-25.tsv#L1340)
bind set members. For T10, B ∈ C gives B ⊆ C, and TARSKI D3 tests
inclusion on every object, including the set A. T10 requires no
connectedness. For sequences the [local ordinal test](../mathematics/set_theory/orders/sequence.miz#L4)
uses that same D2 clause and D3 membership comparison of two set
members. This expands D4, A115 and A123. The names in these fragments
belong to MML. No Base ordinal or natural predicate is assumed.

ORDINAL1 A249 reserves Functions. D7, A268 and A278 require a Function
with ordinal first projection and [RELAT_1 D19](../doc/design/first100/items-01-25.tsv#L1014)
requires range inclusion. The [sequence test](../mathematics/set_theory/orders/sequence.miz#L13)
keeps all four conjuncts. RELAT_1 D1/A41 and FUNCT_1 D1/A45 use objects
for pairs and for the two outputs at a key. XTUPLE_0 D12/D13, named by
RELAT_1 A105/A112, test existence of the other coordinate. The comparison
uses the existing firsts description and Base graph_range. Neither
projection is supplied as an extra hypothesis. For T30 both projections
have no members. T31 uses reflexive inclusion of the range and T32
uses transitivity of inclusion. T32 quantifies L together with X and Y
and places both premises in the guard, equivalent to the nested source
quantifier since L is absent from X ⊆ Y.

WELLORD1 A27/A28 reserve objects, sets and Relations. All three square
theorems keep the pair decomposition of every member of R. For T18,
[local lemma L62](../doc/design/first100/items-01-25.tsv#L1457)
identifies RELAT_2 D12/D4 with the opposite-edge test on all objects.
Indeed, an edge (x,y) puts x in the domain and y in the range, hence both
in the field by RELAT_1 T15 and D6. Conversely the unrestricted test
applies in particular to field members. This justifies the same
expansion on both sides without constructing a field. The proof
exhibits T equal to the specified intersection, derives its Relation
guard from R and lifts both opposite edges to R to conclude x = y.
Loops remain allowed.

T19 proves the square product identity at arbitrary objects using
Kuratowski coordinate uniqueness. This supplies the needed case of
ZFMISC_1 T100 directly. Intersection membership replaces XBOOLE_1 T16.
T20 independently rearranges the three membership conditions. Both
equalities use Base extensionality on all objects. The public Relation
guard is retained even where the equality argument needs no decomposition.

## Comparison boundary

The [article dependencies](../doc/design/first100/dependencies.tsv) and
[planning DAG](../docs/tasks/mizar-evo-mml-dag.json) are unchanged.
The package entries are native comparison inputs. X-STD, S-REFINE,
S-DEPS and G2 remain outside the runs.

| Component | Revision |
| --- | --- |
| Frozen MML | `6d00c7bc19892fb449888031d4f12c8abbd1de57` |
| Local parent, order 283 | `db64d655c1567af926d8e58193bbed2df1b4bdcd` |
| Frozen Base | `966bd357269e7e20ad62211fa444f634ef034749` |
| Processor | `b909a5faba5cb31877c17e0d6f6359db3972eb55` |
| Executable SHA-256 | `d4f752059d3ae98b2dff32e336921e0898db7e2ed8a49cb0fcd8860c8b4df03d` |

The [parent report](function_subgraphs.md) records the local graph
comparisons. Each square entry appends its fragment without separators
to the 14,290-byte Base #22 plus MML #25 converse entry, SHA-256
`535b7e3072755f9c1cebff581c062b6f49b2660096b93e71c0ff222c10287071`.
This supplies pair_graph. The sequence entries additionally include
[RowRestriction](../mathematics/set_theory/relations/restriction.miz)
for single_valued, bringing the prefix to 20,760 bytes, SHA-256
`c8af3b75ee70e624f1e98b810c45dc0512640923f2d1dc6d909628748f0af4d8`.
Append sequence.miz for T31/T32 and then empty_sequence.miz for T30.
T10 uses just epsilon_transitivity.miz with Base subset. No old entry
was run alone.

Base candidates `da48cea0f175bd30438200a10d849cf1d0aec961` and
`ca3074d17cee8fbc40600fc5a8e624cb906375c1` transport failures on
squares and converses. T18 proves the positive guarded equality on
the actual restricted Relation. The separate AG comparison
`546fc3632e02c9cfb1c8fcde50666e91eb8eed7c`, trial 14, describes
targets for A ⊆ a Formal natural n and derives extrema for nonempty
target range. It supplies no order on R or ordinal domain for a
sequence. None of these three candidates is a premise.

## Results on dev2

Each distinct package had a private target and temporary directory,
the unchanged lock and frozen Base path. CPU 4, one thread and job,
55 CPU seconds, 2 GiB address space, core size zero. The fixed binary
was addressed by absolute path.

    /usr/bin/timeout --signal=TERM --kill-after=1s 59s cargo-mizar mizar verify --locked --offline --message-format json

| Item | Trial | UTC on 2026-12-26 | Exit | Result |
| --- | --- | --- | --- | --- |
| W T12 | 01 | 23:08:31.816455–23:08:31.846792 | 1 | Namespace |
| W T12 | 02 | 23:08:38.622714–23:08:39.029089 | 1 | Source |
| O T10 | 01 | 23:08:55.717043–23:08:55.816852 | 1 | Source |
| O T10 | 02 | 23:09:07.019494–23:09:07.123471 | 0 | Passed |
| W T20 | 01 | 23:09:21.560328–23:09:21.977514 | 0 | Passed |
| W T19 | 01 | 23:09:38.070981–23:09:38.495902 | 0 | Passed |
| W T22, W T21 | 01 | 23:09:54.668654–23:09:55.114175 | 1 | Unproved |
| W T22, W T21 | 02 | 23:10:13.095919–23:10:13.573018 | 1 | Source |
| O T31, O T32 | 01 | 23:10:43.196193–23:10:43.696915 | 1 | Source |
| O T31, O T32 | 02 | 23:10:54.511340–23:10:55.022548 | 0 | Passed |
| O T33 | 01 | 23:11:30.532694–23:11:31.106869 | 1 | Unproved |
| O T33 | 02 | 23:12:00.585232–23:12:01.196212 | 1 | Unproved |
| W T5 | 01 | 23:12:38.286097–23:12:38.740424 | 1 | Unproved |
| W T5 | 02 | 23:13:08.928514–23:13:09.401491 | 1 | Unproved |
| W T17 | 01 | 23:13:56.802992–23:13:57.281768 | 1 | Unproved |
| W T17 | 02 | 23:14:10.855987–23:14:11.341269 | 1 | Unproved |
| W T18 | 01 | 23:14:36.269444–23:14:36.708996 | 0 | Passed |
| O T30 | 01 | 23:14:52.215717–23:14:52.729179 | 0 | Passed |

O denotes ORDINAL1 and W denotes WELLORD1. All 18 inputs remained
unchanged during verification. Stderr was empty. Passes had JSON
success true and error null. Source means
`subset.source.unsupported_or_inconsistent` and Unproved means
`kernel.theorem.unproved`. Neither identified a failed proof step.

T10 and T31/T32 passed with direct definition unfolding. T12 first
failed on the namespace field, then failed at source intake after
renaming. The combined T22/T21 repair specialized the inclusion
arguments explicitly. T33 separated the two ordinal clauses for the
domain intersection, T5 separated minimality from the common lower
bound, and T17 localized the field witnesses. Each unsuccessful group
stopped after its one repair. No partial item in a failed package
is counted. Earlier stops, including strict ordinal tests, RELAT_1
D13/D14 and general union, remain closed.

Local evidence in `../evidence/author/` includes raw packages, receipts,
UTC times, outputs, source maps and the parent patch. A separate
finite check covered 512 relations on three points and 64 partial
functions on three keys. It carries no proof credit. The comparison
does not install imports or registrations, change pins, Kernel, TCB
or axioms, or constitute independent certification or official acceptance.
