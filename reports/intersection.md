# Intersection and inclusion · 26 December 2026 JST

Seven original native laws for arbitrary sets, including empty sets. Both
connected packages passed the local development comparison on the first
attempt. All membership tests quantify over objects.

## Statements and dependencies

[Intersection order](../mathematics/set_theory/inclusion/intersection_order.miz)
uses the existing [SubsetTrans](../mathematics/set_theory/inclusion/subset_trans.miz)
and the [Base bounds](https://github.com/aabaa/mizar-evo-base/blob/2bca74b41cd0e6f9017772feb1d6c5017af3c67e/foundation/src/intersection_bounds.miz).

| Theorem | Statement | Proof |
| --- | --- | --- |
| IntersectionMonotonicity | A ⊆ C and B ⊆ D imply A ∩ B ⊆ C ∩ D | Apply transitivity to each projection of A ∩ B, then use the greatest lower bound of C and D. |
| SubsetIffIntersection | A ⊆ B iff A ∩ B = A | Use extensionality for the forward direction. Transport each member of A across the equality for the converse. |
| IntersectionSandwich | A ⊆ C, B ⊆ D, C ∩ D ⊆ A and C ∩ D ⊆ B imply A ∩ B = C ∩ D | Combine monotonicity and the reverse bound by Base subset antisymmetry. |

[Nested intersections](../mathematics/set_theory/inclusion/intersection_nested.miz)
imports the order module. Its first three equalities follow by applying
Base SetExtensionality to the two object membership conditions. Every
witness is an existing set or an application of Base set_intersection.

| Theorem | Statement |
| --- | --- |
| IntersectionAssociativity | (A ∩ B) ∩ C = A ∩ (B ∩ C) |
| IntersectionExchange | (A ∩ B) ∩ C = (A ∩ C) ∩ B |
| IntersectionInterchange | (A ∩ B) ∩ (C ∩ D) = (A ∩ C) ∩ (B ∩ D) |
| IntersectionRestriction | A ∩ B ⊆ C iff A ∩ (B ∩ C) = A ∩ B |

For the last equivalence, the hypothesis keeps A ∩ B below B ∩ C by
the greatest lower bound property. Apply IntersectionSandwich with
(A, B ∩ C, A, B). Conversely, any member of A ∩ B then belongs to
A ∩ (B ∩ C), hence to C. The argument also works when only the common
part lies in C.

## Scope of the comparison

MML parent `ffe207a01cc7789875ed153ffc2ee2035ba5bcd7`, Base path
dependency `2bca74b41cd0e6f9017772feb1d6c5017af3c67e`, processor
`b909a5faba5cb31877c17e0d6f6359db3972eb55`. The order package includes
subset_trans and intersection_order. The final package adds intersection_nested
as the entry. Both returned success with
`cargo-mizar mizar verify --locked --offline --message-format json`.
These are aggregate development results. Official pins, constructor
admission, individual Kernel certificates and independent review remain open.

The [lock](../provenance/mml-source.lock.json) and [inventory](../doc/design/first100/README.md)
place the prerequisites at TARSKI D3 and T2, XBOOLE_0 D4 and XBOOLE_1 T1,
T17 and T19. The [historical contract](../mathematics/set_theory/boolean_sets/README.md)
identifies the projection and introduction statements. The XBOOLE_1
[index](../doc/design/first100/items-01-25.tsv) also records intersection
expressions at T16, T20 and T25–T28. Its constructor lists omit operands
and nesting. The locked upstream archive was unavailable for comparison.
No numbered correspondence, item credit or article completion is claimed
for the seven laws.
