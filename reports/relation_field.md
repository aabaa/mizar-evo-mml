# Draft · The diagonal and the square of a relation’s field

Three originals passed their first standalone comparisons on 1 January
2027 JST. The only input in each is an arbitrary relation R.

| Fixed index | Source / abstract lines | Native result | Exit | Wall time |
| --- | --- | --- | ---: | ---: |
| [RELAT_2 T1](../doc/design/first100/items-01-25.tsv#L1295) | 136–156 / 106–107 | [Field diagonal inclusion](../mathematics/set_theory/relations/field_diagonal_inclusion.miz) | 0 | 0.14 s |
| [RELAT_2 T2](../doc/design/first100/items-01-25.tsv#L1296) | 158–183 / 109–110 | [Field diagonal disjointness](../mathematics/set_theory/relations/field_diagonal_disjointness.miz) | 0 | 0.14 s |
| [WELLORD1 T23](../doc/design/first100/items-01-25.tsv#L1491) | 498–508 / 153–154 | [Restriction to the field](../mathematics/set_theory/orders/restriction_to_field.miz) | 0 | 0.17 s |

## One field, three tests

Write F for the set of points incident to an edge of R and Δ for the
diagonal on F. T23 says that intersecting R with F × F preserves R.
Inside that square, T1 characterizes reflexivity by Δ ⊆ R and T2
characterizes irreflexivity by Δ ∩ R = ∅.

The two diagonal tests can both succeed when R is empty. Both fail
when R has a loop at one endpoint of a nonloop edge and no loop at the
other. A single loop passes only the first test. A single nonloop edge
passes only the second.

[RELAT_2 A26–27](../doc/design/first100/items-01-25.tsv#L1276) and
[WELLORD1 A27–28](../doc/design/first100/items-01-25.tsv#L1453) use
[RELAT_1 D1 and A41](../doc/design/first100/items-01-25.tsv#L798).
Each header requires every member of R to be an ordered pair of objects.
There is no supplied carrier, projection, diagonal, order, function,
finiteness or nonemptiness assumption.

By [RELAT_1 D6](../doc/design/first100/items-01-25.tsv#L823),
[A105/A112](../doc/design/first100/items-01-25.tsv#L813),
[XTUPLE_0 D12–13](../doc/design/first100/items-01-25.tsv#L332) and
[XBOOLE_0 D3](../doc/design/first100/items-01-25.tsv#L20), membership
in F means having an outgoing **or** an incoming edge. This disjunction
keeps sinks as well as sources. All three files expand these tests and
import only `base.relations` for [ordered pairs](../doc/design/first100/items-01-25.tsv#L13).

### Diagonal membership

[RELAT_2 D9–10](../doc/design/first100/items-01-25.tsv#L1286) apply
[D1–2](../doc/design/first100/items-01-25.tsv#L1278) to F.
By [RELAT_1 D10](../doc/design/first100/items-01-25.tsv#L868),
a pair (x,y) belongs to Δ precisely when x belongs to F and x = y.

- **T1** uses [relation inclusion](../doc/design/first100/items-01-25.tsv#L812).
  At every x in F, a counterexample to inclusion would be a y equal
  to x with (x,y) absent from R. Substituting x for y and removing
  double negation gives the required loop at x.
- **T2** uses [disjointness](../doc/design/first100/items-01-25.tsv#L24),
  [intersection](../doc/design/first100/items-01-25.tsv#L21) and
  [emptiness](../doc/design/first100/items-01-25.tsv#L17). Any common
  member is a pair. At every x in F, a common edge exists there exactly
  when some y equals x and (x,y) belongs to R. Eliminating y gives the
  forbidden loop. This directly handles the emptiness and common-member
  steps indexed as RELAT_1 T37 and XBOOLE_0 T3.

Both are direct theorem checks. Equality elimination under the existential
makes the two universally quantified sides of each equivalence agree
up to bound variable names. Both directions remain in each header.

### Preserving the graph

[WELLORD1 D6](../doc/design/first100/items-01-25.tsv#L1476) intersects
the graph with a square. [RELAT_1 D2](../doc/design/first100/items-01-25.tsv#L804)
allows equality to be checked on pairs. The first implication drops the
square test. In the other direction, an edge (x,y) witnesses incidence
of x via y and incidence of y via x. Taking x and y as the coordinates in
[ZFMISC_1 D2](../doc/design/first100/items-01-25.tsv#L414) now places
that same pair in the square. This proves the needed instances of
[RELAT_1 T15](../doc/design/first100/items-01-25.tsv#L824) and
[ZFMISC_1 T87](../doc/design/first100/items-01-25.tsv#L516) locally.
Neither is imported or counted separately.

## Selection and limits

The offline screen covered 573 distinct theorem headers and 949 other
records, including the preceding 568 headers and 713 records. The screen
used available histories, local drafts, saved audits and stop reports.

RELSET_1 T16 starts from a rectangular bound and diagonal containment
and concludes projection coverage. RELAT_2 T3 concerns opposite edges
after diagonal deletion. T30 tests coverage of the whole square by both
orientations. Earlier Base work constructed diagonals and closures or
tested converse composites (B27). None supplies these two tests on R.
RELAT_2 T4 was set aside for proximity to T3, T12 uses a converse,
and T27 expands to the previously compared T31.

T23 tests one cut on the original field. WELLORD1 T12/T13 instead
project a cut onto an arbitrary test set. T17 transports transitivity,
and T21/T22 compare nested cuts. No such branch was reopened. Earlier
T14 and T18–20 concern strict segments, antisymmetry or repeated cuts.
The isomorphism, well-foundedness and extremum branches remain closed.

All prior exclusions stand, including the saved set, tuple, relation,
subset and graph groups, XBOOLE_1 T67/T68, MCART_1 T34/T54, RELSET_1
T18/T19/T5/T6, RELAT_1 T29/T34, D12 and T84–90, PARTFUN1 T37, A124,
FUNCT_1 T110, BINOP_1 T19, inverse, family, union and difference work.

## Comparison evidence

Scope follows [MML #3](https://github.com/aabaa/mizar-evo-mml/issues/3#issuecomment-8269080920)
and [processor #30](https://github.com/aabaa/mizar-evo/issues/30#issuecomment-8269103864).
Parent `6d00c7bc19892fb449888031d4f12c8abbd1de57`.
Checked the [release lock](../provenance/mml-source.lock.json),
the first 100 names in order, [ranks 16 and 18](../doc/design/first100/articles.tsv#L17),
both members of each target and supporting article, the full statements,
reserves and definition spans. Mizar 8.1.15 / MML 5.106.1517.
RELAT_2 by Edmund Woronowicz and Anna Zalewska, WELLORD1 by Grzegorz Bancerek.

| Input | SHA-256 |
| --- | --- |
| archive.tar | `2ca6aa03a8a19aa1d96e4d80c15e32b59bd789c9aff7b0ca9168834c468e8637` |
| mizshare.tar.gz | `53873cb4336200642f1927f8c2bb4a5307ad015ea95e1940f89af639ef272622` |
| ./mml/relat_2.miz | `307ed09fc210414715461906b59697b7cf3d894ace241f533625dd04d9da41ef` |
| ./abstr/relat_2.abs | `c53846311a7e6cfb5f2214557236866d5fcda5c729581310c0c69f4b36220abd` |
| ./mml/wellord1.miz | `dc60e1f08538a6427a1ff97fa16222a4fdaa447e633d0fe49f14993689ccb774` |
| ./abstr/wellord1.abs | `5c51adc575001b9a39bee0cb4db37821f2cff9c42724d8436b18a24756f8c0d3` |
| Base relations | `2ccec4aa046dedb0b3b47b67d0a38837c4a8694687466b7fef136a72fc0031ae` |
| Prebuilt dev1 cargo-mizar | `d4f752059d3ae98b2dff32e336921e0898db7e2ed8a49cb0fcd8860c8b4df03d` |

The [six-atom limit](https://github.com/aabaa/mizar-evo/blob/b909a5faba5cb31877c17e0d6f6359db3972eb55/crates/mizar-kernel/src/checker.rs#L5460-L5496)
was checked statically. T1 and T2 each have the relation guard and two
universal tests before simplification. T23's largest step, `Square`,
cites two existential facts for four existential alternatives after
the witness substitution reduces the pair equality to true. Each endpoint
step has one edge atom. Closing `Preserve` needs an edge and at most two
copies of the product test. The outer step has at most four universals
including the guard. Dropping the square needs only the edge and product
test alongside the two premises.

Processor `b909a5faba5cb31877c17e0d6f6359db3972eb55` and comparison
Base `26a2ba810460922ecd94ccf0ed925c7df26ff093`. After separate locked
offline metadata checks, each fresh package ran
`cargo-mizar mizar verify --locked --offline --message-format json`
once on CPU 4 with one job, isolated home, Cargo, temporary and target
directories, 55 CPU seconds, 59 wall seconds and 2 GiB address space.
Each run emitted one success record and empty stderr. No network, build,
solver, replay or retry.

The author checked the saved streams, manifests and byte identity of all
three delivered files. Supplementary checks compared each law with direct
set operations on all 65,536 four-point relations, 196,608 checks in total.
The local bundle `../field-laws-evidence.tar.gz` has SHA-256
`a0a7e5d29528d092089ba29305d89fa33fd687a7cf006d1d88d25c098297b802`.
Independent saved review is pending. No new definitions, axioms, formal
admission, pin, signature, Kernel or TCB changes, item or article credit.
