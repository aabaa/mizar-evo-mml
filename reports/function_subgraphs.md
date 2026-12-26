# Function subgraphs and their domains

Three isolated native comparisons passed against MML 5.106.1517.
GRFUNC_1 T1 and T3 passed with their original conclusions. The third
comparison proves the defining edge characterization of T23 and T34
with a constructed domain. A separate attempt to identify the concrete
intersection by set equality stopped unproved.

## Statements and guards

The [source inventory](../doc/design/first100/items-01-25.tsv) preserves
canceled slots. The article reserves objects and Functions at GRFUNC_1
A26 and A27, lines 30–31. The table gives inclusive original source and
abstract lines. Each item links to its inventory row.

| Item | Source / abstract | Accepted statement |
| --- | --- | --- |
| [GRFUNC_1 T1](../doc/design/first100/items-01-25.tsv#L1236) | 33–34 / 29–30 | [FunctionSubgraph](../mathematics/set_theory/functions/subgraph.miz) proves that every set G ⊆ F is a Function when F is a Function. |
| [FUNCT_1 A549](../doc/design/first100/items-01-25.tsv#L1187) | 2537–2539 / 549 | The single-valuedness conclusion of T1 proves this coherence proposition. No cluster was installed. |
| [GRFUNC_1 T3](../doc/design/first100/items-01-25.tsv#L1238) | 64–80 / 36–37 | [EqualDomainExtension](../mathematics/set_theory/functions/rigidity.miz) proves F = G for Functions F ⊆ G with dom F = dom G. |
| [GRFUNC_1 T23](../doc/design/first100/items-01-25.tsv#L1260) and [T34](../doc/design/first100/items-01-25.tsv#L1273) | 348–367 / 98–99 and 534–546 / 158–159 | [SubgraphRestriction](../mathematics/set_theory/functions/recovery.miz) constructs D = dom G and proves the D11 law for G as the restriction of F to D, for Functions G ⊆ F. One comparison covers the common characterization. |

[RELAT_1 D1](../doc/design/first100/items-01-25.tsv#L798) and A41
(lines 34–36 and 45) require every member of a Relation to be an ordered
pair of objects. [FUNCT_1 D1](../doc/design/first100/items-01-25.tsv#L1057)
and A45 (34–36 and 54) require a Function to be such a Relation and
make the second coordinate unique at each key. All three public
statements expand these tests. T1 derives both tests for G from subset
inclusion. T3 and the restriction characterization retain them for both
graphs. No finite carrier, totality, nonemptiness, chosen value, supplied
domain or bound on coordinates is assumed.

For T3, take any pair (x,y) in G. Domain equality supplies an edge
(x,z) in F. Inclusion puts it in G, where single-valuedness gives y = z.
Every member of G has this form, so G ⊆ F. Agreement on all objects
then gives equality by Base extensionality. Without the Relation guard,
adjoining the nonpair ∅ could leave all edge tests unchanged. Without
single-valuedness, adding a second output at an existing key would
preserve the domain of a proper extension.

For T23 and T34 the inclusion runs in the other direction. The theorem
proves the following two laws for **one** set D.

    x ∈ D       ⇔  ∃ y (x,y) ∈ G
    (x,y) ∈ G   ⇔  x ∈ D and (x,y) ∈ F

For the reverse direction of the second law, an existing edge (x,z)
of G transfers to F. Its output must equal y. Both proofs use
z ∈ {z,z} only inside the witness argument. The unordered pair law
establishes this for every object z. No value operator is needed.

The first law is [XTUPLE_0 D12](../doc/design/first100/items-01-25.tsv#L332)
(lines 354–383), named dom by RELAT_1 A105. The second is
[RELAT_1 D11](../doc/design/first100/items-01-25.tsv#L884) (1068–1092).
Because G is a Relation, [D11 uniqueness](restriction.md) mathematically
identifies G with F restricted to dom G. T23 and T34 state that equality
in opposite directions, with local labels Th21 and Th32. The accepted
entry ends at the two displayed laws. The additional comparison of
F ∩ (dom G × rng F) with G failed twice. There is no accepted combined
derivation of that explicit equation or separate credit for the reverse
orientation.

## Sources and dependency boundary

The [release lock](../provenance/mml-source.lock.json) fixes Mizar
8.1.15 / MML 5.106.1517 and archive SHA-256
`2ca6aa03a8a19aa1d96e4d80c15e32b59bd789c9aff7b0ca9168834c468e8637`.
The local archive and the selected sources and abstracts matched the
[inventory](../doc/design/first100/articles.tsv). GRFUNC_1 came directly
from its saved mizshare member. The supplied RELAT_1, RELAT_2 and
FUNCT_1 were byte-identical to the archived sources. RELAT_2 has no
proof role. All original reference bytes remain outside the MIT corpus.

| Article | Source bytes | Source SHA-256 |
| --- | ---: | --- |
| GRFUNC_1 | 14,165 | `8db228da50ab9684e0cec8e2755edd1e1ff1dc87747303165011d42ec478bdeb` |
| FUNCT_1 | 81,415 | `9a61e41d3f4b33e56a1f0195448bb9826f75552e0289cc2dee79dc766150c222` |
| RELAT_1 | 68,025 | `bb589ca43c0846d48e7184960168b4fad73863f3eed2c599eaca682144a4c951` |

Each successful package had one entry. Concatenate the unchanged
[Base #22 proof](https://github.com/aabaa/mizar-evo-base/blob/7ac2f1efe5be6ce1f883e50004ff6496d9ac822a/foundation/src/bounded_inverse.miz),
[MML #25 fragment](https://github.com/aabaa/mizar-evo-mml/blob/01a93e5338658888aebb7b39fdf43997ae8c0295/mathematics/set_theory/relations/converse.miz),
[MML #26 construction](../mathematics/set_theory/relations/restriction.miz)
and exactly one linked function fragment, without separators. The first
three together are the accepted 20,760-byte entry with SHA-256
`c8af3b75ee70e624f1e98b810c45dc0512640923f2d1dc6d909628748f0af4d8`.
Saved source, receipt, package and result hashes were checked before
reuse. No prior entry was run alone.

The proofs use the existing private pair_graph and single_valued tests
and, where needed, firsts. The latter remains a comparison description
with the exact domain law. This work adds no projection constructor or
proof of general Replacement. The new fragments depend on the frozen
Base pair, subset, range and extensionality support. They do not invoke
the inverse theorems, function evaluation or any stopped comparison.

The saved MML #24–26 and Base #19–28 sources and reports were reviewed.
The two-edge and constant graphs specialize their inputs. The bounded
relation constructors, family operations and square restrictions supply
no assumed subgraph equality. The local AG comparisons, including the
Formal graph representation with its carrier guards, supply no imports
or admission. These native arguments use graph witnesses directly,
independently of the original proof citations to evaluation. The
[article dependencies](../doc/design/first100/dependencies.tsv) and
[planning DAG](../docs/tasks/mizar-evo-mml-dag.json) remain unchanged.
X-STD, S-REFINE and S-DEPS verification and G2 are outside these runs.

## Isolated comparisons

| Component | Revision or SHA-256 |
| --- | --- |
| Historical MML | `6d00c7bc19892fb449888031d4f12c8abbd1de57` |
| Local candidate parent | `bfd625cc4ec77e01dc4aa8ca8d88b601fd812641` |
| Frozen Base | `966bd357269e7e20ad62211fa444f634ef034749` |
| Supplied processor | `b909a5faba5cb31877c17e0d6f6359db3972eb55` |
| Fixed executable | `d4f752059d3ae98b2dff32e336921e0898db7e2ed8a49cb0fcd8860c8b4df03d` |
| T1 entry | `ca5d6cf3cb47196876e4722e7c0d126bed9409cac4bf7b89febd150fc43b016c` |
| T3 entry | `5814310a39103f242d3b6fd9648c27a2071a2da79179bca56fec47f85b95e0a9` |
| T23/T34 characterization entry | `beffa9a33c31e8e8eeac7deefce96728e71e5a1ce7bee5ff4fb5c9680a2b3fde` |

Each fresh package used the unchanged lock and frozen Base path,
private target and temporary directories, CPU 4, one job, 55 CPU
seconds, 2 GiB address space and zero core size. The command used the
fixed executable by absolute path.

    /usr/bin/timeout --signal=TERM --kill-after=1s 59s cargo-mizar mizar verify --locked --offline --message-format json

| Group | Trial | UTC on 2026-12-26 | Exit | Outcome |
| --- | --- | --- | ---: | --- |
| Evaluation | 01 | 22:54:58.182555–22:54:58.706457 | 1 | Source unsupported or inconsistent |
| Evaluation | 02 | 22:55:58.905507–22:55:59.455394 | 1 | Unproved, stopped |
| Nested | 01 | 22:57:09.360807–22:57:09.906289 | 1 | Unproved |
| Nested | 02 | 22:57:57.207220–22:57:57.775668 | 1 | Unproved, stopped |
| Subgraph | 01 | 22:58:56.035770–22:58:56.550670 | 1 | Unproved |
| Subgraph | 02 | 22:59:22.224005–22:59:22.756598 | 0 | Accepted |
| Recovery | 01 | 22:59:58.138053–22:59:58.685550 | 0 | Accepted |
| Identification | 01 | 23:01:02.684732–23:01:03.380724 | 1 | Unproved |
| Identification | 02 | 23:01:30.797395–23:01:31.498511 | 1 | Unproved, stopped |
| Rigidity | 01 | 23:02:17.481541–23:02:18.042929 | 0 | Accepted |

All ten entries were distinct with unchanged measured inputs and empty
stderr. Each success returned JSON success true and error null. The
first failure returned `subset.source.unsupported_or_inconsistent`.
All other failures returned `kernel.theorem.unproved` without a step
location. T1 passed after specializing the two inclusion implications
separately. The stopped groups cover FUNCT_1 D2/T1, RELAT_1 T71/T79
and the explicit identification above. No T47–50 or T51 comparison
is claimed. No stopped source was reused. Earlier stops, including
RELAT_1 D13/D14 and general union, remain closed.

Local evidence under `../evidence/values/` includes raw packages, streams,
timestamps, exits, hashes, patches and the review and audit records.
A separate finite check enumerated 256 partial functions on four keys
and three possible outputs, covering 2,401 inclusions and 28,812 edge
tests. It contributes no proof credit.

These are aggregate comparator results on local candidates. Official
imports, pins, Kernel, TCB, axioms and item and article credit remain
unchanged. There is no independent Kernel certification or merge.
