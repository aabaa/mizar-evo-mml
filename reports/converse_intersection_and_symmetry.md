# Converse, intersection and symmetry

Two original conclusions passed separate local comparisons on dev2.
Both prove equality of sets for arbitrary Relations using the concrete
converse from the earlier D7 comparison. No converse, domain, product
bound, functionality or nonemptiness is assumed.

| Original item | Source / abstract lines | Native conclusion |
| --- | --- | --- |
| [RELAT_1 T22](../doc/design/first100/items-01-25.tsv#L832) | 470–478 / 183–184 | [ConverseIntersection](../mathematics/set_theory/relations/converse_intersection.miz#L3) proves (P ∩ R)ᵀ = Pᵀ ∩ Rᵀ. |
| [RELAT_2 T13](../doc/design/first100/items-01-25.tsv#L1306) | 408–439 / 147–148 | [ConverseSymmetry](../mathematics/set_theory/relations/converse_symmetry.miz#L13) proves that R is symmetric iff R = Rᵀ. |

## Correspondence and guards

The [release lock](../provenance/mml-source.lock.json) identifies Mizar
8.1.15 and MML 5.106.1517. The local 55,941,120-byte archive matched
SHA-256 `2ca6aa03a8a19aa1d96e4d80c15e32b59bd789c9aff7b0ca9168834c468e8637`.
The sources and abstracts extracted from mizshare matched the
[article inventory](../doc/design/first100/articles.tsv#L14) for all
11 articles checked. The original bytes stay in separate GPL reference
evidence. Line ranges include both endpoints and numbers retain canceled
slots. The local label Th6 in RELAT_2 is T13.

[RELAT_1 D1, A41 and A44](../doc/design/first100/items-01-25.tsv#L798)
and [RELAT_2 A26 and A27](../doc/design/first100/items-01-25.tsv#L1276)
require each member of each input Relation to be an ordered pair of
objects. Coordinates can coincide. Base represents (x,y) as {{x,y},{x}}.
By [XTUPLE_0 D12 and D13](../doc/design/first100/items-01-25.tsv#L332)
and RELAT_1 A105 and A112, firsts(R) and graph_range(R) select the
objects occurring as first and second coordinates respectively.

For [RELAT_1 D7](../doc/design/first100/items-01-25.tsv#L829), write Rᵀ
for reverse_cut on the product of graph_range(R) and firsts(R), with
source R. Membership requires the product test and a witness (x,y) in R
whose reversal is the object in question. This same edge establishes
both product bounds. Every member is a pair and (a,b) belongs exactly
when (b,a) belongs to R. This is the original Relation converse.
Its earlier involution and projection identities supply neither new law.

For T22, P ∩ R is a Relation since each member already belongs to P.
An edge of the intersection reverses into both converses. Conversely,
if an object belongs to both converses, the two ordered pairs presenting
that object have identical coordinates. The same original edge therefore
belongs to both inputs. The proof compares membership on all objects,
then applies Base extensionality. Separate range witnesses would not
suffice. For instance, {(0,2)} and {(1,2)} have the same range but no
common edge.

For T13, [field_symmetry](../mathematics/set_theory/relations/converse_symmetry.miz#L3)
expands [RELAT_2 D11](../doc/design/first100/items-01-25.tsv#L1288) and [D3](../doc/design/first100/items-01-25.tsv#L1280).
Both endpoint tests are present. Each expands membership of the
[RELAT_1 D6 field](../doc/design/first100/items-01-25.tsv#L823) into
domain or range membership by XBOOLE_0 D3. An edge witnesses its own
endpoints, so symmetry reverses it. For the forward implication the
Relation guard decomposes each original member and the product bound
decomposes each converse member. This gives both inclusions on all
objects. For the reverse implication set equality puts each edge in the
converse and the D7 test gives the reversed edge. Without the Relation
guard, {∅} satisfies the symmetry test vacuously but has empty converse.

## Exact comparison inputs

| Component | Revision or SHA-256 |
| --- | --- |
| Historical MML | `6d00c7bc19892fb449888031d4f12c8abbd1de57` |
| Local parent, order 292 | `0ec639687fc6bd7682dfb0accc0f959f7bb9b3ef` |
| Frozen Base | `966bd357269e7e20ad62211fa444f634ef034749` |
| Supplied processor revision | `b909a5faba5cb31877c17e0d6f6359db3972eb55` |
| Measured comparator | `d4f752059d3ae98b2dff32e336921e0898db7e2ed8a49cb0fcd8860c8b4df03d` |
| T22 entry | `4b899f50af0c3feb65da6dbda927f27a247afc4a55b4bf178021ff718442b71b` |
| T13 entry | `bc62997dc3e3468bb5ee5bb1122854cf9c3764d9f6de02c287f2b07d999fb80c` |

Each passing entry concatenates the unchanged Base #22 bounded_inverse.miz,
MML #25 converse.miz and exactly one linked fragment, without separators.
The first two files match the accepted 14,290-byte, 354-line entry
with SHA-256 `535b7e3072755f9c1cebff581c062b6f49b2660096b93e71c0ff222c10287071`.
The saved receipt and successful output were checked. The fragment
theorems occupy linked lines 357–423 and 367–521 respectively.
No established entry was run alone.

These are aggregate checks of the original conclusions conditional on
the comparator's treatment of the existing projection and bounded cut
descriptions and frozen Base constructors. The proofs add no description
of a set and make no claim to have derived Replacement or general union.
The [dependency inventory](../doc/design/first100/dependencies.tsv) and
[planning DAG](../docs/tasks/mizar-evo-mml-dag.json) match the frozen
history. X-STD, S-REFINE, S-DEPS and G2 were outside the checks. Prior
AG comparisons supplied no premises. No official import, registration,
independent Kernel certificate, item, article or qualification credit
follows. Pins, Kernel, TCB, axioms and HOLD remain unchanged.

## Comparison record

Each private one-entry package used the unchanged lock, frozen Base
path, fresh target and temporary directories, CPU 4, one thread and job,
55 CPU seconds, 2 GiB address space and zero core size. The command
used the absolute path of the supplied executable.

    /usr/bin/timeout --signal=TERM --kill-after=1s 59s cargo-mizar mizar verify --locked --offline --message-format json

| Item | Trial | UTC on 2026-12-26 | Exit | Result |
| --- | --- | --- | --- | --- |
| ORDINAL1 T17 | 01 | 23:21:52.273481–23:21:52.799171 | 1 | Unproved |
| ORDINAL1 T17 | 02 | 23:22:08.385706–23:22:08.905196 | 1 | Source |
| ORDINAL1 T21 | 01 | 23:22:21.378708–23:22:21.901191 | 1 | Source |
| ORDINAL1 T21 | 02 | 23:22:34.347762–23:22:34.852402 | 1 | Unproved |
| FUNCT_1 T7 | 01 | 23:23:18.624221–23:23:19.183672 | 1 | Unproved |
| FUNCT_1 T7 | 02 | 23:23:37.802542–23:23:38.371791 | 1 | Unproved |
| RELAT_1 T22 | 01 | 23:24:35.608265–23:24:36.058556 | 0 | Passed |
| RELAT_2 T13 | 01 | 23:25:25.008781–23:25:25.508067 | 0 | Passed |
| RELAT_1 T19 | 01 | 23:25:42.553535–23:25:42.946461 | 1 | Unproved |
| RELAT_1 T19 | 02 | 23:25:55.283204–23:25:55.689510 | 1 | Source |
| ORDINAL1 A88, ORDINAL1 A98 | 01 | 23:26:04.473641–23:26:04.611517 | 1 | Unproved |
| ORDINAL1 A88, ORDINAL1 A98 | 02 | 23:26:20.347912–23:26:20.509389 | 1 | Source |
| RELAT_2 A176 | 01 | 23:27:04.857275–23:27:05.443329 | 1 | Source |
| RELAT_2 A176 | 02 | 23:27:29.656794–23:27:30.206169 | 1 | Source |

Each entry was distinct. All measured inputs were unchanged and stderr
was empty. Both passes returned JSON success true and error null.
Source denotes `subset.source.unsupported_or_inconsistent` and
Unproved denotes `kernel.theorem.unproved`. Neither diagnostic located
a proof step. Each failed group stopped after one repair. No part of a
failed package is counted.

* ORDINAL1 T17 and T21 expanded successor membership. T17 split the
  two ordinal clauses on repair. T21 replaced a quantified assumption
  block with direct unfolding of the ordinal and subset definitions.
* FUNCT_1 T7 tried to identify graphs with equal domains and a common
  singleton range. Its repair isolated the projection equations and
  compared outputs without evaluation.
* RELAT_1 T19 tried to bound the field of an intersection. The repair
  split the first and second projection arguments.
* ORDINAL1 A88 and A98 tested singleton coherence together. The repair
  used Base emptiness and separated the equality and inclusion steps.
* RELAT_2 A176 tried to derive symmetry of the intersection from the two
  successful fragments together. Its repair used the T13 definition
  and direct edge witnesses. Both entries failed at source intake.

The [previous ordinal report](ordinal_sequences_and_squares.md) records
the accepted ORDINAL1 T10, T30–32 and WELLORD1 T18–20 comparisons.
ORDINAL1 T33 and WELLORD1 T5, T12, T17, T21–22 remain stopped.
The [function](function_subgraphs.md) and [restriction](restriction.md)
results retain their original scope. All existing stops remain, including
evaluation, nested restriction, explicit subgraph identification,
RELAT_1 D13 and D14, general union and the earlier strict order, path,
asymmetry, comparability, loop and stronger existence comparisons.

The separate author packet under `../evidence/author/` contains the
manifest, original and native maps, raw packages and streams, receipts,
repair diffs and parent patch. An auxiliary check with Kuratowski pairs
tested all 262,144 ordered pairs of three-point relations for T22 and all
512 relations for T13, including 64 symmetric relations. It contributes
no proof credit.
