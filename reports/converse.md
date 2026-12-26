# Converse of a relation and its projections

[The native comparison fragment](../mathematics/set_theory/relations/converse.miz)
passed in one isolated entry with the exact Base #22 prefix. For every
relation R it constructs a converse I and proves

    (I)~ = R             rng R = dom I             dom R = rng I.

There is **no supplied bound, inverse or domain**. This result depends
on the comparator accepting a private first-projection description.
Declaration admission and official MML credit remain open.

## Original statements

The [locked release](../provenance/mml-source.lock.json) is Mizar 8.1.15,
MML 5.106.1517. The archive SHA-256 is
`2ca6aa03a8a19aa1d96e4d80c15e32b59bd789c9aff7b0ca9168834c468e8637`.
The original sources and abstracts match the [article inventory](../doc/design/first100/articles.tsv).
The [item ledger](../doc/design/first100/items-01-25.tsv) counts canceled
slots. The local labels Def5 and Th14 refer to **RELAT_1 D7 and T20**.
RELAT_1 is article 13, source SHA-256
`bb589ca43c0846d48e7184960168b4fad73863f3eed2c599eaca682144a4c951`.

| Item | Original source lines | Meaning |
| --- | --- | --- |
| RELAT_1 D1, A41, A44 | 30, 34–36, 45, 48 | A Relation is a set all of whose members are ordered pairs of objects. R ranges over Relations. |
| RELAT_1 A105, A112 | 216, 223 | Domain and range name the first and second projections of a Relation. |
| XTUPLE_0 D12, D13 | 354–383, 384–413 | For a set S, x belongs to its first projection iff some (x,y) belongs to S. Its second projection uses (y,x). |
| RELAT_1 D7 | 398–422, abstract 170–174 | R~ is the unique Relation with (x,y) ∈ R~ iff (y,x) ∈ R. The operation is involutive. |
| RELAT_1 T20 | 425–461, abstract 177–178 | Both projection equalities above hold for the same I = R~. |

All pair and membership variables are objects. Base represents (x,y)
by {{x,y},{x}}. For sets S and T write Rev(S,T) for the full test

    ∀ p   p ∈ T  ⇔  ∃ x,y ((x,y) ∈ S ∧ p = (y,x)).

This forces every member of T to be a pair. Pair injectivity gives the
edge test. Conversely, a Relation satisfying the edge test satisfies
Rev by decomposing each of its members. This explains the correspondence
to D7. The comparison uses the full test for competitors and installs
no mode, registration or reduction.

## What the proofs establish

* **FirstCoordinateFunctional** proves that two decompositions of an
  object p have the same first coordinate. For a mathematical derivation
  of `firsts(S)`, apply partial Replacement on S with input p and output x
  exactly when some y has p = (x,y). This is functional by the lemma.
  Nonpairs have no output. Substitution gives the projection law and
  extensionality gives uniqueness. This derivation explains the private
  description. The source proves functionality and uses the description
  directly. It does not mechanize the Replacement instance or establish
  general union.
* **ConverseExistence** takes any set R. It chooses A = firsts(R).
  Each edge (x,y) supplies y as the witness for x ∈ A. Applying
  `BoundedInverse` now gives I ⊆ graph_range(R) × A, Rev(R,I), the
  edge equivalence and uniqueness among all sets satisfying Rev(R,–).
* **ConverseIdentities** takes exactly the D1 guard on R. It uses #22's
  `reverse_cut` on graph_range(R) × firsts(R). Each source edge supplies
  both tests for this grid. The proof establishes Rev(R,I) and Rev(I,R),
  then J = R for every J satisfying Rev(I,J) by all-object agreement
  and SetExtensionality. Thus R itself realizes the unique second
  converse. The two domain witnesses firsts(I) and firsts(R) satisfy
  their full membership laws and equal graph_range(R) and graph_range(I)
  respectively. Both results concern the constructed I.

Only recovery of an arbitrary p ∈ R needs its pair decomposition. For
example, R = {∅} has empty converse and empty double converse. The empty
relation satisfies the guard. Loops and repeated coordinates are allowed.
No totality, functionality of R, nonemptiness or object-to-set conversion
is required.

## Prior work and limits

The MML [range pilot](https://github.com/aabaa/mizar-evo-mml/blob/25d8ade042b23410be8226ff321feaf3486c6756/reports/range-correspondence.md)
proved XTUPLE_0 D13 uniqueness. It mapped range inclusion and left
RELAT_1 D12 column restriction open. Base #15 compared supplied inverses
and reversed full products. Base #17 trials 01–02 stopped on a supplied
inverse and proposed domain. Only its empty-product trial 07 passed.
Base #18 tested column selection given a domain. Those routes stay closed.

Base #19–21 cover two-edge graphs, constant graphs and bounded
composition. #23 constructs a domain under a row bound. #27–28 work on
a specified square. Only [#22](https://github.com/aabaa/mizar-evo-base/blob/7ac2f1efe5be6ce1f883e50004ff6496d9ac822a/foundation/src/bounded_inverse.miz)
is used here. Its accepted trial 02 supplies the private cut and the
bounded theorem in the same module. No pending branch is imported.
The frozen Base supplies graph_range, product, pair, subset, membership
agreement and extensionality. The private projection has no official
Base status. All previous holds remain. There is no typed integration,
independent certification, individual Kernel certificate, item or
article credit, or change to pins, axioms, Kernel or TCB.

## Isolated comparison

| Input | Revision or SHA-256 |
| --- | --- |
| MML parent | `6d00c7bc19892fb449888031d4f12c8abbd1de57` |
| Frozen Base | `966bd357269e7e20ad62211fa444f634ef034749` |
| Base #22 comparison | `7ac2f1efe5be6ce1f883e50004ff6496d9ac822a` |
| Supplied processor revision | `b909a5faba5cb31877c17e0d6f6359db3972eb55` |
| Prebuilt cargo-mizar | `d4f752059d3ae98b2dff32e336921e0898db7e2ed8a49cb0fcd8860c8b4df03d` |
| Exact prefix, 5,760 bytes | `6931cb580fab4282d17619e2b790650a61ec4441268db94436087d1fe9383a5a` |
| New fragment, 8,530 bytes | `a3bc268b46b802288ce796f6afa80ae9529bffc8104db7b020a0fff8e093d1fd` |
| Combined entry, 14,290 bytes | `535b7e3072755f9c1cebff581c062b6f49b2660096b93e71c0ff222c10287071` |

The fresh package contained one top-level `src/converse.miz`, the prefix
followed byte for byte by the fragment. The fragment depends on that
prefix. The package used a copied lock, the frozen path dependency, fresh
target and temporary directories, CPU 7, one job, 55 CPU seconds, 2 GiB
address space and no core dump.

    /usr/bin/timeout --signal=TERM --kill-after=1s 59s cargo-mizar mizar verify --locked --offline --message-format json

Trial 01 ran on 2026-12-26 from 21:46:03.982125 to 21:46:04.435070 UTC.
Exit 0, JSON success true, error null, empty stderr, 277 measured inputs
unchanged. No repair or prior trial replay. This is aggregate acceptance
of the combined entry. The local evidence under `../evidence/converse`
includes exact inputs, command paths, raw streams, times and hashes.
