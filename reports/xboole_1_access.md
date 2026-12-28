# Reviewing access with four set laws

29 December 2026 JST · MML parent `0a197f1faac3f2f337c8480988ef5ec3ce49a79b`

**Four comparison passes in six isolated runs.** Formal verification remains open. No certificate, admission, pin or axiom change, item credit or article credit.

## One batch of requests

1. **Filter nominations.** The standing list {a,b} is already eligible. Combine it with nominations {b,c,d,e} and filter against {a,b,c,d}. [T30](../mathematics/set_theory/boolean_sets/modular_filter.miz) lets us filter just the nominations. Either way the pool is {a,b,c,d}. If a loses eligibility, skipping the standing list check would keep a by mistake.
2. **Apply exceptions.** Block {b,c} with waivers {c,e}. [T52](../mathematics/set_theory/boolean_sets/nested_difference.miz) lets us remove just b, or remove both blocked names and restore waived members of the pool. Grants are **{a,c,d}**. Adding every waiver would wrongly grant e.
3. **Keep a duty officer.** The duty roster {c,f} meets the pool and misses the effective block {b}. [T84](../mathematics/set_theory/boolean_sets/surviving_overlap.miz) guarantees a duty officer still has access. The same witness c works before and after deletion.
4. **Check another review.** Our grants X and denials Y cover {a,b,c,d,e}. The reviewer reports denials A = {b,e} and grants B = {a,c,d}. [T72](../mathematics/set_theory/boolean_sets/crossed_covers.miz) gives X = B from equal coverage and no grant on either side conflicting with a denial on the other. Omitting e from A breaks coverage alone. Moving c to A or b to B instead breaks one exclusion each.

## Exact correspondence and exclusions

All set variables are arbitrary. Equality means agreement at every object by [TARSKI T2](../doc/design/first100/items-01-25.tsv#L5). [XBOOLE_0 D3–D5](../doc/design/first100/items-01-25.tsv#L20-L22) give the membership clauses. A meeting has a common object and a miss has none. Only Base `SetIntersectionDef` and, for T30, `SubsetDef` are used. Private predicates repeat the quantified premises or target verbatim. No new construction or nonemptiness assumption closes the [open obligations](../mathematics/set_theory/boolean_sets/README.md#open-obligations).

Before comparison we extended [#40’s 248 headers and 80 reports](xboole_1_votes.md) to 251 and 81. All STOP, HOLD and no-retest exclusions remain in force. The screen compared guards and outputs under argument exchanges and singleton tests.

* **T30** gives X ∪ (Y ∩ Z) = (X ∪ Y) ∩ Z when X ⊆ Z. The bound makes X ∩ Z equal X. Full distribution T23 needs no bound. Majority T25 can select a point outside Z.
* **T52** gives X ∖ (Y ∖ Z) = (X ∖ Y) ∪ (X ∩ Z). In XYZ bit order it selects 100, 101 and 111. A masked deletion rejects 111. DeletionAgreement compares two deletions on one carrier.
* **T84** transfers a witness from X ∩ Y to X ∩ (Y ∖ Z) when X misses Z. Y may meet Z elsewhere. Preserving one disjoint set under deletion does not require the inhabited overlap. No graph range or projection occurs.
* **T72** renames X9,Y9 to A,B. Under A ∪ B = X ∪ Y, X ∩ A = ∅ and Y ∩ B = ∅, only 0000, 1001 and 0110 occur in XYAB order. This forces X = B. T107 allows unrestricted overlap outside its region. No within-cover disjointness is assumed.

## Evidence

[Locked MML 5.106.1517](../provenance/mml-source.lock.json), rank 4, Library Committee, © Association of Mizar Users. Same [article digest](xboole_1_votes.md#evidence), [binary and six Base files](function_agreement.md#locked-sources-and-outcomes). Spans are inclusive. Digests cover original statement bytes with line endings and passing native files, respectively.

| Item | Statement / item / abstract | Exit · wall seconds | SHA-256 |
| --- | --- | --- | --- |
| [T30](../doc/design/first100/items-01-25.tsv#L88) | 373–374 / 373–399 / 117–118 | 0 · 0.16 | `833821e0de7259b3ea61d082ba65fd4b1024a455636f7bb7cfe1fb82c476ed14`<br>`b951569e62b9f1ddc0b08f4a5eba74fc5c34eb3aa2ffbdf19a5b15cfa5c46727` |
| [T52](../doc/design/first100/items-01-25.tsv#L112) | 735–736 / 735–755 / 183–184 | 0 · 0.13 | `9839a15308ca599848327da12d5f20a02f8698fb52e5178cb5cc14b407adb806`<br>`ea93f7aa952b5d67fb55a9f9c5181c43c320475f787b058c336f343245527406` |
| [T72](../doc/design/first100/items-01-25.tsv#L133) | 955–956 / 955–967 / 247–248 | 0 · 0.18 | `237885cc2895c8216ab4ae00f9bfb29e2a685c4a8a178144bf17eb1f065a935d`<br>`4323974eb9267d6e331310cad0011f6ab2a2c8757ba6563cc9cb0385a02fb39a` |
| [T84](../doc/design/first100/items-01-25.tsv#L145) | 1104–1105 / 1104–1113 / 283–284 | 1 · 0.13 → 1 · 0.14 → 0 · 0.16 | `01e25b056a0622a448b686f65f9d176e9e927e684ff1e364abf938b67151ec74`<br>`e2fecb3cb830cea39445320282b884612dd9a4da099a22f9088afe86c435ceb8` |

Comparator `b909a5faba5cb31877c17e0d6f6359db3972eb55`, Base `5686bd5733c05520f8a81a61c43126ba437923dc`. Sequential `cargo-mizar mizar verify --locked --offline --message-format json` on CPU 6 with 55 CPU seconds, 59 wall seconds, 2 GiB address space, one job, debug and incremental off, fresh targets.

T84 returned `subset.source.unsupported_or_inconsistent`, then `kernel.theorem.unproved` after naming the premises privately. Neither identified a failing step. The final correction specialized disjointness at the witness and named the existential goal. T72 used a private premise from its first run. All six inputs were distinct and all four public headers stayed fixed.

The audit checked 24 source spans, expanded the abstracts against all six headers, and checked revisions, commands, limits, streams and library copies. A finite audit compared individual premises and outputs on 77,824 set tuples over four points and found a counterexample for every omitted premise. The audit used separate scripts without a comparator replay or human review. Local demo and audit evidence is in `/tmp/el-access.UQ01oSbi/raw.tar.gz`, SHA-256 `63b205f68381b383cae857453f04df4a29c4e20d9bbeb2cb4113d5cabead629a`. GPL excerpts are separate from native inputs.
