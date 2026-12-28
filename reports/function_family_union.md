# What survives when partial maps are combined?

29 December 2026 JST · #623 parent `c2b53b219f58b135092d5dd878f22918cbb31f6d`

**Comparison only.** One fixed intake of three originals. [FUNCT_1 T110](../mathematics/set_theory/functions/union_projections.miz#L60-L76) passed. PARTFUN1 T36 and RELSET_1 T31 stopped. No certificate, ordinary admission, item or article credit. [Formal pin and accounting](../doc/design/first100.md#x-order-receipt) unchanged.

## Demo

Combine the three pieces {0 ↦ a, 1 ↦ b}, {1 ↦ b, 2 ↦ c} and {2 ↦ c, 3 ↦ d}. The repeated inputs agree, so the union F is a function. **T110** gives dom F = {0,1,2,3} and rng F = {a,b,c,d} by taking the unions of the respective projections. Every output has a unique source here, so [T39](funct_1_injective_factors.md#three-proofs) gives the two identity maps on exactly those sets.

Allow inputs 0 through 4 and outputs a through e. By [FUNCT_2 T88](function_agreement.md), every total extension of F extends the first piece. There are **125** completions of that piece and **5** of F. Only 4 ↦ e keeps F injective. The local demo checked all 3,125 maps. Changing the second piece to send 1 to c would leave two outputs at 1 and invalidate T110's function premise.

## One proof and two stops

* [FUNCT_1 T110](../doc/design/first100/items-01-25.tsv#L1225) assumes B is nonempty, every member is a function, F is a function and F = ⋃B. For each [source](../mathematics/set_theory/functions/union_projections.miz#L89-L195) and [target](../mathematics/set_theory/functions/union_projections.miz#L197-L304), an incident edge of F lies in some G ∈ B. The same edge in any G ∈ B belongs to F. These two equivalences expand both unions over the family since Element of B means membership here. The graph and union tests quantify over every member, including potential nonpairs. Only Base relations is imported. Private predicates abbreviate the formulas and the internal singleton guards follow from UnorderedPairDef. The first correction named the projected families and gave explicit witnesses. The second isolated membership in a piece before applying the union equation.
* [PARTFUN1 T36](../doc/design/first100/items-01-25.tsv#L1642) assumes rng F ∩ dom G ⊆ Y. Composing the cuts of F to X × Y and G to Y × Z should give the cut of G ∘ F to X × Z. Every middle point of a path already lies in Y. Separating the incoming and outgoing witnesses and specializing coverage still returned `kernel.theorem.unproved`.
* [RELSET_1 T31](../doc/design/first100/items-01-25.tsv#L1588) asks for R = S from equality of the singleton images at every set i ∈ N for two relations on N. The product witnesses use set coordinates under TARSKI 26–27. The correction separated both row transfers, pair decomposition and extensionality. It repeated `kernel.theorem.unproved`. Neither stop identified a failing step.

## Equivalence check before comparison

The [#623 screen](function_agreement.md#equivalence-screen) and its 235 headers and 77 reports were extended with all five #623 headers, including T7 and T111. The frozen screen checks both directions, singletons and reversal. Earlier holds, exclusions and stops stand.

* T110 projects an arbitrary supplied union. Stopped PARTFUN1 T1 seeks functionality of a binary union. T67 and excluded FUNCT_1 T112 concern agreement or disjointness within a common function. Disjoint single-edge pieces have empty meet in T120 and two sources in their union when the sources differ. No singleton range, total extension or injectivity is required.
* Unlike [T99 and T100](funct_1_composite_restrictions.md), T36 can discard an output of X where G is undefined and include a middle point reached only from outside X. It removes the middle test using global overlap coverage. T100 retains it as a source preimage. T29, T90 and T101 concern different coverage conditions.
* T31 compares labelled rows, including empty and multivalued ones. Identity and swap have identical projections and the same unlabelled rows. T95 requires functions and a covered set. Identical two-output rows pass T31's test while failing the [T113 / EQREL_1 T46](funct_1_image_laws.md#t113--withheld-after-comparison) singleton target test. No candidate tests universality of a binary union of equivalences (EQREL_1 T30), typed totality of a cut (FUNCT_2 T32), or the previous image, cancellation and inverse equations.

## Evidence

[Locked MML 5.106.1517](funct_1_image_laws.md#locked-source), © Association of Mizar Users. Czesław Byliński, *Functions and Their Basic Properties* and *Partial Functions*. Edmund Woronowicz, *Relations Defined on Sets*. Statement, item and abstract lines are inclusive.

| Item | Lines | Exits | Wall seconds | Original statement SHA-256 |
| --- | --- | --- | --- | --- |
| FUNCT_1 T110 | 3227–3231 / 3227–3286 / 733–737 | 1, 1, 0 | 0.27, 0.29, 0.31 | `1bd5b54846cc4801bfbfe5b93ea8463500a0cc1f790918af10eee73c7f169350` |
| PARTFUN1 T36 | 712–714 / 712–769 / 211–213 | 1, 1 | 0.22, 0.23 | `e3ad4a09e654dd940a42a72c9859181b53e170f0071b85ad08e774c241474413` |
| RELSET_1 T31 | 783–785 / 783–811 / 267–269 | 1, 1 | 0.17, 0.27 | `167216660d4237263dd5e24acedf1929c7223a2ad7be606b89d65eff54fec511` |

Same [#623 runner and six Base files](function_agreement.md#locked-sources-and-outcomes), comparator `b909a5faba5cb31877c17e0d6f6359db3972eb55`. Locked offline, sequential isolated targets, one job, debug and incremental off, CPU 6, 55 CPU seconds, 59 wall seconds and 2 GiB address space each. T110 first returned `subset.source.unsupported_or_inconsistent`, then `kernel.theorem.unproved`, then success. Passing file SHA-256 `c4134ca4b9d281348316ffd5206ea411ddd64cf2ff42c493154b16e4fc16cc3e`.

Independent script checks of the locked archive and saved evidence verified 46 excerpts, the three abstract matches, invariant headers, all seven packages, streams, limits and the library copy. A separate parser checked the translations on 24,576 small assignments. No comparator rerun or separate human review. Local handoff `/tmp/ev-patches.S7FZvRxR/raw.tar.gz`, SHA-256 `b930c395d4fab8f3245c434106b09ab703fa358c2f5067d2ff0e14ec03728fb1`, includes the screen, raw results, all six failures, audit scripts and demo. Original excerpts stay under `reference-GPL` outside the library.
