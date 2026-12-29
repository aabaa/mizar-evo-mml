# SETFAM_1 T47 and T48 · Families of proper subsets

[Both proofs](../mathematics/set_theory/families/proper_subsets.miz)
passed together on the second comparison. For a family of subsets of X,
[D12](../doc/design/first100/items-01-25.tsv#L790) says precisely that X
is absent from the family. The empty set can be a member when X is nonempty.

* [T47](../doc/design/first100/items-01-25.tsv#L791) takes families F and G
  on any X, with X ∉ F and G ⊆ F. If X belonged to G, G itself would
  witness a subfamily of F containing X. Base `SubsetDef` would give X ∈ F.
  Hence X ∉ G. When X = ∅, the only eligible pair is F = G = ∅.
* [T48](../doc/design/first100/items-01-25.tsv#L793) takes a **nonempty** X
  and families A and B on X, each omitting X. At X, binary union membership
  expands to X ∈ A or X ∈ B. D12 rules out both alternatives. Neither
  family needs a member. For X = {0,1}, A = {{0}} and B = {{1}}, the
  family A ∪ B omits X even though its members together cover X.

## Guards and scope

[SETFAM_1 A166](../doc/design/first100/items-01-25.tsv#L743) takes a
subset of the power set of X. By [SUBSET_1 D1 and A62](../doc/design/first100/items-01-25.tsv#L600-L601)
and [power set membership](../doc/design/first100/items-01-25.tsv#L412),
this means every member is a subset of X. Each power set contains ∅,
so the empty-domain fallback for Element never applies. Set tests suffice
by [TARSKI T1](../doc/design/first100/items-01-25.tsv#L4). Both guards use
the same private `family_on` test as [relative intersection](../mathematics/set_theory/families/relative_intersection.miz#L4-L9).

[SUBSET_1 A131](../doc/design/first100/items-01-25.tsv#L618) with E equal
to the power set of X gives the type of A ∪ B. The native T48 expands
[union membership](../doc/design/first100/items-01-25.tsv#L20) at the
single argument required by D12. It assumes no supplied output and
does not construct a general union.

The prior header and stop inventory, local MML history and Base review
found no earlier D12 closure comparison. [T43/T44](setfam_1_t43_t44.md)
test common points and reverse inclusion of relative intersections.
[T9/T11](setfam_1_t9_t11.md) concern meets. The stopped subfamily laws
in #930 concern unions of members and complements. All HOLD, STOP and
NO-RETEST decisions remain in force.

## Fixed source and checks

[Locked MML 5.106.1517](../provenance/mml-source.lock.json), © Association
of Mizar Users. Both exact rows were checked before extraction,
[SETFAM_1, rank 12](../doc/design/first100/articles.tsv#L13) by Beata
Padlewska and [SUBSET_1, rank 10](../doc/design/first100/articles.tsv#L11)
by Zinaida Trybulec. Archive, inner archive, first 100 names, both sources
and both abstracts matched. Each statement matched its numbered abstract
modulo layout, marker and terminal semicolon. Hashes include the theorem line and final LF.

| Item | Statement / item / abstract lines | Statement SHA-256 |
| --- | --- | --- |
| T47 | 1454–1456 / 1454–1456 / 390–392 | `685fa99eed0aabf349e799c2562e829c7021be05876a70872cdcf7c79f98f09c` |
| T48 | 1470–1472 / 1470–1478 / 399–401 | `d9c21c8e8fc51287db719dc4cbf957142f3298e73854d4db1ece8477652940d7` |

Over a three-point universe, bit masks for the native guards agreed with
direct strict-subset tests on all 524,288 carrier and family triples per
law. All 2,278 eligible T47 and 16,588 eligible T48 cases passed. Reversing
inclusion gave 2,278 counterexamples. Dropping either T48 exclusion separately
gave 16,588 each. Dropping nonemptiness admitted one extra case.

MML parent `e2f576a46ed13655cb8463905491e343c930822a`.
Prebuilt `b909a5faba5cb31877c17e0d6f6359db3972eb55` and six Base files
from `0d82903a376c94240a7d4e94b98809c341434107` matched the
[fixed hashes](eqrel_1_t8_t30_t40.md#isolated-comparison-evidence).
Only `base.subset` is imported. Locked offline Cargo metadata resolved
only local MML and Base. Each invocation used a fresh package, home, Cargo
home, target and temporary directory on CPU 6 with one job, 55 CPU seconds,
59 wall seconds and 2 GiB address space. All stderr streams were empty.

`cargo-mizar mizar verify --locked --offline --message-format json`

| Input | Exit / wall seconds | Native SHA-256 |
| --- | --- | --- |
| Joint 01 | 1 / 0.10 | `0d73cfc8f1c4d1e94f4c26ed3a50303a143b8aee88d2b66e11be45f40b4929b3` |
| Joint 02 | 0 / 0.12 | `a6c91236515c9c314583d92837de539cc97266e74ca14ab31883192048b1cd14` |
| T47 alone, omit SubsetDef | 1 / 0.10 | `f155c6684e1734d25959c2f041c0a67ca53fbc1681ceb6459df0a7716f607ab9` |
| T48 alone, cite FamilyOnDef in place of OmitsCarrierDef | 1 / 0.10 | `8560c8d8efa5047885033623d044f7c300be8d51cfb39bcc155d221d192b0e5a` |

Joint 01 and the two negative controls returned `kernel.theorem.unproved`
without a step location. The [kernel's inclusion step](https://github.com/aabaa/mizar-evo/blob/b909a5faba5cb31877c17e0d6f6359db3972eb55/crates/mizar-kernel/src/checker.rs#L7112-L7157)
uses a positive membership fact. Joint 02 made that fact explicit under
the T47 implication. Both headers, definitions and all of T48 remained
byte-identical. Joint 02 returned JSON success with null error.

Local evidence at `/tmp/fixed-carrier.1wiFk3uW/comparison.tar.gz` preserves
the packages, commands, scripts, streams and original failure. No build,
solver, full suite, pin change, formal admission or coverage credit.
