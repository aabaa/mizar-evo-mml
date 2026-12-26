# Inclusion pilot · 16 December 2026 JST

[Issue #3](https://github.com/aabaa/mizar-evo-mml/issues/3#issuecomment-7752247766) · [Local X-ORDER receipt](../doc/design/first100.md#x-order-receipt) · [Indexed items and spans](../doc/design/first100/items-01-25.tsv) · [Native MIT modules](../mathematics/set_theory/inclusion)

**Three partial articles, zero complete.** Only XBOOLE_1:1 passed strict verification across a module boundary. The three-link control remains open. The frozen order, the whole-article sample and G2 are unchanged.

## XBOOLE_0 D8 follow-up · 26 December 2026 JST

[ProperSubsetIff](../mathematics/set_theory/inclusion/proper_iff.miz) now proves
the equivalence left open in the earlier reports below. For arbitrary sets
A and B, the [native predicate](../mathematics/set_theory/inclusion/proper.miz)
holds exactly when A ⊆ B and A ≠ B. Equality would carry every member of B
back to A. Conversely, given A ⊆ B and A ≠ B, take B itself as the set
that reverse inclusion would identify with A by Base `SubsetAntisymmetry`.
No element witness is required, even when A is empty. Both tests are false
when A = B.

The [locked](../provenance/mml-source.lock.json) MML 5.106.1517 XBOOLE_0
member (GPL-3.0-or-later, [notice](../NOTICE)) was checked at lines 158–163.
The comparison covers the condition at 158–160 only. Lines 161–163 add
no new property credit. An isolated package importing the unchanged
`proper` module and Base #11 passed locked offline development verification
with processor `b909a5fa`. This result leaves declaration admission,
independent review and whole-article coverage open.

## What was checked in the pilot

All source references use Mizar 8.1.15 / MML 5.106.1517. All arguments below are arbitrary sets, including the empty set. Files are relative to `mml.set_theory.inclusion`.

- **TARSKI D3** (rank 1, lines 71–73). Reuse the sole `base.subset.SubsetDef` and its `c=` spelling. For every object x, both positive `core.in` atoms put x first. Membership in the left set implies membership in the right set. [SubsetRefl](../mathematics/set_theory/inclusion/subset_refl.miz) supplies the extra reflexivity obligation as a theorem. It passed locally. The import resolved but the strict checker cannot handle this one-binder, premise-free statement.
- **XBOOLE_0 D8** (rank 2, 158–163). [ProperSubsetDef](../mathematics/set_theory/inclusion/proper.miz) uses `is_proper_subset_of` for forward inclusion without reverse inclusion. This keeps the direction explicit and introduces no overloaded operator. Under forward inclusion, equality implies reverse inclusion by reflexivity. Conversely, mutual inclusion gives identical membership by D3 and equality by TG extensionality (TARSKI T2). Thus the definition recovers the original inequality condition. This equivalence is justified here by hand. A separate local attempt at the iff with inclusion and inequality by both definitions returned `kernel.theorem.unproved`. The predicate and both laws (irreflexivity and asymmetry) passed locally. The laws are explicit theorems and confer no automatic property registration.
- **XBOOLE_1** (rank 4). [SubsetTrans](../mathematics/set_theory/inclusion/subset_trans.miz) (T1, 33–34) is the pilot consumer of the published predicate contract. Its two-premise proof passed under `publish` with independent evidence, no assumptions or unfinished dependencies. Removing only the second inclusion reached a well-formed unproved sequent. A fresh Vampire run on that obligation exited cleanly with `SZS status CounterSatisfiable`. Base exports no such theorem at this pin. Reconcile any future Base promotion once. [ProperSubsetAsym and SubsetExcludesReverseProper](../mathematics/set_theory/inclusion/proper.miz) passed locally. The first also expresses T57 (820–821) by the equivalence of P ⇒ ¬Q and ¬(P ∧ Q). The second gives T60 (836–841). [T58, T59 and T56](../mathematics/set_theory/inclusion/proper_trans.miz) (823–831, 833–834, 816–818) reached reference checking only. In either mixed chain a reverse endpoint inclusion would contradict the strict step by transitivity. T56 then uses T58 with the second strict step weakened to inclusion.

## Processor limits and small reproductions

The [pinned checker](https://github.com/aabaa/mizar-evo/blob/605bc144904599b4e6d060f5b9f67861cf863134/crates/mizar-checker/src/source_sequent.rs#L765-L794) accepts one import and one theorem citing the defining predicate. The [theorem reader](https://github.com/aabaa/mizar-evo/blob/605bc144904599b4e6d060f5b9f67861cf863134/crates/mizar-checker/src/source_sequent.rs#L965-L1002) requires three set binders and a condition. Keep these as inputs to the [existing processor work](https://github.com/aabaa/mizar-evo/blob/605bc144904599b4e6d060f5b9f67861cf863134/doc/design/todo.md#ready-order).

| Input | Observation and missing capability |
| --- | --- |
| [Original three-link client](../mathematics/set_theory/inclusion/subset_chain.miz) and the same file without `& X c= Y` in both the antecedent and assumption | Both resolve two citations to the exact checked T1 symbol. Both stop with `subset.source.unsupported_or_inconsistent` before a verification condition. S-IMPORT / M-PROOF need strict theorem reuse with dependency closure and structured steps. The positive must prove both steps. The negative must reach proof failure and is **inconclusive** here. |
| [Single import and reflexivity](../mathematics/set_theory/inclusion/subset_refl.miz) | Same strict checker refusal. Support unconditional single-variable goals by imported definitions. The [mixed chains](../mathematics/set_theory/inclusion/proper_trans.miz) also need multiple imports, theorems and citations. |
| [Proper subset](../mathematics/set_theory/inclusion/proper.miz) through the local definition checker | Even just the import and definition return `checker.definition.context`. M-DEF needs an admitted imported predicate available to a new definition. Adding just `irreflexivity by ProperSubsetDef;` before `end;` instead stops module loading at `declaration.unsupported-notation` (S-IMPORT). Recheck property export and proof before relying on automation. |

**Mainline recheck.** A separate clean build of [processor #111](https://github.com/aabaa/mizar-evo/commit/f7a80a20383157adfab49adbe1665c40d281dfaa) reproduced the scripted pilot outcomes. The new [imported definition checker](https://github.com/aabaa/mizar-evo/blob/f7a80a20383157adfab49adbe1665c40d281dfaa/crates/mizar-checker/src/source_sequent.rs#L2411-L2455) handles registration dependencies. Calling `check_imported_definitions` on the `proper` resolver returned `checker.definition.unknown`. Its imported declaration selection omits predicates.

For the missing middle, take W = X = {∅} and Y = Z = ∅. The outer inclusions hold and W ⊈ Z. As a separate mathematical check, enumerating all 16⁴ quadruples of subsets of four points gave no counterexample to the full chain and 2,465 to the mutation (9⁴ − 8⁴). Every four-set inclusion pattern occurs this way. Replace each set by the indices of the given sets it contains as subsets. Transitivity preserves inclusion and each set's own index reflects it. This check gives no processor credit.

## Effort and reproduction

Observed agent time, rounded to seconds. Draft time covers article-specific drafting, diagnosis and interactive checks. Item notes cover the correspondence write-up. The check times below separate automatic work from those short authoring intervals. They measure one fresh replay, including locked module loads. They exclude compilation and are **not** extra authoring time.

| Article | Draft and diagnose | Item notes | Replay wait | Scope of replay |
| --- | ---: | ---: | ---: | --- |
| TARSKI | ~9 s | 9 s | 70 ms | imported reference check, local pair and negated conclusion |
| XBOOLE_0 | ~32 s | 7 s | 90 ms | imported definition probe, local laws and removal of strictness, includes T60 |
| XBOOLE_1 | ~33 s | 8 s | 273 ms | strict T1 and deletion control, mixed chains, T57/T60 charged above |

JST clock windows on 16 December were 07:50:07–07:50:16 for TARSKI, 07:50:51–07:51:23 for XBOOLE_0, and 07:50:16–07:50:25, 07:51:23–07:51:38 and 07:52:21–07:52:30 for XBOOLE_1. Item notes were timed consecutively from 07:54:15 to 07:54:40. Exploratory waits were subsecond per probe and included in those windows. No article waited for a new processor feature. Incomplete work is a lower bound. No whole-article rate, review cost or token count can be inferred.

Common work included at least 5 min 30 s from the first recorded clock check through setup, pin checks and the initial runner (07:44:37–07:50:07). The baseline build (53 s) and 105 tests (19 s) overlapped that work. The original client took another 26 s including diagnosis, with 61 ms replay for both cases. Runner hardening, cross-article experiments, independent review and reporting outside the item notes are separate. A clean run of the command below, including a new processor build, took 59.25 s wall, 102.76 s user + 13.46 s system, peak RSS 1,505,220 KiB. The shared predicate contract took 22 ms within that run.

From this repository, supply a Linux checkout containing processor `605bc144904599b4e6d060f5b9f67861cf863134`, its Vampire 4.9 executable under `.tools/provers/vampire-4.9/`, cached Cargo dependencies, bubblewrap and the processor's pinned CaDiCaL 3.0.0. Tested with Rust/Cargo 1.99.1.

```sh
MIZAR_SAT_CHECK_CADICAL=/path/to/cadical tests/inclusion.sh /path/to/mizar-evo
```

The [script](../tests/inclusion.sh) stages a temporary Cargo package and builds the [probe](../tests/inclusion.rs) in a private export. It checks only native source. For the local checks alone, it replaces the import with the exact pinned Base source in scratch modules. Their module identities differ. The local Kernel checks reject both the negated reflexivity and non-strict definition mutations. A successful exit includes the expected `BLOCKED` results for imported clients. No such refusal counts as a proof. The D8 equivalence, property suffix, finite-set enumeration and #111 recheck were separate experiments outside the script.

## Imported inclusion proofs · 26 December 2026 JST

Two isolated `mml` 0.1.0 packages passed `cargo-mizar mizar verify --locked --offline --message-format json` in development mode. Both used the unchanged [proper.miz](../mathematics/set_theory/inclusion/proper.miz) and imported [base.subset](https://github.com/aabaa/mizar-evo-base/blob/966bd357269e7e20ad62211fa444f634ef034749/foundation/src/subset.miz) from the local `base` 0.1.0 dependency. No predicate was copied into a consumer.

- [NoMutualProperSubset](../mathematics/set_theory/inclusion/proper_exclusion.miz) states XBOOLE_1 T57 as a negated conjunction. For arbitrary A and B, forward strict inclusion gives A ⊆ B by the definition. The imported T60 implication rules out reverse strict inclusion when that test holds. The new result is module integration. T57 and T60 already had local proofs.
- [ProperSubsetDownward and ProperSubsetChain](../mathematics/set_theory/inclusion/strict_chains.miz) prove T59 and T56 independently of the [indexed](../doc/design/first100/items-01-25.tsv) L807 → XBOOLE_0 D10 route. For A ⊆ B ⊊ C, two instances of imported [T1](../mathematics/set_theory/inclusion/subset_trans.miz) give A ⊆ C and show that C ⊆ A would force C ⊆ B. For A ⊊ B ⊊ C, weaken the first step and use T59. The earlier mixed-chain file remains a historical probe.

The [comparator](https://github.com/aabaa/mizar-evo/commit/b909a5faba5cb31877c17e0d6f6359db3972eb55) reported package success only. Neither run validates an official pin, supplies individual Kernel certificates or checks the whole library. Correspondence follows the 5.106.1517 inventory and pilot forms. The fixed upstream archive was unavailable for fresh byte-level comparison; correspondence is not newly revalidated. The D8 equivalence above remains a hand argument. T58 and D10 remain on hold. Three partial articles, zero complete.
