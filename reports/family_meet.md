# Family meet · order 230 · 26 December 2026 UTC

**Isolated comparison passed on the sole correction.** The [native fragment](../mathematics/set_theory/families/meet.miz)
covers the two branches and uniqueness of SETFAM_1 D1 and the laws of
T1 and T3–T5 using a functional relation and a bounded evaluator.
XFAMILY S1–S3 stopped at dependency review. **Zero official items and
zero additional complete articles.** The [X-ORDER criteria](../doc/design/first100.md#coverage-criteria)
still apply.

## Representation and proof dependencies

Write P(x,F) for “for every set Y, if Y ∈ F then x ∈ Y”. Here x is an
**object** and F, Y, I, A and Z are **sets**. The unary operation is
specified by its input and output relation `family_meet(F,I)`. It says

* F ≠ ∅ implies that for every object x, x ∈ I iff P(x,F).
* F = ∅ implies I = ∅.

The conditions are disjoint and exhaustive. The first test alone would
admit every object at ∅. The set-valued function `meet_at(F,A)` filters
Base #26's `common_part(A,F)` by F ≠ ∅. Its specification as the family
meet applies when A ∈ F or F = ∅. For a nonempty F an arbitrary
nonmember A could discard common elements. There is no exported unary
functor `meet(F)` or implicit choice of A in this comparison.

### From a member bound to the original guard

[InhabitedFamilyMeet](../mathematics/set_theory/families/meet.miz#L30)
cites **NonemptyFamilyIntersection** at line 50. The premise of that Base
theorem is A ∈ F. Its witness is the separation of P on A. Specializing
P at A removes the bound. The private `intersection_exists(F)` retains
all five clauses about **one** witness I, including uniqueness among
all sets, the member bounds, the lower-bound equivalence and the
empty-member consequence. If that conclusion failed, each set A would
be excluded from F. Agreement with ∅ and extensionality would force
F = ∅. Thus the theorem obtains the whole existential under F ≠ ∅
without a supplied anchor. Its first clause gives the nonempty branch
of the graph by definition.

[FamilyMeetAtMember](../mathematics/set_theory/families/meet.miz#L90)
separately proves the graph law for the actual evaluator from the two
bounded descriptions and A ∈ F. [EmptyFamilyMeet](../mathematics/set_theory/families/meet.miz#L125)
supplies ∅ directly. [FamilyMeetUnique](../mathematics/set_theory/families/meet.miz#L130)
compares the two default equalities or proves agreement at every object
and applies extensionality. Consequently any two valid evaluations have
the same value. This last substitution and the combination of the cases
into a unary operation are correspondence arguments. The entry checks
the separate statements.

All membership atoms have the positive primitive `core.in` in written
order before any logical negation. For A ∈ F and Y ∈ F the first argument
widens from set to object. For x ∈ Y the right operand is already a set.
In the step from `Void` to `Agreement` (lines 62–75), the set quantifier
covers the same TG domain as the object quantifier in `same_members`.
This relies on the two full-domain guards in Base `foundation/interface.json`.
No source expression passes an object variable to a set-only parameter.
An audit of resolved identities and guards remains open.

### Locked item map

The [subject map](../doc/design/first100/subjects.tsv), [item ledger](../doc/design/first100/items-01-25.tsv)
and [environment map](../doc/design/first100/dependencies.tsv) use rank 12
for SETFAM_1. Line 30 supplies its reservations. Ranges below give source
and abstract lines. Unlabelled source theorems use their abstract numbers.

| Original item and lines | Original obligation and dependencies | Native comparison |
| --- | --- | --- |
| D1, Def1, 34–84 / 30–35 | Set-valued `meet X` with the two clauses above, existence, uniqueness and consistency. The proof separates on ⋃X by XBOOLE_0 S1, uses TARSKI D4 to justify the bound and T2 for uniqueness. | `FamilyMeetDef`, `MeetAtDef` and the four results above use F = X. Both cases covered. The member bound avoids general union. No standalone unary declaration or separate consistency certificate. |
| T1, 89–90 / 40–41 | meet ∅ = ∅ by D1. | `EmptyFamilyMeet` gives both the graph at (∅,∅) and the literal equality for every A. |
| T2, Th2, 92–109 / 43–44 | meet X ⊆ ⋃X by D1 and TARSKI D4. | HOLD. No union construction or comparison attempted. |
| T3, Th3, 111–113 / 46–47 | Z ∈ X implies meet X ⊆ Z by D1. | [FamilyMeetLower](../mathematics/set_theory/families/meet.miz#L179) takes any output I of the graph, derives the nonempty law and specializes P at Z. |
| T4, 115–116 / 49–50 | ∅ ∈ X implies meet X = ∅ by T3 and XBOOLE_1 T3. | [FamilyMeetEmptyMember](../mathematics/set_theory/families/meet.miz#L215) calls the preceding theorem at Z = ∅, converts I ⊆ ∅ to agreement and applies extensionality. |
| T5, 118–137 / 52–53 | X ≠ ∅ and Z ⊆ Y for each Y ∈ X imply Z ⊆ meet X by D1. | [FamilyMeetGreatest](../mathematics/set_theory/families/meet.miz#L241) fixes an object of Z, obtains P using `below_each` and unfolds the graph law. The public premise retains X ≠ ∅. |

For T3–T5 substitute the unique graph output for I. The graph premise
expresses evaluation. Its existence comes from the separate D1 branches.
These three proofs use the graph directly. Only the nonempty existence
proof calls the Base theorem. The prefix also supplies the private
definitions `common_to`, `common_part`, `family_law` and `below_each`.
Its only imports are `base.subset` (TARSKI D3), `base.membership_agreement`
and `base.extensionality` (TARSKI T2). The empty literal and logical
equality use the existing processor context. No general Replacement or
Separation scheme is invoked in the native source.

## XFAMILY · rank 7 · STOP before verification

The SETFAM_1 environment lists XFAMILY. The D1 proof cites XBOOLE_0 S1.
No XFAMILY scheme is a premise of this entry. The fixed Foundation and
#26 provide no established scheme interface for these parameters and
premise checks. The [typing decision](../doc/design/first100.md#tg-sethood-and-static-typing)
also rules out automatic reverse widening.

| Original scheme and lines | Parameters, guards and dependency still needed |
| --- | --- |
| S1 Separation, 25–44 / 24–26 | A() returns a set and P takes an **object**. Obtain a set X with x ∈ X iff x ∈ A() and P(x) for every **set** x. The proof instantiates TARSKI S1 (116–123) with the partial identity restricted by P. Two outputs equal their common input, discharging functionality over objects. A fixed filter in #26 supplies no arbitrary predicate parameter or checked scheme instantiation. |
| S2 Extensionality, 46–65 / 28–32 | X() and Y() return sets and P takes a **set**. Two provided equivalences, each over sets, identify membership with that same P. To conclude X() = Y() the source retypes each object as the same set by TARSKI T1 (26–27) in both directions before T2 (29–30). The object-agreement import alone gives no such static view for P. |
| S3 SetEq, 67–77 / 34–38 | Only P on **sets** is a scheme parameter. X1 and X2 are universally bound sets. Their two set-quantified tests are hypotheses of the implication. The proof applies S2 with those actuals and both premises. That dependency remains open. |

These are review stops, with no processor rejection asserted. The six
projection coherence obligations at 79–99 remain untouched. No predicate
quantification axiom, registration or retyping rule was added.

## Identity and isolation

Mizar 8.1.15 / MML 5.106.1517. The local tar matched the [source lock](../provenance/mml-source.lock.json)
SHA-256 `2ca6aa03a8a19aa1d96e4d80c15e32b59bd789c9aff7b0ca9168834c468e8637`.
All three raw files and their abstracts matched the [inventory](../doc/design/first100/articles.tsv)
in `mizshare.tar.gz`. Original material stays outside the MIT tree.

| Member under ./mml | SHA-256 |
| --- | --- |
| setfam_1.miz | `03be5c83d17211dcd5b196578d259048275bafb8a18895c7e4a21c0f526719c6` |
| xfamily.miz | `d17ea1d9a44bdc899153750d19c5b064fbc1674818acecf20169a6891607ee0d` |
| tarski.miz | `77b9714ef37fcfd4196c3815828e4004687008f446ec9bb5e4ae0401c74d7ae0` |

* MML parent `6d00c7bc19892fb449888031d4f12c8abbd1de57`. The 19 archived
  Base files match `966bd357269e7e20ad62211fa444f634ef034749`.
  This tree has no `base.family_intersection` module.
* The exact Base #26 source `foundation/src/family_intersection.miz` comes
  from `0426f091c1c9096c50434fe4eeabe372d218d6d0`, Git blob
  `301cf7ae04e6dc9f3fd08585f3fcd9abcf95607b`. Its 4,844 bytes match the
  preserved passing entry, SHA-256
  `25b0ef894defb23b376648b0d842d0a7e25caaa7d111a164946809c4d806a1f5`.
  The earlier #26 trial with SHA-256
  `bed0b50ca114137fbc42b8c0f75ce5b42e61290fa63dead3e8fcde35bb144afb`
  failed with `kernel.theorem.unproved`. Its correction passed and ended
  that series. Neither prior entry ran again.
* The only package entry was `mml/src/family_meet.miz`, the exact prefix
  followed immediately by the native fragment including its leading LF.
  Add 153 to fragment line numbers. The fragment depends on this assembly
  and cannot be imported alone. No pending module was installed in Base.
* Supplied processor `b909a5faba5cb31877c17e0d6f6359db3972eb55`,
  binary SHA-256 `d4f752059d3ae98b2dff32e336921e0898db7e2ed8a49cb0fcd8860c8b4df03d`.
  Each isolated package used the #26 manifest with only the relative path
  to the archived Foundation changed, the same lock and empty lib.rs,
  and fresh target and temporary directories. CPU 7, CPU limit 55 s,
  address space 2 GiB, core 0, wall 59 s plus 1 s grace, one job,
  offline, no build. The runner used the absolute path of the fixed binary.

```sh
/usr/bin/timeout --signal=TERM --kill-after=1s 59s "$fixed/cargo-mizar" mizar verify --locked --offline --message-format json
```

| Trial | Fragment SHA-256 | Combined entry SHA-256 | UTC and result |
| --- | --- | --- | --- |
| 01 | `6f8505ddd127f273fcda4f742c91d29a9177e8550c9e2db1567be969bc50bb6c` | `97ae81cf21139f26daf8f6fc8886c1da7aee02cc9a562ddb60b272a5c945ac0e` | 21:32:27.960734–21:32:28.346910, exit 1, `subset.source.unsupported_or_inconsistent` |
| 02 | `320240b1486f441cb8740cb152f9381a85f462d8acfad8062dabd728c57d88ab` | `bdde185921c1742f406562ed332bca1bfdfe85c1effb18e79a61f90dfe72d419` | 21:34:01.431044–21:34:01.830900, exit 0, success true, error null |

Trial 01 identified no failing item. The sole repair gave explicit
witnesses for the evaluator, the member and the lower bound and used
the named lower-bound predicate inside T5. Definitions and theorem
statements stayed fixed. Both stderr streams were empty. All 112 measured
inputs per trial were unchanged. The local evidence directory
`../evidence/family-meet` holds the source review, repair diff, runner and
`runs/{01,02}` with exact packages, streams, exits, times and input hashes.

This is aggregate comparison evidence only. No independent certification,
admission, production use, pin, Kernel, TCB, axiom or coverage change.
All earlier stops and holds remain, including general union, T6, D10,
T58, T53, T54, T89, T115 and XTUPLE_0 T3/T5/D7.
