# Native mathematics for the first 100 MML articles

English canonical research note, 2026-12-12 · [Issue #3](https://github.com/aabaa/mizar-evo-mml/issues/3) · [initial research](https://github.com/aabaa/mizar-evo-mml/issues/3#issuecomment-7648159601) · [owner decision](https://github.com/aabaa/mizar-evo-mml/issues/3#issuecomment-7648566905)

**Design history (12 December).** The [owner's review of #4](https://github.com/aabaa/mizar-evo-mml/pull/4#issuecomment-7651579101) adopts [processor draft #33 at 5e1d429e](https://github.com/aabaa/mizar-evo/blob/5e1d429ed1ef6654bcad767369b020c870c42dbe/doc/design/spec_32_tg_membership.md) for correspondence. Design review passed. At that point integration and compatible declaration pins were open. The [English specification at 092f6fc3](https://github.com/aabaa/mizar-evo/tree/092f6fc3c688420c1fa8e80d789cb806d91ab37f/doc/spec/en) remains the historical pin.

[Processor #32](https://github.com/aabaa/mizar-evo/issues/32) supersedes the conflicting parts of [Phase 3E §3.1, M-04/M-05](https://github.com/aabaa/mizar-evo/blob/092f6fc3c688420c1fa8e80d789cb806d91ab37f/doc/design/spec_phase3e_review_resolution.md#31-tg-and-source-setmembership-m-04-m-05) and their consequences. [MML #3](https://github.com/aabaa/mizar-evo-mml/issues/3#issuecomment-7649612512) applies that decision here. [Base #1](https://github.com/aabaa/mizar-evo-base/issues/1#issuecomment-7649612108) withdrew the singleton-image proposal in [Base draft 88822d8](https://github.com/aabaa/mizar-evo-base/blob/88822d861a07d76ce689100cb05bdb67c83c36ec/foundation/design.md), including the associated pure-set embedding and conversions.

## X-ORDER receipt

**Accepted locally for the X-MML pilot, 2026-12-16 JST.** This is the MML handoff under the [Owner dispatch](https://github.com/aabaa/mizar-evo-mml/issues/3#issuecomment-7752247766) and the [external-row rule and ready order](https://github.com/aabaa/mizar-evo/blob/605bc144904599b4e6d060f5b9f67861cf863134/doc/design/todo.md#sequential-execution-plan). [PR #4](https://github.com/aabaa/mizar-evo-mml/issues/3#issuecomment-7652331538) supplied reviewed inputs only. PLAN landed with [processor #35](https://github.com/aabaa/mizar-evo/commit/1cb0c4d3da3352d3e4ab2edc98e222fa566a40fd). At processor `605bc144904599b4e6d060f5b9f67861cf863134`, `python3 doc/design/phase4/verify.py` passed, including the 79-row DAG and its byte comparison.

- **Order and scope.** Rechecked the [locked distribution](../../provenance/mml-source.lock.json) using the [extraction procedure](first100/README.md#recheck-from-the-repository-root) against [MML e704dcf](https://github.com/aabaa/mizar-evo-mml/tree/e704dcf92a40918568c48940000c9e7296ed2d33/doc/design/first100), inventory tree `3c031c32c20fdb9cc029bff68ddc6832e052097a`. The [100 identifiers](first100/articles.tsv) equal the first 820 bytes of `./mml.lar` (SHA-256 `a1421960e8f582aa96f185d31f031adace82bc292eff0029b1a93c975ea93d43`). Keep `tarski` through `seq_2`, including requirements at 3, 11, 30, 60 and 63. Exclude rank 101 `margrel1`. HIDDEN, TARSKI_0 and TARSKI_A remain external. All 103 source/abstract pairs and both license files matched. The 11,630 in-scope item keys are unique by article and match per-article totals.
- **Coverage and overlap.** Apply [G2](https://github.com/aabaa/mizar-evo/blob/605bc144904599b4e6d060f5b9f67861cf863134/doc/design/release_criteria.md#g2--native-library-covering-at-least-100-legacy-mml-articles) and the [accounting rules below](#coverage-criteria) to every rank. All ranks join the [subject and Base overlap map](first100/subjects.tsv) and [dependencies](first100/dependencies.tsv). A contact is a placement proposal. Count each accepted Base proof once. This receipt freezes the reference scope and criteria only. It confers no proof, article completion, G2 or merge approval.
- **Current Base.** The [approved pin](https://github.com/aabaa/mizar-evo/pull/58#issuecomment-7697083630) is [base 0.1.0](https://github.com/aabaa/mizar-evo-base/tree/28693cac0365e472edeb4df3bbafebd4080bfffb), edition 2026. All eight [transported files](https://github.com/aabaa/mizar-evo/blob/605bc144904599b4e6d060f5b9f67861cf863134/tests/fixtures/x-base2026/pin.json) matched that commit and merge `e8b18b28620e8864d9b3e2708c38e61d24ae0771`. Use `base.subset` for TARSKI D3 (113 bytes, SHA-256 `5981a51bd130df2239ca66040e84593e65c5db8c806b26c44700c142f78c1f27`). Its predicate has no reflexivity declaration. `SubsetTrans` is a consumer theorem for XBOOLE_1 T1. Neither it nor the legacy X-REL, X-NUM and X-DATA transports under `evo_foundation` is an export of this Base pin.
- **Membership.** Applied the [handoff](https://github.com/aabaa/mizar-evo-mml/issues/3#issuecomment-7693221955) after [Owner approval](https://github.com/aabaa/mizar-evo/pull/59#issuecomment-7694594562). Rechecked the 3,830-byte record including LF, SHA-256 `4b54bff68bee5a36a2b0ab95c0666b9f5886680c6f8ebabdd2896e20def9f468`, source freeze `4f673c3f16f972a66a711178ea70b80e42cd84d5`. The module key is (2026, `e19dce4eaaedd99d18b5efe76083fbf1f8eb4df2d8eec96281d5c2e0afa24335`, `core`), BLAKE3 domain `mizar/tg-interface/v1`. The six TG basis entries stand. The former `miz_core` has no implicit alias.

## Approved direction

Use the published order to **fix scope** and mathematical prerequisites to **order development**. Keep all 100, including the five requirements files, difficult inputs and repeated instances. Write original MIT definitions and proofs by subject. Keep translations, source extracts and adaptations separately labeled under the historical GPL election, outside the native corpus and its imports. Retain [attribution](../../NOTICE), the [old pilot contract](task_contracts/en/MML-PORT-PILOT.md) and its [stopped run](../../reports/MML-PORT-PILOT.json) as history.

MML owns the inventory. Base Foundation owns shared elementary concepts. Base Stdlib consumes the same definitions. Agree each declaration once with Base, including any pair construction needed on both numeric and relation paths. Keep Base independent of MML and Formal. Put joint results where both theories are available, keep helpers private and expose optional notation, registrations and reductions narrowly. Check imported, implicit, failed-search and proof dependencies as well as cited names. Preserve unresolved edges, factor shared definitions out of cycles and recheck meaning, visibility and proof after import minimization.

### Coverage criteria

For each source key (release, article, member digest, item and span), retain the complete statement, quantifiers, hypotheses, definitions, required properties and actual dependencies. Record how each source use maps to an admitted native declaration, including the resolved predicate, ordered operands, full actuals, views and static typing evidence. Track logical guards and proofs separately, with pinned owners, dependency identities, policy and check results. Review these cases before counting.

- **Direct correspondence.** Prove both directions for definitions, all existence, uniqueness, sethood and declared laws as applicable, and the original conclusion over its entire domain.
- **Generalization or specialization.** Exhibit the substitution and prove every guard from the original premises. Derive the full original result, including boundary cases. A restricted case leaves the rest open. For an Algorithm also prove that its contract recovers the mathematics.
- **Shared or omitted.** Reference one accepted Base result from every applicable row and charge its proof once. Explain each redundant or obsolete item and obtain review. Keep unsupported, unresolved and deliberately omitted items distinct.

Require a new Owner decision for a baseline change. Report complete, partial and untouched articles separately, with omissions and unresolved prerequisites per article. Files, generated instances, parser success, original demonstrations and extra articles supply no replacement credit. Carry the actual prerequisite closure and supplements into the candidate.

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

The [implicit prelude](https://github.com/aabaa/mizar-evo/blob/605bc144904599b4e6d060f5b9f67861cf863134/doc/spec/en/12.modules_and_namespaces.md#123-import-statements) supplies one non-Template primitive `core.in` of static signature `object × set`. Authenticate the [virtual module](https://github.com/aabaa/mizar-evo/blob/605bc144904599b4e6d060f5b9f67861cf863134/doc/spec/en/23.package_management_and_build_system.md#232-versioning-and-dependency-resolution) by (language edition, authenticated TG interface digest, `core`) and check its designated declaration, signature and trusted basis against Foundation. Reject missing, conflicting or stale authority. This semantic dependency creates no Cargo package. The target label `TGMembership` supplies no theorem.

Keep the [locked constructor identities](first100/README.md#membership-identities) distinct in the record. Neither the index, the spelling nor universal TG sethood proves correspondence.

| Legacy occurrence | Native target and proof still required |
| --- | --- |
| HIDDEN A47 · `hidden.R2` | Map the object and set in that order to positive `core.in`. Justify the TG interpretation over the full domain. Check both atoms in TARSKI D3 against this root. |
| TARSKI A60 · `1.R2` | Preserve the restriction to two sets as a coherent refinement of the **same** root. Check the original guards and prove any native description equivalent to the earlier atom in the old signature. Prove asymmetry separately using pairing and regularity. The primitive needs no user definition. |
| [PBOOLE D1](first100/items-26-53.tsv) · `40.R1` | Use a **separate ordinary root** for families X and Y of type `ManySortedSet of I`. Prove that `X in Y` holds iff X(i) ∈ Y(i) for every object i with i ∈ I. The index guard uses `hidden.R2`. Under that guard justify both evaluations and their set typing, then use `1.R2` for the component comparison. Membership of the family graphs would change the statement. |

For I = ∅ the family predicate holds even for X = Y. PBOOLE A76 refines that family root under I ≠ ∅. Check coherence and prove asymmetry by choosing an index and applying component asymmetry there. For D21 (2447–2450) prove the pointwise characterization of equality under its nonempty-index premise. Logical equality and its negation remain fixed.

These schematic checks have not been executed. Take x as an object, S as a set and R as a OneSorted Structure with a set-valued carrier. Let H justify the mathematical sethood of R. Assume only the indicated declarations are in scope.

| Occurrence or change | Expected checking stage and obligation |
| --- | --- |
| `x in S`, `R in {R}` | Both form primitive applications. The first is a proposition to establish when claimed. The second follows from the ordinary singleton law and identity. |
| A local `in` has the same signature as the imported primitive | The local root wins the tie. Write `x core.in S` for the primitive. If a variable shadows the qualifier, use `import core as C;` in the prelude with C fresh, then `x C.in S`. Reject unresolved qualification without fallback. |
| `x in R` with only the primitive visible | Static refusal without admitted set typing for R, even given H. No implicit carrier projection. Explicit `x in R.carrier` uses the primitive. |
| Import an admitted `object × OneSorted` predicate named `in` | Resolve `x in R` to that ordinary root. Its carrier-membership definition unfolds to `x in R.carrier`. Check qualification against the same declaration. Removing visibility restores the previous refusal. |
| `reconsider A = R as set by H;` then `x in A` | Check H against the full target guard. The scoped binding preserves A = R. With the primitive alone, the right operand is R itself. No carrier extraction or executable conversion occurs. |
| Two viable roots with no unique winner | Report ambiguity during resolution. A proof of one reading cannot select it. |

Resolve role and lexical visibility first. Check static argument compatibility and compare instantiated signatures with full actuals, operand mappings and admitted same-value views against **all** viable candidates. Apply the existing tie rules to the greatest candidates (§19.4). A failed obligation after selection cannot trigger another search. Keep binder and iteration roles separate.

Compose operand permutations and signs through synonyms, antonyms and segment negation. For example, if `A contains x` denotes `x core.in A` and `exclude` is its antonym, `A does not exclude x` restores positive membership with x first. Keep distinct mappings and signs separate during resolution. Check each refinement against its unique earlier signed application under all guards and on overlaps, excluding pending facts from its own coherence proof.

Expand a [predicate chain](https://github.com/aabaa/mizar-evo/blob/605bc144904599b4e6d060f5b9f67861cf863134/doc/spec/en/14.formulas.md#1421-predicate-applications) as an ordered, left-associated conjunction. Share only the last written ordinary term before permutation. Thus `A contains x in B` gives `x core.in A & x in B`. Preserve both source roles of x. Resolve, type and admit each constituent independently, including its guards and local negation. Each `=` or `<>` stays binary. No transitivity or static fact follows from chaining.

Use TG membership laws and direct comprehension bounds only for the mapped **positive** primitive atom. Preserve the instance, operands, sign, views, coherence dependencies and source roles through Core, VC, ATP, Kernel, imports and cache keys. Distinguish raw Reflection heads from semantic indices T/I/G. Reject changed evidence origins even with identical CNF. Recheck affected claims on visibility, resolution or foundation changes.

### Remaining correspondence checks

- **Elements and bounds.** SUBSET_1 D1 (67–94) retypes a witness for nonempty S. When S is empty, `Element of S` admits ∅ even though ∅ ∉ S. The source uses {∅} as a bound in that case. Prove inhabitation, each generator bound and any exact carrier separately. Universal sethood supplies no universal set.
- **Structures and execution.** Preserve logical identity without disjoint type tags. Check inherited fields and properties along the admitted path. Distinguish same-value views from forgetting to a parent aggregate. Field extensionality requires the justified constructor image of the same instance. A Structure's sethood supplies neither collection storage nor a Rust binding. Prove storage normalization and native representation independently.
- **Numerals and Booleans.** Use ordinary finite ordinals, 0 = ∅ and 1 = {∅}. Check NUMERALS T1 and XBOOLEAN D1–D3 with Base, including distinctness, the two Boolean cases, noncircular admission, literal identity and executable correspondence. Keep the editions below separate.
- **Functions and sequences.** FUNCT_1 D2 has an off-domain default. FUNCT_2 D1/T130 allow the empty map into an empty codomain even from a nonempty source. Prove actual domain and range before evaluation. For FINSEQ_1 D1–D4 relate positions 1 through n to 0 through n−1 by a bijection, preserving length, values, concatenation, restrictions and the empty case. Finite maps alone cannot cover arbitrary functions.

## Dependency-ready examples

The [ready order](https://github.com/aabaa/mizar-evo/blob/605bc144904599b4e6d060f5b9f67861cf863134/doc/design/todo.md#ready-order) requires X-ORDER and M1b for pilot implementation. [M1b](https://github.com/aabaa/mizar-evo/pull/74) and [strict LRAT checking](https://github.com/aabaa/mizar-evo/pull/81) are in that revision. On 16 December the local `mizar-test` suites `foundation_pin` (80) and `module_imports` (25) passed with Vampire 4.9 and `MIZAR_SAT_CHECK_CADICAL` set to CaDiCaL 3.0.0, including the missing inclusion control. This establishes the strict predicate import prerequisite. Importing the resulting theorem in another module needs its own check.

### First source pair

Base alone owns `SubsetDef`. The [exact pilot](https://github.com/aabaa/mizar-evo/blob/605bc144904599b4e6d060f5b9f67861cf863134/doc/design/todo.md#first-source-pairs-to-freeze) below illustrates the two source roles. X-BASE needs S-PKG at F and R0 at I. Pin the Foundation revision, package/version/source key, bytes and digest, module, typed declarations, dependencies, assumptions and locations. Recheck inherited identities on each extension. Require both `in` occurrences to select positive `core.in` with x first. A primitive-only prelude may refuse unsupported competition without waiting for general overloads or chains.

```mizar
definition
  let X, Y be set;
  pred SubsetDef: X c= Y means
    for x being object st x in X holds x in Y;
end;

theorem SubsetTrans:
  for X, Y, Z being set st X c= Y & Y c= Z holds X c= Z
  by SubsetDef;
```

1. **M-SEQ and M1a.** Use the actual Base source and prelude locally. Add the theorem there and check `SubsetTrans` by `SubsetDef` through the normal proof route. M-SEQ needs X-BASE at F and S-LOCAL plus X-BASE at I. M1a consumes M-SEQ, S-PKG and S-CLAIM.
2. **M1b.** In a second module import the admitted subset definition through its contract only. Check the identical theorem and citation above with strict closure and atomic export. M1b needs M1a and S-IMPORT, with SAT-CHECK at V. Exercise adequate non-SAT evidence first and require the independent witness for the SAT variant.
3. **M1c.** Independently check the strict M1b client proving `SubsetTrans` by `SubsetDef`. M-EXPORT takes M1a at I and M1b at V. M1c takes M-EXPORT at I. Pin source bytes, dependencies, processor, Base, Formal, executables, codec and policy. Check source-to-AST fidelity, resolve independently and generate reference obligations R. Verify complete, exact coverage and P ⇒ R for production obligations P with their contexts and prerequisites. Reject missing or duplicate rows. Check production validity separately against Kernel evidence. The [Formal handoff](https://github.com/aabaa/mizar-evo-formal/issues/60#issuecomment-7651586042) leaves compatible pins and actual Tracer and Translation Checker readiness open. Any schedule change needs separate approval.

**Controls.** Delete only `& Y c= Z`, retaining all binders and the same citation. Require a well-formed unproved obligation. Unsupported syntax and timeout cannot satisfy this control. Separately change only the importing module's dependency identity and reject the original receipt. Reject foreign substitutions, weaker cached methods and interrupted publication.

### Downstream X-MML work

1. After X-ORDER and M1b, reuse the accepted imported theorem in an **additional** client. Derive W ⊆ Z from W ⊆ X, X ⊆ Y and Y ⊆ Z with two citations of `SubsetTrans`. Remove the middle premise as a separate proof control. This three-link example cannot stand in for M1b or M1c. Escalate missing structured proof support to M-PROOF. Record an original example separately.
2. For constructions use M-DEF with X-REL at F and M-ACT, M1a, X-REL and **S-FRONT** at I. S-FRONT supplies the reference syntax for checking refinements. Prove the empty construction and T2, intersection and T17/T19, union and T7 as each becomes ready. Combine them in the [downstream tests](../../mathematics/set_theory/boolean_sets/README.md#test-matrix), then T23. BOOLE T1–T8 form a small whole-article candidate once difference and symmetric difference are included.
3. Reconcile every article. X-MML adds X-STD, S-REFINE and S-DEPS at V. [G2](https://github.com/aabaa/mizar-evo/blob/7f5d58ad9d4c2bd4267d9b0b5d1a9e790ea7d37f/doc/design/release_criteria.md#g2--native-library-covering-at-least-100-legacy-mml-articles) requires the whole candidate checked under release policy, without placeholders. Use compatible processor, Base, MML and Formal pins and common toolchain and evidence identities. Include the same closure in G1 performance and G3 independent validation. G3 also requires X-FORMAL, independent obligations and checked sufficiency of production obligations, with production validity assessed separately.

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

Retain the conditional [reviewed active-hour scenarios](https://github.com/aabaa/mizar-evo/blob/7f5d58ad9d4c2bd4267d9b0b5d1a9e790ea7d37f/report.md#estimation-method-and-limits). X-MML includes the pilot and assumes 3/8/18 large units per article plus 20/40/100 outside Base. Exclude processor (including #33's allowance), Base, Formal, separate integration, full regressions and waiting.

| Scope | Low | Base | High |
| --- | ---: | ---: | ---: |
| X-ORDER | 1.3 | 1.6 | 5.7 |
| X-MML | 212.9 | 878.7 | 4,009.0 |
| G2 | 6.7 | 26.2 | 126.6 |
| Sum of displayed values | 220.9 | 906.5 | 4,141.3 |

X-REL and X-NUM may prepare independently after X-BASE. Reconcile both for X-DATA. Parallelize disjoint proof families after common definitions, serialize shared edits and reserve sealed runs exclusively. Keep the planning overlap factors 1.139/1/1. The [six-article sample](first100/README.md#recalibration-sample) measures indexing only. There is no native throughput estimate.

Historical inputs were checked against [MML main at 71bdc7d](https://github.com/aabaa/mizar-evo-mml/tree/71bdc7d6979c9caf7163af3415418218689c31dd) and [Base at 65c5d3e](https://github.com/aabaa/mizar-evo-base/tree/65c5d3ee4e222708cb98bb49598f79ff61a2abf6). The admitted English specification and [Batch 19A](https://github.com/aabaa/mizar-evo/blob/092f6fc3c688420c1fa8e80d789cb806d91ab37f/doc/design/spec_phase4_19a_decisions.md#q6--delivery-and-quality) are unchanged at the reviewed [#28 planning revision](https://github.com/aabaa/mizar-evo/pull/28). Both #28 and the stacked #33 were pending at the time.

The [G2 source lock](../../provenance/mml-source.lock.json) fixes **8.1.15 / 5.106.1517**. The [library certification table](https://github.com/aabaa/mizar-evo/blob/092f6fc3c688420c1fa8e80d789cb806d91ab37f/doc/spec/en/20.algorithm_and_verification.md#library-certification) uses **8.1.15 / 5.94.1493**. Its XBOOLEAN and MARGREL1 references do not change the G2 lock or bring rank 101 inside it. Reconcile editions and the Boolean literal and representation proofs with Base before use.
