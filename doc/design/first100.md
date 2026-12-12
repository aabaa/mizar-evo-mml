# Native mathematics for the first 100 MML articles

English canonical research note, 2026-12-12 · [Issue #3](https://github.com/aabaa/mizar-evo-mml/issues/3) · [initial research](https://github.com/aabaa/mizar-evo-mml/issues/3#issuecomment-7648159601) · [owner decision](https://github.com/aabaa/mizar-evo-mml/issues/3#issuecomment-7648566905)

**Foundation decision.** [Processor #32](https://github.com/aabaa/mizar-evo/issues/32) supersedes the conflicting parts of [Phase 3E §3.1, M-04/M-05](https://github.com/aabaa/mizar-evo/blob/092f6fc3c688420c1fa8e80d789cb806d91ab37f/doc/design/spec_phase3e_review_resolution.md#31-tg-and-source-setmembership-m-04-m-05) and their consequences. [MML #3](https://github.com/aabaa/mizar-evo-mml/issues/3#issuecomment-7649612512) applies that decision to this design. [Base #1](https://github.com/aabaa/mizar-evo-base/issues/1#issuecomment-7649612108) withdrew the singleton-image proposal in [Base draft 88822d8](https://github.com/aabaa/mizar-evo-base/blob/88822d861a07d76ce689100cb05bdb67c83c36ec/foundation/design.md), including the associated pure-set embedding and conversions. The revised specification and Base declaration pins still need review before any contract freeze.

**Source evidence is ready for X-ORDER review.** The [ordered inventory](first100/articles.tsv) starts at `tarski` and ends at `seq_2`. Rank 101 is `margrel1`. The [extraction record and item index](first100/README.md) explain how to reproduce the boundary and inspect each result. The [subject map](first100/subjects.tsv) proposes destinations and highlights conditions for all 100 articles. Every row still needs native correspondence and verification. No handoff, contract, proof or gate is accepted here.

## Approved direction

Use the published order to **fix scope** and mathematical prerequisites to **order development**. Keep all 100, including the five requirements files, difficult inputs and repeated instances. Write original MIT definitions and proofs by subject. Keep translations, source extracts and adaptations separately labeled under the historical GPL election, outside the native corpus and its imports. Retain [attribution](../../NOTICE), the [old pilot contract](task_contracts/en/MML-PORT-PILOT.md) and its [stopped run](../../reports/MML-PORT-PILOT.json) as history.

MML owns the inventory. Base Foundation owns shared elementary concepts. Base Stdlib consumes the same definitions. Agree each declaration once with Base, including any pair construction needed on both numeric and relation paths. Keep Base independent of MML and Formal. Put joint results where both theories are available, keep helpers private and expose optional notation, registrations and reductions narrowly. Check imported, implicit, failed-search and proof dependencies as well as cited names. Preserve unresolved edges, factor shared definitions out of cycles and recheck meaning, visibility and proof after import minimization.

### Proposed accounting

For each source key (release, article, member digest, item and span), retain the complete statement, quantifiers, hypotheses, definitions, required properties and actual dependencies. Record how each source use maps to an admitted native declaration, including the resolved predicate, ordered operands, full actuals, views and static typing evidence. Track logical guards and proofs separately, with pinned owners, dependency identities, policy and check results. Review these cases before counting.

- **Direct correspondence.** Prove both directions for definitions, all existence, uniqueness, sethood and declared laws as applicable, and the original conclusion over its entire domain.
- **Generalization or specialization.** Exhibit the substitution and prove every guard from the original premises. Derive the full original result, including boundary cases. A restricted case leaves the rest open. For an Algorithm also prove that its contract recovers the mathematics.
- **Shared or omitted.** Reference one accepted Base result from every applicable row and charge its proof once. Explain each redundant or obsolete item and obtain review. Keep unsupported, unresolved and deliberately omitted items distinct.

Agree and freeze the order and criteria before final counting. Report complete, partial and untouched articles separately, with omissions and unresolved prerequisites per article. Files, generated instances, parser success, original demonstrations and extra articles supply no replacement credit. Carry the actual prerequisite closure and supplements into the candidate.

## Source findings and proposed ownership

The [eleven historical pilot statements](../../mathematics/set_theory/boolean_sets/README.md) occur at ranks 1, 2 and 4. **Placement remains provisional.** D, T and S denote definition, theorem and scheme numbers in the [item index](first100/items-01-25.tsv).

| Source | Preferred home | Dependency and correspondence checks |
| --- | --- | --- |
| TARSKI D3 | Base, X-BASE | Subset in both directions over all object members of sets, plus reflexivity. |
| XBOOLE_0 D1–D2 | Base, X-REL | Emptiness, witness and uniqueness. The registration at abstract line 39 uses S1, derived from TARSKI S1. Supply an independent bounding set for separation. |
| XBOOLE_0 D3–D4 | Base, X-REL | Union uses pairing and general union (TARSKI D2/D4), intersection uses separation. Both use extensionality (TARSKI T2). Preserve commutativity and idempotence. |
| XBOOLE_1 T1, T2, T7, T17, T19 | Base, X-BASE for T1 and X-REL for the rest | Two premises for transitivity, empty inclusion, union injection, intersection projection and two-premise introduction. T1 has no explicit citation. Its exported predicate is TARSKI's subset. |
| XBOOLE_1 T23 | MML set theory unless a shared Base need is demonstrated | Use the same Base operations. Recover distributivity from the two primitive membership laws and extensionality, including empty sets. Agree any promotion with Base and count the proof once. |

### TG sethood and static typing

Every mathematical object, including a Structure, is a set in ordinary Tarski–Grothendieck set theory (TG). The locked [TARSKI_0:1](first100/items-foundations.tsv) (source lines 23–24) and TARSKI:1 (26–27) agree with that target. Identify the trusted TG basis and justify its native use with Base. Article labels confer no proof authority. Prove the required constructor and representation laws, including pairing, union, functional replacement and bounded separation. Preserve and reflect logical equality and membership over the full stated domains.

Static widening runs from `set` to `object`. Their signatures remain distinct, without mutual specificity. A theorem or local hypothesis about mathematical sethood cannot automatically widen an object, Structure or numeral to `set` or change overload ranking. Use the finite registration rules of §17.7 with admitted subjects, views and matched actuals only. XFAMILY S2 (46–65) explicitly retypes an object to apply set-quantified hypotheses in both directions before extensionality. Account for that step and the six projection coherence proofs (79–99).

The [frozen pilot](../../mathematics/set_theory/boolean_sets/README.md#open-obligations) records the former universe concern. For the native counterpart of case 13, refuse a Structure argument at the static type check for a set-only operation if it lacks admitted `set` typing. This refusal says nothing about mathematical sethood. The historical contract and result stand unchanged.

### Which predicate does `in` denote?

The designated primitive predicate has static signature `object × set` and denotes ordinary TG membership. The spelling `in` also admits ordinary predicate definitions. The locked [HIDDEN and TARSKI declarations](first100/README.md#membership-identities) and [PBOOLE D1](first100/items-26-53.tsv) illustrate why the distinction matters.

At rank 40, PBOOLE D1 defines `X in Y` for families indexed by I to mean that each X(i) belongs to Y(i) for i in I. For empty I this is vacuously true even for X = Y. Preserve the nonempty-index condition on asymmetry (A76). Applying primitive membership directly to the two family graphs would change the statement. For PBOOLE D21 (2447–2450), prove the pointwise characterization of equality under its nonempty-index premise. Logical equality and its negation remain primitive.

These schematic checks have not been executed. Take x as an object, S as a set and R as a OneSorted Structure with a set-valued carrier. Let H justify the mathematical sethood of R. Assume only the indicated declarations are in scope.

| Occurrence or change | Expected checking stage and obligation |
| --- | --- |
| `x in S`, `R in {R}` | Both form primitive applications. The first is a proposition to establish when claimed. The second follows from the ordinary singleton law and identity. |
| `x in R` with only the primitive visible | Static refusal without admitted set typing for R, even given H. No implicit carrier projection. Explicit `x in R.carrier` uses the primitive. |
| Import an admitted `object × OneSorted` predicate named `in` | Resolve `x in R` to that ordinary root. Its carrier-membership definition unfolds to `x in R.carrier`. Check qualification against the same declaration. Removing visibility restores the previous refusal. |
| `reconsider A = R as set by H;` then `x in A` | Check H against the full target guard. The scoped binding preserves A = R. With the primitive alone, the right operand is R itself. No carrier extraction or executable conversion occurs. |
| Two viable roots with no unique winner | Report ambiguity during resolution. A proof of one reading cannot select it. |

Resolve role and lexical visibility first. Check static argument compatibility and compare instantiated signatures with full actuals, operand mappings and admitted same-value views against **all** viable candidates. Apply the existing tie rules to the greatest candidates (§19.4). A failed obligation after selection cannot trigger another search. Keep binder and iteration roles separate.

Apply TG rules, including direct membership bounds for comprehension, only through the primitive identity. Preserve resolved identities through Core, VC, ATP, imports, proof and cache keys, raw Reflection heads and semantic Reflection indices T/I/G. Recheck affected evidence when visibility, resolution or the foundation pin changes.

### Remaining correspondence checks

- **Elements and bounds.** SUBSET_1 D1 (67–94) retypes a witness for nonempty S. When S is empty, `Element of S` admits ∅ even though ∅ ∉ S. The source uses {∅} as a bound in that case. Prove inhabitation, each generator bound and any exact carrier separately. Universal sethood supplies no universal set.
- **Structures and execution.** Preserve logical identity without disjoint type tags. Check inherited fields and properties along the admitted path. Distinguish same-value views from forgetting to a parent aggregate. Field extensionality requires the justified constructor image of the same instance. A Structure's sethood supplies neither collection storage nor a Rust binding. Prove storage normalization and native representation independently.
- **Numerals and Booleans.** Use ordinary finite ordinals, 0 = ∅ and 1 = {∅}. Check NUMERALS T1 and XBOOLEAN D1–D3 with Base, including distinctness, the two Boolean cases, noncircular admission, literal identity and executable correspondence. Keep the editions below separate.
- **Functions and sequences.** FUNCT_1 D2 has an off-domain default. FUNCT_2 D1/T130 allow the empty map into an empty codomain even from a nonempty source. Prove actual domain and range before evaluation. For FINSEQ_1 D1–D4 relate positions 1 through n to 0 through n−1 by a bijection, preserving length, values, concatenation, restrictions and the empty case. Finite maps alone cannot cover arbitrary functions.

## Dependency-ready examples

Follow the reviewed [ready order](https://github.com/aabaa/mizar-evo/blob/7f5d58ad9d4c2bd4267d9b0b5d1a9e790ea7d37f/doc/design/todo.md#ready-order). F concerns prerequisite contracts, I accepted implementation inputs and V extra final checks, also inherited along I edges. External rows need a decision or pinned receipt. X-ORDER takes PLAN.

[Phase 5a coordination](https://github.com/aabaa/mizar-evo/issues/30#issuecomment-7649613722) keeps disjoint repairs running against their frozen contracts, baselines and evidence. Before R0, reconcile any grammar, source-test and evidence-identity impact with the processor owner. Changes of scope, base or custody require separate review and authorization. Preserve independent review, approved renewal, unfiltered real-solver regression on the exact combined commit/tree and fresh signed prior-main admission. Phase 5b requires explicit owner permission.

1. X-BASE needs S-PKG at F and R0 at I. Pin package/version/source key, bytes and digest, module, typed declarations, assumptions and locations. Recheck inherited identities on each extension. M-SEQ needs X-BASE at F and S-LOCAL plus X-BASE at I. M1a consumes M-SEQ, S-PKG and S-CLAIM. Require the normal proof route and a well-formed unproved obligation when the second inclusion is removed.
2. M1b needs M1a and S-IMPORT, with SAT-CHECK at V. Check strict closure, atomic export and an accepted contract-only importing client. Reject stale identity, weaker cache and interrupted publication. After X-ORDER and M1b reuse that client for X-MML. Chain three inclusions with two citations, removing the middle premise as a control. Escalate missing structured proof support to M-PROOF. Record an original example separately.
3. For constructions use M-DEF with X-REL at F and M-ACT, M1a and X-REL at I. Prove the empty construction and T2, intersection and T17/T19, union and T7 as each becomes ready. Combine them in the [downstream tests](../../mathematics/set_theory/boolean_sets/README.md#test-matrix), then T23. BOOLE T1–T8 form a small whole-article candidate once difference and symmetric difference are included. Unsupported syntax or timeout cannot satisfy a proof negative.
4. Reconcile every article. X-MML adds X-STD, S-REFINE and S-DEPS at V. [G2](https://github.com/aabaa/mizar-evo/blob/7f5d58ad9d4c2bd4267d9b0b5d1a9e790ea7d37f/doc/design/release_criteria.md#g2--native-library-covering-at-least-100-legacy-mml-articles) requires the whole candidate checked under release policy, without placeholders. Use compatible processor, Base, MML and Formal pins and common toolchain and evidence identities. Include the same closure in G1 performance and G3 independent validation. G3 also requires X-FORMAL, independent obligations and checked sufficiency of production obligations, with production validity assessed separately.

### Feature proposals

Use ordinary lemmas first. Record real consumers, guard failures and proof reuse for adopted features. Only a demonstrated gap warrants a minimal useful later article or original supplement, with its reason and the same release checks.

| Opportunity | Evidence to seek |
| --- | --- |
| Template (M-TPL) | Reuse a pointwise equality argument across typed functions and sequences after proving equal domains. Check actual types, predicates, guards and citations for both uses. Audit all scheme premises independently. |
| Structure and Property (M-VIEW, M-PROP) | If order clients share a carrier and order, extend an ordered structure with a least element derived only under existence and uniqueness. Check the parent view, owner, declaring Property, actuals and result guard. Distinguish least from merely minimal. |
| Registrations and reductions (M-REG, M-REDUCE, S-INDEX) | FINSET_1 A108 suggests finite union closure on an existing application. FINSEQ_1 A319 suggests singleton lookup after index conversion. Prove the equality, guards, nonincreasing variable multiplicities and strict size decrease. Check selection and replay. Keep unsupported identifications as explicit lemmas. |
| Algorithm (A-NUM, A-DATA, A-LOOP, A-EVID) | Reuse X-STD search or filter for finite sequences. Prove first-match minimality or stable deletion order, including empty, duplicate and absent inputs. Separate normal-return correctness E2, nonvacuous termination E4 and particular result E5. Check actual execution and guarded computation import T1–T8 separately. |

For each article, use the [item kinds](first100/README.md#reading-the-item-records) to identify capability risks. Check guarded definitions and refinements through M-DEF, structured arguments through M-PROOF and dependent scheme parameters against M-TPL. A legacy alias, identification or overload needs individual review against M-ALIAS, M-ROOT or explicit equalities. For exact integers and finite values A-NUM and A-DATA need X-NUM and X-DATA respectively at both F and I. A reviewed declaration pin precedes freeze and its matching bytes precede implementation. These are possible uses of processor capabilities. No general scheme conversion or executable lowering is presumed.

## Effort and authority

Retain the [reviewed active-hour scenarios](https://github.com/aabaa/mizar-evo/blob/7f5d58ad9d4c2bd4267d9b0b5d1a9e790ea7d37f/report.md#estimation-method-and-limits). X-MML includes the pilot and assumes 3/8/18 large units per article plus 20/40/100 outside Base. Exclude processor, Base, Formal, separate integration, full regressions and waiting.

| Scope | Low | Base | High |
| --- | ---: | ---: | ---: |
| X-ORDER | 1.3 | 1.6 | 5.7 |
| X-MML | 212.9 | 878.7 | 4,009.0 |
| G2 | 6.7 | 26.2 | 126.6 |
| Sum of displayed values | 220.9 | 906.5 | 4,141.3 |

X-REL and X-NUM may prepare independently after X-BASE. Reconcile both for X-DATA. Parallelize disjoint proof families after common definitions, serialize shared edits and reserve sealed runs exclusively. Keep the planning overlap factors 1.139/1/1. The [six-article sample](first100/README.md#recalibration-sample) measures indexing only. There is no native throughput estimate.

Inputs checked against [MML main at 71bdc7d](https://github.com/aabaa/mizar-evo-mml/tree/71bdc7d6979c9caf7163af3415418218689c31dd) and [Base at 65c5d3e](https://github.com/aabaa/mizar-evo-base/tree/65c5d3ee4e222708cb98bb49598f79ff61a2abf6). The [English specification](https://github.com/aabaa/mizar-evo/tree/092f6fc3c688420c1fa8e80d789cb806d91ab37f/doc/spec/en) and [Batch 19A](https://github.com/aabaa/mizar-evo/blob/092f6fc3c688420c1fa8e80d789cb806d91ab37f/doc/design/spec_phase4_19a_decisions.md#q6--delivery-and-quality) are unchanged at the reviewed plan revision. [PR #28](https://github.com/aabaa/mizar-evo/pull/28) remains review-only. The [library certification table](https://github.com/aabaa/mizar-evo/blob/092f6fc3c688420c1fa8e80d789cb806d91ab37f/doc/spec/en/20.algorithm_and_verification.md#library-certification) uses **8.1.15 / 5.94.1493**. Its XBOOLEAN and MARGREL1 references do not change the G2 lock or bring rank 101 inside it. Reconcile editions and the Boolean literal and representation proofs with Base before use.
