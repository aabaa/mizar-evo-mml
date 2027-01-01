# Draft · Composition and source restriction of relations

Five RELAT_1 originals passed separate first comparisons on 1 January
2027 JST. Each file contains one theorem. The central distinction is
where the restriction acts on a path x → y → z. Restricting the first
factor tests x, so the test can move to the composite. Restricting the
second factor tests y, which can disappear when forming the composite.

| Fixed index | Source / abstract lines | Native result | Indexed local references | Exit | Wall time |
| --- | --- | --- | --- | ---: | ---: |
| [T30](../doc/design/first100/items-01-25.tsv#L842) | 607–616 / 222–223 | [Enlarge the first factor](../mathematics/set_theory/relations/composition_first_inclusion.miz) | D8 | 0 | 0.16 s |
| [T31](../doc/design/first100/items-01-25.tsv#L843) | 618–627 / 225–226 | [Enlarge both factors](../mathematics/set_theory/relations/composition_joint_inclusion.miz) | D8 | 0 | 0.17 s |
| [T63](../doc/design/first100/items-01-25.tsv#L892) | 1152–1153 / 395–396 | [Drop a source test](../mathematics/set_theory/relations/composition_restricted_start.miz) | T30, T59 | 0 | 0.14 s |
| [T64](../doc/design/first100/items-01-25.tsv#L893) | 1155–1156 / 398–399 | [Drop a middle test](../mathematics/set_theory/relations/composition_restricted_middle.miz) | T29, T59 | 0 | 0.14 s |
| [T83](../doc/design/first100/items-01-25.tsv#L915) | 1416–1440 / 468–469 | [Move the source test in both directions](../mathematics/set_theory/relations/composition_source_restriction.miz) | D11, D8 | 0 | 0.16 s |

## Correspondence

[A26, D1, A41 and A44](../doc/design/first100/items-01-25.tsv#L797)
make X an arbitrary set and P, Q, R, S arbitrary relations. The native
guards require every member of each relation to be an ordered pair of
objects. All coordinates are objects. Empty inputs, coincident coordinates
and multiple successors are allowed. No domain bound, matching carriers,
totality or single-valuedness is assumed.

Write AB for the composite traversing A first, then B. For this report
A[X] denotes restriction to sources in X. [D8 and A204](../doc/design/first100/items-01-25.tsv#L835)
give an edge from x to z in AB exactly when some y connects the two edges.
[D11](../doc/design/first100/items-01-25.tsv#L884) retains an edge in A[X]
exactly when it belongs to A and x belongs to X. Both operations return
relations. Thus [D3](../doc/design/first100/items-01-25.tsv#L812) reduces
inclusion to edge transfer and [D2](../doc/design/first100/items-01-25.tsv#L804)
reduces equality to the two transfers.

In each implication an existential path on the input side is opened at
an arbitrary middle object y. This uses (∃y H(y)) ⇒ K iff
∀y (H(y) ⇒ K) when y is absent from K. A source test is independent of
y and can enter that existential. Each output path binds a fresh t.
The proof chooses y for t. The statement permits any successful t.

- **T30.** Given P ⊆ Q, prove PR ⊆ QR. Specialize inclusion at (x,y).
  The second edge remains in R.
- **T31.** Given P ⊆ R and Q ⊆ S, prove PQ ⊆ RS. Specialize the
  two inclusions at (x,y) and (y,z). Both conclusions use the same y.
- **T63 and T64.** For every X, R[X]P ⊆ RP and PR[X] ⊆ PR, respectively.
  [T59](../doc/design/first100/items-01-25.tsv#L888) supplies the mathematical
  link to first- and second-factor monotonicity. The native proofs simply
  retain both edges after forgetting x ∈ X or y ∈ X, respectively.
- **T83.** For every X, (PR)[X] = P[X]R. Forward, attach the source test
  to the first edge. Backward, retain the source test alongside the
  unrestricted path. The second direction recovers more than T63.

For P containing only (0,1) and R only (1,0), X = {0} keeps the path
through the first factor and removes it through the second. X = {1}
interchanges those outcomes. T83 therefore cannot move an arbitrary
middle test to the source.

## Scope and exclusions

The offline screen covered the parent, available MML and Base histories,
working sources, saved comparisons and stops. Its 556 distinct headers and
702 other records include the entire preceding screen. [T29](../doc/design/first100/items-01-25.tsv#L841)
enlarges only the second factor. Reversing an ordered path requires more
than renaming variables. T31 includes T30 as a specialization with the
second factor unchanged. T27 and T28 concern projection equality under
coverage. T33 compares intersections. FUNCT_1 T70 tests a single graph
against a target set, and T99 and T100 impose function conditions and
additional image or preimage tests. T163 concerns equality of composite
domains. None was run or imported.

The D12 range restriction branch stays aside, including T84–T89.
T90 would also reproduce T64's middle test after expansion. All earlier
exclusions stand, including set families, union, difference, inverse,
RELAT_1 T34, A124, FUNCT_1 T110, BINOP_1 T19 and MCART_1 T34/T54.
XBOOLE_1 T68 remains on hold as the contrapositive of stopped T67.
T69/T74/T75/T77, ZFMISC_1 T104/T108 and XTUPLE_0 T8/T24/T10/T32/T16/T40
are excluded from this group.

## Locked comparison record

[MML #3](https://github.com/aabaa/mizar-evo-mml/issues/3#issuecomment-8269080920)
and [processor #30](https://github.com/aabaa/mizar-evo/issues/30#issuecomment-8269103864)
govern this Draft. Parent `6d00c7bc19892fb449888031d4f12c8abbd1de57`.
Checked the [release lock](../provenance/mml-source.lock.json), first 100
names, [RELAT_1 by Edmund Woronowicz](../doc/design/first100/articles.tsv#L14),
member hashes, fixed spans, reservations, definitions and full theorem
clauses in both files for Mizar 8.1.15 / MML 5.106.1517.

| Input | SHA-256 |
| --- | --- |
| archive.tar | `2ca6aa03a8a19aa1d96e4d80c15e32b59bd789c9aff7b0ca9168834c468e8637` |
| mizshare.tar.gz | `53873cb4336200642f1927f8c2bb4a5307ad015ea95e1940f89af639ef272622` |
| ./mml/relat_1.miz | `bb589ca43c0846d48e7184960168b4fad73863f3eed2c599eaca682144a4c951` |
| ./abstr/relat_1.abs | `f3529cc88d24b7fb6024d4e4a03a1a64acc44c5a6004bdc6afc30c96a32216c3` |
| Base relations | `2ccec4aa046dedb0b3b47b67d0a38837c4a8694687466b7fef136a72fc0031ae` |
| Base subset | `5981a51bd130df2239ca66040e84593e65c5db8c806b26c44700c142f78c1f27` |
| Prebuilt dev1 cargo-mizar | `d4f752059d3ae98b2dff32e336921e0898db7e2ed8a49cb0fcd8860c8b4df03d` |

Base `26a2ba810460922ecd94ccf0ed925c7df26ff093` supplied relations for
[ordered pairs](../doc/design/first100/items-01-25.tsv#L13) and, for
T30/T31 only, subset for [inclusion](../doc/design/first100/items-01-25.tsv#L8).
The comparison proves the exact edge formulations. It adds no composition
or restriction constructor and assumes no supplied output graph.

For the [six-atom limit](https://github.com/aabaa/mizar-evo/blob/b909a5faba5cb31877c17e0d6f6359db3972eb55/crates/mizar-kernel/src/checker.rs#L5458-L5501),
specialization uses one universal and two membership atoms. Transferring
both edges uses at most four memberships. T83 combines at most three
memberships and two quantified formulas. Closing T31 uses at most four
relation guards and two copies of the path universal. T83 uses two guards
and two copies of each direction. These are static bounds per inference.

Processor `b909a5faba5cb31877c17e0d6f6359db3972eb55` ran
`cargo-mizar mizar verify --locked --offline --message-format json`
once per isolated package after locked offline metadata checks. Each had
one theorem file, an empty Rust library, local Base only and fresh home,
Cargo, target and temporary directories. CPU 4, one job, 55 CPU seconds,
59 wall seconds and 2 GiB address space per process. No build, solver,
network, retry or previous result replay.

The local bundle `../relation-composition-evidence.tar.gz` has SHA-256
`a13427cd3963a608dcda1f76795038b2225eb05ba3c38c9eac09a8bda3090c1b`.
It preserves source checks, the historical screen, frozen inputs, commands,
timings, exits and both streams. Saved records match the delivered files
byte for byte, with one success record and empty stderr per verification.
A supplementary two-point check covered 72,704 assignments across the
five laws. Independent review remains open. No formal admission, article
credit, pin, signature, axiom, Kernel or TCB change follows.
