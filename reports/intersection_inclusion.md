# Inclusion and intersection in the locked MML edition

**Three new exact statements** passed together in one native development
comparison. [The new module](../mathematics/set_theory/inclusion/intersection_inclusion.miz)
uses arbitrary sets, including empty sets. Membership ranges over objects.
No finiteness assumption is needed.

## XBOOLE_1, rank 4

| Original item and lines | Native theorem | Statement and proof |
| --- | --- | --- |
| T18, 202–207 | `SubsetOfIntersectionLeft` | A ⊆ B ∩ C implies A ⊆ B. Compose the premise with the left projection of the Base bounds by T1. |
| T20, 220–229 | `GreatestLowerBoundIsIntersection` | If A ⊆ B, A ⊆ C and every set V with V ⊆ B and V ⊆ C satisfies V ⊆ A, then A = B ∩ C. Apply T19 to A and the universal premise to B ∩ C, then use Base antisymmetry. |
| T26, 321–334 | `IntersectionMonotoneLeft` | A ⊆ B implies A ∩ C ⊆ B ∩ C. Instantiate T27 with C in both second positions and prove C ⊆ C from `SubsetDef`. |

`SubsetGlbDef` abbreviates all three T20 premises for the proof. The theorem
states them in full. The witnesses are existing sets. No constructor or
axiom was added.

## Earlier results matched against the original members

The [pilot](inclusion.md) and [seven-law comparison](intersection.md) lacked
the locked article bytes for fresh comparison. The member check below now
supports these matches. Earlier results retain their original evidence.

| Original item and lines | Native correspondence | Scope |
| --- | --- | --- |
| TARSKI D3, 71–73 | Base `SubsetDef` | Exact object membership implication. Reflexivity is proved as needed, with no automatic registration. |
| TARSKI T2, 29–30 | Base `SetExtensionality` | Exact equality conclusion from membership equivalence for every object. |
| XBOOLE_0 D4, 102–124 | Base `SetIntersectionDef` | Membership in both factors. Constructor admission remains open. |
| XBOOLE_1 T1, 33–34 | MML [SubsetTrans](../mathematics/set_theory/inclusion/subset_trans.miz) | Exact transitivity with both premises. |
| T16, 168–196 | [IntersectionAssociativity](../mathematics/set_theory/inclusion/intersection_nested.miz) | Exact (A ∩ B) ∩ C = A ∩ (B ∩ C). |
| T17, 198–200 | Base `IntersectionLowerBound` | Left conjunct A ∩ B ⊆ A. |
| T19, 209–218 | Base `IntersectionGreatestLowerBound` | Right-to-left implication from both inclusions into the factors to inclusion into their intersection. Its other direction also entails T18. |
| T27, 336–351 | [IntersectionMonotonicity](../mathematics/set_theory/inclusion/intersection_order.miz) | Exact A ⊆ C and B ⊆ D imply A ∩ B ⊆ C ∩ D. Original (X,Y,Z,V) correspond to (A,C,B,D). |
| T28, 353–364 | `SubsetIffIntersection` | Forward direction of A ⊆ B iff A ∩ B = A. No duplicate theorem. |

T18 and T26 provide direct interfaces to existing consequences. No additional
item credit is assigned for projections or specializations. The other four
laws from #11 remain unnumbered here. The [100-article inventory](../doc/design/first100/README.md),
[item rows](../doc/design/first100/items-01-25.tsv) and pilot selections are unchanged.

## Source and comparison

Mizar 8.1.15 / MML 5.106.1517, 2026-11-07. [Source lock](../provenance/mml-source.lock.json)
SHA-256 `7b6c61806f0ac9f8acd02a322a61c9372e70d32a549942c614909b6f4c2587cc`.
The coordinating task downloaded the exact official locked distribution and verified its 55,941,120 bytes against
`2ca6aa03a8a19aa1d96e4d80c15e32b59bd789c9aff7b0ca9168834c468e8637`.
All six supplied members matched the lock and member report on recheck.
This establishes byte identity against the lock, without an upstream signature claim.
Original source license under the lock is GPL-3.0-or-later, subject to
[COPYING.interpretation](../licenses/COPYING.interpretation). See [attribution](../NOTICE).
Only mathematical statements were mapped. The native proofs were written independently.

| Member under `mizshare.tar.gz:./mml/` | SHA-256 |
| --- | --- |
| `tarski.miz` | `77b9714ef37fcfd4196c3815828e4004687008f446ec9bb5e4ae0401c74d7ae0` |
| `xboole_0.miz` | `039b9d989864a387dd34584be4558458b66b6ef8d99c72c4d78df9fb2f617fbd` |
| `xboole_1.miz` | `6561c5eb6f3b401ff4520cb68d934981d1cc53ff97fb17930c56d2be08378fc6` |

MML parent `f0e940b9d4b82f44d2150223268cd3098a7fa552`,
[Base](https://github.com/aabaa/mizar-evo-base/tree/2bca74b41cd0e6f9017772feb1d6c5017af3c67e/foundation/src)
and [processor](https://github.com/aabaa/mizar-evo/commit/b909a5faba5cb31877c17e0d6f6359db3972eb55).
Both fresh packages used the #11 manifest and lock, with only `subset_trans`
and `intersection_order` as MML dependencies. No standalone replay.

On 26 December 2026, `cargo-mizar mizar verify --locked --offline --message-format json`
first returned `kernel.theorem.unproved` (exit 1). T20's combined step used
seven atoms, above the [six-atom limit](https://github.com/aabaa/mizar-evo/blob/b909a5faba5cb31877c17e0d6f6359db3972eb55/crates/mizar-kernel/src/checker.rs#L4963-L5010).
Splitting the two inclusions left every statement unchanged. The corrected
package returned one success record, exit 0 and empty stderr. This aggregate
comparison supplies no individual Kernel certificates, official pin validation,
workspace verdict or article completion. Independent review remains pending.
