# Composition of arbitrary sets and the range of a composite

The local comparator accepted **RELAT_1 D8 existence and uniqueness**
and **RELAT_1 T28** together in one entry. D8 constructs a Relation
from two arbitrary sets. T28 applies that construction to two Relations
and proves the original equality of ranges.

## Original items and native proofs

[RELAT_1](../doc/design/first100/articles.tsv#L14) is article 13 in
Mizar 8.1.15, MML 5.106.1517. The supplied source matches the frozen
inventory at 68,025 bytes and SHA-256
`bb589ca43c0846d48e7184960168b4fad73863f3eed2c599eaca682144a4c951`.
Archive verification was supplied for the [locked release](../provenance/mml-source.lock.json)
with SHA-256 `2ca6aa03a8a19aa1d96e4d80c15e32b59bd789c9aff7b0ca9168834c468e8637`.
The table uses inclusive source and abstract lines from the inventory,
including canceled slots in the numbering.

| Original item | Source / abstract | Native proof |
| --- | --- | --- |
| [RELAT_1 D8](../doc/design/first100/items-01-25.tsv#L835), local Def6 | 504–530 / 196–199 | [CompositionRepresentation](../mathematics/set_theory/relations/composition.miz#L3) constructs the graph and proves the edge equivalence. [CompositionUniqueness](../mathematics/set_theory/relations/composition_uniqueness.miz#L10) identifies any two Relation candidates. |
| [RELAT_1 T28](../doc/design/first100/items-01-25.tsv#L840) | 578–594 / 216–217 | [CompositionRange](../mathematics/set_theory/relations/composition_range.miz#L3) proves that dom P ⊆ rng R implies rng(R*P) = rng P. |

### D8 allows nonpairs in both inputs

The local binder at source line 503 makes P and R sets. For each set S
write π₁(S) for `firsts(S)` and π₂(S) for `graph_range(S)`. By
[XTUPLE_0 D12 and D13](../doc/design/first100/items-01-25.tsv#L332)
these select coordinates of actual pairs in S. The construction takes

    C(P,R) = path_cut(π₁(P) × π₂(R), P, R)
    (x,z) ∈ C(P,R)  ⇔  ∃ y ((x,y) ∈ P and (y,z) ∈ R).

Each member of the cut is a pair by its product bound. The middle
object y in the edge test witnesses both endpoint projections. Thus
the product loses no path. Pair injectivity recovers the same x and z
from any presentation of that pair. The proof uses object coordinates
throughout. Its local test y ∈ {y} holds even when all coordinates agree.

Base #21 requires its first input to lie in a supplied product. For
example, P = {∅,(a,b)} cannot meet that premise. With R = {(b,c)}
the new construction still gives {(a,c)}. It uses the existing bounded
filter directly, without applying the bounded theorem to P.

[RELAT_1 D1 and A41](../doc/design/first100/items-01-25.tsv#L798)
require every member of a competing Relation to be a pair. In each
direction the proof decomposes an arbitrary member of one candidate.
The shared edge equivalence transfers it to the other. Extensionality
then yields equality on all objects. No bound on either candidate is
assumed. Adding ∅ to the answer would preserve the pair tests and
violate the Relation guard.

### T28 follows R first

[A44](../doc/design/first100/items-01-25.tsv#L801) reserves R and P
as Relations. [A105 and A112](../doc/design/first100/items-01-25.tsv#L813)
name the projections dom and rng on Relations.
[A204](../doc/design/first100/items-01-25.tsv#L836) writes C(R,P) as
R*P. The [upper bound](../mathematics/set_theory/relations/composition_range.miz#L26)
follows from the second product factor, giving the needed direction
of T26. For [the reverse inclusion](../mathematics/set_theory/relations/composition_range.miz#L31),
take z in rng P and an edge (y,z) in P. The original inclusion puts y
in rng R, providing an edge (x,y) in R. That same y gives a path to z,
so z belongs to the range of the constructed cut. No choice function,
totality, nonemptiness or equality of intermediate projections is used.

For distinct a,b,c, let R = {(a,b)} and P = {(b,c)}. Then R*P reaches
c and P*R is empty. With R empty instead, the missing coverage of b
makes the asserted equality fail. The inclusion is sufficient and need
not be necessary when two rows of P share a value.

## Conditional comparison

The final 13,198-byte entry concatenates the following slices without
separators. The earlier fragments are exact local sources. Base #21
matches the digest in its passing report. The MML #25 source together
with Base #22 matches the saved D7 entry and successful receipt. Only
the indicated slices participate here.

| Source | Source lines | Entry lines |
| --- | --- | --- |
| Base #21 bounded_composition.miz at `2b39c6a04ee95147f428658f637aad7dbd0ebdf4` | 1–27 | 1–27 |
| MML #25 converse.miz at `01a93e5338658888aebb7b39fdf43997ae8c0295` | 5–25 | 28–48 |
| composition.miz | 1–75 | 49–123 |
| composition_uniqueness.miz | 1–122 | 124–245 |
| composition_range.miz | 1–107 | 246–352 |

The projection and bounded cut descriptions retain their exact local
comparison contracts. The first-coordinate functionality proof is
included. It proves uniqueness of the coordinate when present. The
comparison depends on the processor's support for the descriptions
and frozen Base constructors. It adds no set description and derives
no general Replacement, union or Separation principle. The original
D8 cites S1. The native construction needs only the existing path
filter on a product. No general relation scheme is claimed.

| Component | Revision or SHA-256 |
| --- | --- |
| Frozen MML | `6d00c7bc19892fb449888031d4f12c8abbd1de57` |
| Local parent | `8b9d8a7f0aaabb7f90d3329c13234973fecbb300` |
| Frozen Base | `966bd357269e7e20ad62211fa444f634ef034749` |
| Supplied processor revision | `b909a5faba5cb31877c17e0d6f6359db3972eb55` |
| Measured comparator | `d4f752059d3ae98b2dff32e336921e0898db7e2ed8a49cb0fcd8860c8b4df03d` |
| Combined passing entry | `bf2e47a5cb5a00cab7c6d05a26e7d2e68220daa5639a5cb09df74c7733edefe6` |

Order 319 on dev2 used CPU 4, one thread and job, 55 CPU seconds,
2 GiB address space, core size zero, the copied lock and a fresh
package, target and temporary directory per trial. The executable
was addressed by absolute path.

    /usr/bin/timeout --signal=TERM --kill-after=1s 59s cargo-mizar mizar verify --locked --offline --message-format json

| New entry | UTC on 2026-12-26 | Exit | Result |
| --- | --- | ---: | --- |
| D8 existence 01 | 23:50:50.540520–23:50:50.766675 | 1 | kernel.theorem.unproved |
| D8 existence 02 | 23:51:11.933956–23:51:12.187113 | 0 | Passed |
| D8 with uniqueness 01 | 23:51:48.252517–23:51:48.570718 | 0 | Passed |
| D8 with T28 01 | 23:52:29.458687–23:52:29.843606 | 0 | Passed |

The first diagnostic gave no step location. The sole repair retained
the statement, decomposed the shape argument and supplied the middle
witness separately for both projections. All four inputs were distinct.
Every measured input stayed unchanged and all stderr streams were empty.
Each pass returned success true and error null. The author packet in
`../evidence/author/` holds the raw packages, streams, receipts, source
maps, repair diff, manifest and parent patch.

A supplementary finite check tested 4,096 pairs of sets on two
coordinates with two possible nonpairs, including 262,144 candidate
comparisons. On three coordinates, 185,193 of 262,144 pairs of
Relations met the T28 guard. All satisfied the equality. Omitting the
guard yielded 33,481 failures. This check supplies no formal credit.

## Qualification

These are aggregate local comparisons only. No official import,
declaration admission, registration, independent Kernel certificate,
item, article or qualification credit follows. The [inventory](../doc/design/first100/README.md),
[dependencies](../doc/design/first100/dependencies.tsv), [planning DAG](../docs/tasks/mizar-evo-mml-dag.json),
pins, Kernel, TCB, axioms, HOLD and earlier stops remain unchanged.
No previous entry ran alone. No external retrieval, build or installation
was used.
