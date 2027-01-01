# Draft · Common elements under inclusion and intersection

Four separately checked originals are proposed here. A fifth saved first comparison (T68) passed but is excluded under HOLD because it is mathematically equivalent to the contrapositive of the previously stopped T67. The saved author evidence and independent audit remain intact.
[MML #3](https://github.com/aabaa/mizar-evo-mml/issues/3#issuecomment-8269080920)
and [processor #30](https://github.com/aabaa/mizar-evo/issues/30#issuecomment-8269103864)
limit this work to comparison. No formal admission, new signature, pin,
downstream import approval or article credit follows.

## Statements and use

Write “meet” for sharing at least one object. All set arguments are arbitrary
subject only to the premises in the table. The line ranges give the complete
indexed source item and abstract, respectively.

| Original | Source / abstract | Premises | Conclusion | Native proof |
| --- | --- | --- | --- | --- |
| [T69](../doc/design/first100/items-01-25.tsv#L130) | 894–895 / 238–239 | A is inhabited and A ⊆ Y | A and Y meet | [SubsetOverlap](../mathematics/set_theory/boolean_sets/subset_overlap.miz) |
| [T74](../doc/design/first100/items-01-25.tsv#L135) | 980–989 / 253–254 | X and Y ∩ Z meet | X and Y meet | [OverlapProjection](../mathematics/set_theory/boolean_sets/overlap_projection.miz) |
| [T75](../doc/design/first100/items-01-25.tsv#L136) | 991–1000 / 256–257 | X and Y meet | X ∩ Y and Y meet | [IntersectionOverlap](../mathematics/set_theory/boolean_sets/intersection_overlap.miz) |
| [T77](../doc/design/first100/items-01-25.tsv#L138) | 1010–1024 / 262–263 | X and Y meet and X ⊆ Z | X and Y ∩ Z meet | [OverlapRestriction](../mathematics/set_theory/boolean_sets/overlap_restriction.miz) |

T74 and T77 together show precisely how the bound X ⊆ Z lets one test
overlap with Y inside Z. Only the reverse direction uses the bound. T75
retains Y when the first operand shrinks to the intersection. T69 keeps the smaller set as one operand. Each proof reuses the input object directly.

[XBOOLE_1 A26](../doc/design/first100/items-01-25.tsv#L58) fixes the set
variables. The nonempty type in T69 gives an object in A by
[XBOOLE_0 D1](../doc/design/first100/items-01-25.tsv#L17). The native
headers place the inclusions first and the existential premise inside the
implication. Both premises are required. No conversion from inequality
with the empty set is used.

The antonym at [A94](../doc/design/first100/items-01-25.tsv#L28) negates
[D7](../doc/design/first100/items-01-25.tsv#L24). We use the equivalent
[T4](../doc/design/first100/items-01-25.tsv#L39) intersection witness on
input and [T3](../doc/design/first100/items-01-25.tsv#L38) common object on
output. [D4](../doc/design/first100/items-01-25.tsv#L21) identifies the two
tests object by object. [TARSKI D3](../doc/design/first100/items-01-25.tsv#L8)
supplies the implication for each inclusion. These correspondences add no
MML imports. In particular T69 does not load T68 and T77 does not load T16.

## Scope and prior work

The offline screen covered the parent, locally available Git histories,
saved native inputs, reports and STOP records, including 541 distinct
header strings and 685 records. These are search counts, with variants
and failed attempts included. Independent audit found no prior-STOP objection to these four originals; T68 is excluded as described above.
Prior intersection bounds and associativity describe sets without an
inhabited input. XBOOLE_1 T84 retains a point through deletion under
disjointness. T77 instead requires inclusion and retains a point through
intersection. No complement or difference is introduced.

The empty-set and disjointness stops (XBOOLE_0 T7 and XBOOLE_1 T65/T67),
family, union, difference, inverse, RELAT_1 T34, A124, FUNCT_1 T110,
BINOP_1 T19 and other prior holds remain closed. The
[foundation and universe obligations](../mathematics/set_theory/boolean_sets/README.md#open-obligations)
remain open.

## Fixed inputs and checks

MML parent `6d00c7bc19892fb449888031d4f12c8abbd1de57`.
The [source lock](../provenance/mml-source.lock.json) and
[rank 4 inventory](../doc/design/first100/articles.tsv#L5) matched the local
Mizar 8.1.15 / MML 5.106.1517 distribution. SHA-256 values are over raw bytes.

| Input | SHA-256 |
| --- | --- |
| Distribution | `2ca6aa03a8a19aa1d96e4d80c15e32b59bd789c9aff7b0ca9168834c468e8637` |
| mizshare.tar.gz | `53873cb4336200642f1927f8c2bb4a5307ad015ea95e1940f89af639ef272622` |
| ./mml/xboole_1.miz | `6561c5eb6f3b401ff4520cb68d934981d1cc53ff97fb17930c56d2be08378fc6` |
| ./abstr/xboole_1.abs | `f294a9708f6aa9577ca4fad33e1d5a41a8cfffc9904c3f2983de87f7b2d5594e` |
| Base relations.miz | `2ccec4aa046dedb0b3b47b67d0a38837c4a8694687466b7fef136a72fc0031ae` |
| Base subset.miz | `5981a51bd130df2239ca66040e84593e65c5db8c806b26c44700c142f78c1f27` |
| Prebuilt cargo-mizar | `d4f752059d3ae98b2dff32e336921e0898db7e2ed8a49cb0fcd8860c8b4df03d` |

The six-file Base comparison subset came from
`5686bd5733c05520f8a81a61c43126ba437923dc`. T69 uses only
`SubsetDef`, T74 and T75 only `SetIntersectionDef`, and T77 both.
The [six-atom limit](https://github.com/aabaa/mizar-evo/blob/b909a5faba5cb31877c17e0d6f6359db3972eb55/crates/mizar-kernel/src/checker.rs#L4963-L5000)
applies per Boolean inference. T69 uses one inclusion and two memberships.
T74 projects from three memberships. T75 needs two memberships and at
most one defining law. T77 first derives membership in Z from the three
membership tests and one inclusion, then uses that fact separately.
Each final inference opens a single existential and applies a local
universal rule to that one member. These are static bounds.

## Isolated results

Processor `b909a5faba5cb31877c17e0d6f6359db3972eb55`. In each new
package, locked offline metadata resolved only Base and MML. Each
comparison used one new source, an empty Rust library, private home,
Cargo, temporary and target directories, CPU 4, one job, 55 CPU seconds,
59 wall seconds and 2 GiB address space. The prebuilt command was
`cargo-mizar mizar verify --locked --offline --message-format json`.
No build, solver, replay or retry ran.

| Run order | Exit | Wall seconds | Native SHA-256 |
| --- | --- | --- | --- |
| T74 | 0 | 0.14 | `0e39b58cefe0857312e6cc47ed346fbed1a29596e51db5463e505b9597b30401` |
| T75 | 0 | 0.13 | `c606630699182f6b6556edc5daed7ab1fdbdf9b916b945e166477b2c6627156b` |
| T77 | 0 | 0.15 | `ab60625710c1a67dd32fc94b678592121e46be439f988df8e509f8b47a84e418` |
| T69 | 0 | 0.10 | `9071d28358c3255f9cf00e1aa431162e062ef70138a474a5145719cb2b59e898` |

Each stdout was one package success record, SHA-256
`afc48738041d7bd38fbf66dbd3df24abc25ff6da99d6cf67048abfedf5dc97d7`.
All stderr streams were empty. A separate script re-read the source and
abstract, checked the clauses and compared each guard and result on
12,800 assignments over four points. Another audited the frozen inputs,
commands, streams, timestamps and delivered copies without replay.
These checks provide no independent proof certification.

The four proof blobs are byte-identical to the individually checked sources. The reduced candidate has not been rerun.

The local evidence bundle `xboole-overlap-evidence.tar.gz` outside the
checkout includes both member and span hashes, raw inputs, logs and audits.
Its SHA-256 is `370c2d2d2b5daad4ff51f5c5c6751030115afe546148bef1f54646d4365c8ca4`.
