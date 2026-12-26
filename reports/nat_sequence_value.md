# A natural-indexed sequence takes its values in its range

**NAT_1 T51 passed the fixed local comparison.** For a nonempty set X,
a sequence s of X and a Nat n, the original conclusion is `s.n in rng s`.
The [native proof](../mathematics/set_theory/orders/sequence_value.miz#L5)
exhibits a set y with [n,y] in s and y in the range. No value, graph
edge or range witness is an extra premise.

The [inventory item](../doc/design/first100/items-54-77.tsv#L1321)
is article 69, source lines 1373–1379 and abstract lines 447–448.
Numbers retain canceled slots. The three explicit dependencies are
ORDINAL1 D12, FUNCT_2 D1 and FUNCT_1 T3. The proof below expands their
relevant clauses. The local archive matched the [release lock](../provenance/mml-source.lock.json)
for Mizar 8.1.15 and MML 5.106.1517. The 20 checked source and abstract
pairs matched the [inventory](../doc/design/first100/articles.tsv#L70).

## Why the domain is the natural index set

* NAT_1 A37 (48–50) reserves n for Nat. ORDINAL1 A115, A388 and D12
  (185, 1439 and 1418–1420) make this a **set** in omega.
  Capitalized Number is an object by A114. NUMBERS A31 (41) names
  omega NAT.
* NAT_1 A424 (1315–1316) reserves X nonempty and s a sequence of X.
  A319 (1025–1026) expands this to Function of NAT,X. FUNCT_2 A52
  (88–89), PARTFUN1 A54 (148–149) and RELSET_1 A34 (37–38) require a
  Function-like Relation contained in NAT × X. SUBSET_1 A62 and
  ZFMISC_1 D1/D2 give the subset and product tests. FUNCT_2 D1
  (37–42) says NAT = dom s in this nonempty branch. Its empty-target
  branch is outside T51.
* Consequently the [sequence predicate](../mathematics/set_theory/orders/nat_sequence.miz#L6)
  substitutes dom s for NAT throughout, including in the product.
  The index clause n ∈ dom s is ORDINAL1 D12 with that same substitution.
  The [omega predicate](../mathematics/set_theory/orders/omega.miz#L12)
  checks D11 (1397–1400) on dom s itself. It contains the empty set,
  is a limit ordinal, and is included in every limit ordinal containing
  the empty set. Two sets meeting this test include each other by the
  minimum clause, hence are equal by TARSKI D3 and T2. This eliminates
  the name without positing a separate witness. The comparison proves
  no existence of omega or of a sequence.
* ORDINAL1 A64, D2–D4, A123 and A135 retain the set binders for
  transitivity, connectedness and ordinal comparison. D6 (774–775)
  says A = union A. Expanding TARSKI D4 (77–79) and extensionality
  tests membership on every object with a set witness Y in A.
  No general union constructor is introduced.

## Reading the graph

RELAT_1 D1/A41 and FUNCT_1 D1/A45 require pair shape for every member
and uniqueness of outputs at every key, using object coordinates.
RELAT_1 A105/A112 name XTUPLE_0 D12/D13 (354–356 and 384–386).
The first projection supplies an edge [n,y]. The edge itself witnesses
membership of y in the second projection, which proves the needed
instance of FUNCT_1 T3 (245–246) directly. The existential in the
accepted entry binds y as a **set**, retaining the result type of
FUNCT_1 D2 (137–153). The source uses TARSKI T1 there. The native
statement requires the set witness directly from the projection law.
No object was silently retyped in a term.

Since n is in the domain, D2 characterizes s.n by this edge. If z is
another result then [n,y] and [n,z] belong to s, so y = z by the
single-valued guard. This explains the existential translation without
requiring an evaluation function or assuming its existence. There is
no claim for a key off the domain or for general evaluation.

The earlier ORDINAL1 T30–32 comparisons concern **Sequence** with an
ordinal domain. NAT_1 fixes the whole domain to omega. FINSET_1 D1
instead asks for a listing whose domain is a **member** of omega.
Formal AB uses a transitive natural with extrema on nonempty subsets,
set-member guards and a graph on that natural. AG uses that predicate
for bounded carriers. Neither predicate, enumeration, arithmetic nor
any conversion from those results was used here.

## Reconstructing the comparison

Concatenate the following inclusive slices in order without separators.
The first four are unchanged local excerpts checked against successful
entries. The last three are new. The projection excerpt retains the
functional-coordinate justification for the first projection.

| Source | Source lines | Entry lines |
| --- | --- | --- |
| Base #21 bounded_composition.miz, existing Base imports only | 2–6 | 1–5 |
| MML #25 converse.miz, first coordinate and Relation test | 5–25 | 6–26 |
| [restriction.miz](../mathematics/set_theory/relations/restriction.miz#L3) | 3–10 | 27–34 |
| [sequence.miz](../mathematics/set_theory/orders/sequence.miz) | 1–10 | 35–44 |
| [omega.miz](../mathematics/set_theory/orders/omega.miz) | 1–15 | 45–59 |
| [nat_sequence.miz](../mathematics/set_theory/orders/nat_sequence.miz) | 1–9 | 60–68 |
| [sequence_value.miz](../mathematics/set_theory/orders/sequence_value.miz) | 1–8 | 69–76 |

| Component | Revision or SHA-256 |
| --- | --- |
| Frozen MML | `6d00c7bc19892fb449888031d4f12c8abbd1de57` |
| Local parent | `efea7ce41edcff1bf7eab6ae8de57d49a5cd9117` |
| Base | `966bd357269e7e20ad62211fa444f634ef034749` |
| Supplied processor revision | `b909a5faba5cb31877c17e0d6f6359db3972eb55` |
| Measured binary | `d4f752059d3ae98b2dff32e336921e0898db7e2ed8a49cb0fcd8860c8b4df03d` |
| Local archive | `2ca6aa03a8a19aa1d96e4d80c15e32b59bd789c9aff7b0ca9168834c468e8637` |
| Passing entry, 2669 bytes | `8bf0649a081bc9e3054bff5385146b7ac006e1388397b88165ea4662e9a56d00` |

Each package used the copied lock, a private target and temporary
directory, CPU 4, one thread and job, 55 CPU seconds, 2 GiB address
space and zero core size. The executable path was absolute.

    /usr/bin/timeout --signal=TERM --kill-after=1s 59s cargo-mizar mizar verify --locked --offline --message-format json

## Trials on dev2, 2026-12-26 UTC

| Item | First result | Sole correction | Final result |
| --- | --- | --- | --- |
| FINSET_1 T8 | Source | Explicit path witnesses and extensionality | Source |
| FINSET_1 A249 | Unproved | Specialize the projected edges and separate coordinate witnesses | Unproved |
| NAT_1 T51 | Source | Share the D11 domain and unfold both projections | **Passed** |
| NAT_1 T52 | Unproved | Recover the key and compare values at the key | Source |
| NAT_1 A499 | Unproved | Separate the product bound from the occupied row | Unproved |
| FINSET_1 D4 | Unproved | Separate value existence from finiteness | Source |
| NAT_1 A538 and A545 | Source | Isolate the output predicate for the two argument orders | Source |

T51 trial 02 ran 23:40:57.945385–23:40:58.172069, exit 0, JSON
success true and error null. Its first trial attempted a separate
minimum argument and explicit uniqueness. Neither is claimed as a
separate checked lemma. Source means `subset.source.unsupported_or_inconsistent`
and Unproved means `kernel.theorem.unproved`. Each failure exited 1
without a step location. All streams, inputs, times and hashes are in
`../evidence/author/`. All 14 entries were distinct. All six unsuccessful
groups stopped. No portion of a failed group receives credit.

This is an aggregate author comparison conditional on the fixed
processor's treatment of the projection descriptions and Base
constructors. No independent certificate, official import, registration,
article or qualification credit follows. The [DAG](../docs/tasks/mizar-evo-mml-dag.json)
and inventory, pins, axioms, Kernel, TCB, earlier stops and HOLD remain
unchanged. No build, installation, external retrieval, push or merge.
