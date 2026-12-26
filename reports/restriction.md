# Row restriction of relations and functions

Two isolated native comparisons passed for MML 5.106.1517.
[RowRestriction](../mathematics/set_theory/relations/restriction.miz)
constructs the restricted graph and both domains.
[RowRestrictionUniqueness](../mathematics/set_theory/relations/restriction_uniqueness.miz)
compares arbitrary Relation candidates under the original edge test.
The image and preimage comparison stopped unproved.

## Correspondence

For any Relation R and any set X the first proof takes

    T = R ∩ (X × rng R)       D = firsts(R)       E = D ∩ X.

The sole guard on R says that each object in R equals some ordered pair
of objects. X may contain unused rows and may be empty. Every object in
T belongs to R and is therefore a pair. For every x,y the edge (x,y)
itself witnesses y ∈ rng R whenever (x,y) ∈ R. Pair injectivity then
removes the range test from the product test. No bound, graph T, domain,
choice of values or totality assumption is supplied.

The [item ledger](../doc/design/first100/items-01-25.tsv) counts canceled
slots. The rows below count its header. The source and abstract spans are
one-based, inclusive. Local labels Def9, Th51, Th53, Th55 and Th61 in
RELAT_1 refer respectively to D11, T57, T59, T61 and T67.

| Item and ledger row | Source / abstract lines | Native obligation |
| --- | --- | --- |
| [RELAT_1 D11](../doc/design/first100/items-01-25.tsv#L884) | 1068–1092 / 366–369 | T is a Relation. For all objects x,y, (x,y) ∈ T iff x ∈ X and (x,y) ∈ R. Any two Relations P,Q satisfying that test are equal. |
| [RELAT_1 T57](../doc/design/first100/items-01-25.tsv#L886) | 1105–1123 / 377–378 | For every object x, x ∈ E iff x ∈ X and x ∈ D. |
| [RELAT_1 T59](../doc/design/first100/items-01-25.tsv#L888) | 1128–1129 / 383–384 | T ⊆ R. |
| [RELAT_1 T61](../doc/design/first100/items-01-25.tsv#L890) | 1134–1143 / 389–390 | E = D ∩ X. |
| [RELAT_1 T67](../doc/design/first100/items-01-25.tsv#L896) | 1204–1227 / 407–408 | The same T equals R ∩ (X × rng R). |
| [FUNCT_1 A291](../doc/design/first100/items-01-25.tsv#L1124) | 1355–1362 / 291 | When R is a Function, T is Function-like. This is the coherence proposition of the cluster. |

RELAT_1 A26, D1, A41 and A44 (lines 30, 34–36, 45, 48) fix the
variables and Relation guard. A105 and A112 (216, 223) name the two
projections. XTUPLE_0 D12 and D13 (354–383 and 384–413) give their
membership tests on sets. The construction proves, for every object x,

    x ∈ D  ⇔  ∃ y (x,y) ∈ R          x ∈ E  ⇔  ∃ y (x,y) ∈ T.

Thus both witnesses have the exact domain laws. In particular no
assumption X ⊆ D is hidden in T61. With R = {(a,b)} and X = {a,c}
for distinct a,c, E contains a alone.

FUNCT_1 A26, D1, A45 and A53 (30, 34–36, 54, 76–77) make a Function
a Relation satisfying, for all objects x,y,z,

    (x,y) ∈ R and (x,z) ∈ R  ⇒  y = z.

Only the final implication in RowRestriction uses this extra hypothesis.
It transfers both edges to R. The same construction therefore works for
multivalued relations, and the original Function guard suffices for
A291. There is no evaluation operation, default value or registration.

In the uniqueness proof each member p of P has a decomposition (a,b)
with a ∈ firsts(P) and b ∈ graph_range(P), witnessed by p itself. The
common pair test transfers p to Q. Interchanging P and Q gives agreement
on all objects and Base extensionality gives equality. Neither candidate
comes with a product bound or subset premise. Dropping the Relation
guard on a competitor would allow an extra nonpair such as ∅.
Uniqueness is a separate comparison. Existence uses no candidate premise.

## Dependencies and provenance

The [release lock](../provenance/mml-source.lock.json) identifies Mizar
8.1.15 and archive SHA-256
`2ca6aa03a8a19aa1d96e4d80c15e32b59bd789c9aff7b0ca9168834c468e8637`.
The local archive, original members and abstracts were checked against
the lock and [inventory](../doc/design/first100/articles.tsv). The
supplied RELAT_1, RELAT_2 and FUNCT_1 sources matched the archive.
RELAT_2 contributes no proof dependency. Reference bytes stay outside
the native corpus.

| Article | Bytes | Source SHA-256 |
| --- | ---: | --- |
| RELAT_1 | 68,025 | `bb589ca43c0846d48e7184960168b4fad73863f3eed2c599eaca682144a4c951` |
| FUNCT_1 | 81,415 | `9a61e41d3f4b33e56a1f0195448bb9826f75552e0289cc2dee79dc766150c222` |

Each fragment follows the same verified 14,290-byte prefix in its own
single entry. Concatenate the unchanged
[Base #22 source](https://github.com/aabaa/mizar-evo-base/blob/7ac2f1efe5be6ce1f883e50004ff6496d9ac822a/foundation/src/bounded_inverse.miz),
the unchanged [order236 fragment](https://github.com/aabaa/mizar-evo-mml/blob/01a93e5338658888aebb7b39fdf43997ae8c0295/mathematics/set_theory/relations/converse.miz)
and **one** linked fragment above, without adding separators. The first
two files together match the accepted order236 entry, SHA-256
`535b7e3072755f9c1cebff581c062b6f49b2660096b93e71c0ff222c10287071`.
Its saved receipt, input hashes, raw results and Git source were checked
before reuse. No earlier entry was run alone.

The proofs use the prefix's private pair_graph and firsts and the
[frozen Base constructors](https://github.com/aabaa/mizar-evo-base/blob/966bd357269e7e20ad62211fa444f634ef034749/foundation/src/relations.miz),
subset, member agreement and extensionality. No new set description is
introduced in either accepted fragment. The projection descriptions
remain comparator dependencies. These proofs do not derive their general
existence from Replacement. The converse theorems are unused. Base #23
constructs a bounded domain and a selection using independent edge and
coordinate tests. Here the original Relation and X suffice. No Base #23
bound, earlier product identification or supplied domain is imported.

## Isolated verification

| Input | Revision or SHA-256 |
| --- | --- |
| MML parent | `6d00c7bc19892fb449888031d4f12c8abbd1de57` |
| Frozen Base | `966bd357269e7e20ad62211fa444f634ef034749` |
| Supplied processor revision | `b909a5faba5cb31877c17e0d6f6359db3972eb55` |
| Prebuilt cargo-mizar | `d4f752059d3ae98b2dff32e336921e0898db7e2ed8a49cb0fcd8860c8b4df03d` |
| Construction fragment | `1dc3e37965712922a657a83fffc534704f7d3b46efa2a562ab241a2ef953a99f` |
| Construction entry | `c8af3b75ee70e624f1e98b810c45dc0512640923f2d1dc6d909628748f0af4d8` |
| Uniqueness fragment | `b7c9bc6f8e804626ec87fbfff0b152f2eb7b9ce6d89a3002be4320beb3e20b11` |
| Uniqueness entry | `321c046f1d53331f166a3feaf59a4749ae8cba5355f9af71013cd7a7957bbafb` |

Each fresh package used the copied lock, frozen path dependency, fresh
target and temporary directories, CPU 7, one job, 55 CPU seconds, 2 GiB
address space and core limit zero. The command used the fixed executable.

    /usr/bin/timeout --signal=TERM --kill-after=1s 59s cargo-mizar mizar verify --locked --offline --message-format json

| Group | Trial | UTC on 2026-12-26 | Exit | Result |
| --- | --- | --- | ---: | --- |
| Images | 01 | 21:53:29.232078–21:53:29.745131 | 1 | Unproved |
| Images | 02 | 21:54:30.584173–21:54:31.136608 | 1 | Unproved, stopped |
| Construction | 01 | 21:55:39.179258–21:55:39.639882 | 1 | Unproved |
| Construction | 02 | 21:56:24.538359–21:56:25.033920 | 0 | Accepted |
| Uniqueness | 01 | 21:57:21.789311–21:57:22.235062 | 1 | Unproved |
| Uniqueness | 02 | 21:57:54.223840–21:57:54.697577 | 0 | Accepted |

Every failure returned `kernel.theorem.unproved` without locating a
step. Each group had one repair. Construction 02 exposes the domains
via the two quantified laws and verifies the intersection directly.
Uniqueness 02 separates shape from the edge test and instantiates both
inclusions pointwise. Both successes returned JSON success true and
error null. All six runs had empty stderr and 113 unchanged measured
inputs each.

The stopped group attempted RELAT_1 D13, T110–111, D14 and T131–132
(lines 1731–1784 and 2104–2157). Its image test requires a source in X
and its preimage test a value in Y, each on the same edge of R.
Projection of reversed cuts and then bounded filters both failed.
No part of either entry is counted or reused. No distribution, column
restriction, range pilot uniqueness or new D7/T20 result is claimed.

Local evidence under `../evidence/images` retains the inputs, receipts,
streams, timings, hashes, repair diffs and patches. A supplementary
finite check on three coordinates and an optional unused row covered
8,192 relation and selector cases, including 1,024 function cases and
4,194,304 candidate comparisons. It supplies no proof credit.

Acceptance is aggregate per entry. There is no integrated or independent
Kernel certification, official definition or cluster admission, pin,
axiom, Kernel, TCB, item or article credit change. All preceding stops
and holds remain, including T6, D10, T58, T53, T54, T89 and T115 in their
respective articles, general union and XTUPLE_0 T3, T5 and D7.
