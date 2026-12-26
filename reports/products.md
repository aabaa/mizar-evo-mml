# Cartesian products in ZFMISC_1

This review uses MML 5.106.1517, [article 9](../doc/design/first100/articles.tsv)
and its [item inventory](../doc/design/first100/items-01-25.tsv). Line ranges
refer to the locked 57,358-byte article. T numbers identify published items.
The optional Th names are local to the source. In particular Th87 is T88.

## Existing proofs and specializations

Direct means the existing law has the same content up to variable names,
logical grouping and symmetry of equality. Derived rows give the steps
from existing results. Neither category received a new standalone test.

| Item | Lines | Local name | Correspondence and native dependencies |
| --- | --- | --- | --- |
| T84 | 1117–1124 | Th83 | Derived. For R ⊆ X × Y and z ∈ R, SubsetDef puts z in X × Y. CartesianProductDef then supplies x ∈ X and y ∈ Y with z = (x,y). No pair shape is assumed for z. |
| T85 | 1126–1148 | Th84 | Derived. For z ∈ (A × B) ∩ (C × D), CartesianProductIntersection and CartesianProductDef give a single representation z = (x,y) with x ∈ A ∩ C and y ∈ B ∩ D. |
| T87 | 1176–1177 | — | Direct. CartesianProductMembership gives (x,y) ∈ X × Y iff x ∈ X and y ∈ Y for arbitrary objects. Also the content of local L544. |
| T90 | 1241–1263 | Th89 | Pending in its literal form X × Y = ∅ iff X = ∅ or Y = ∅. CartesianProductInhabited proves the positive criterion below. |
| T91 | 1265–1289 | — | Derived. In T110 put C = B and D = A. Keep both nonemptiness hypotheses and project A = B from the conclusion for A × B = B × A. |
| T95 | 1363–1386 | Th94 | Derived. Given X ⊆ Y, combine it with Z ⊆ Z by SubsetDef. Apply CartesianProductMonotonicity to (X,Z,Y,Z) and (Z,X,Z,Y) and conjoin the results. |
| T96 | 1388–1394 | Th95 | Direct. CartesianProductMonotonicity takes A ⊆ C and B ⊆ D to A × B ⊆ C × D. |
| T99 | 1452–1497 | — | Derived. Apply T100 to (X,Z,Y,Z) and (Z,X,Z,Y), use Z ∩ Z = Z by SetIntersectionDef and extensionality, and retain both equalities. |
| T100 | 1499–1515 | Th99 | Direct by equality symmetry. CartesianProductIntersection has (A × B) ∩ (C × D) = (A ∩ C) × (B ∩ D). Take (A,B,C,D) = (X₁,Y₁,X₂,Y₂). |
| T101 | 1517–1526 | — | Derived. For A ⊆ X and B ⊆ Y apply T100 to (A,Y,X,B). Reduce A ∩ X to A and Y ∩ B to B by [SubsetIffIntersection](../mathematics/set_theory/inclusion/intersection_order.miz) and intersection commutativity. Thus (A × Y) ∩ (X × B) = A × B. |
| T110 | 1669–1717 | Th109 | Derived. From inhabitants of A and B obtain one of A × B by CartesianProductInhabited. With A × B = C × D apply CartesianProductFactorRecovery for A = C and B = D. The reverse witness conversion also holds. No premise on C or D is needed. |
| T113 | 1843–1849 | — | Derived. For an object e in both products, SetIntersectionDef gives membership in their intersection. T100 transports e into (A ∩ C) × (B ∩ D). |

## Interpretation of the premises

Write H(S) for existence of an object in S. This is shorthand in the review.
XBOOLE_0 D1 (51–53) defines emptiness by absence of such an object.
Classical double negation gives H(S) for the nonempty type in T115.
For inequality to the empty constant, XBOOLE_0 T7 (327–329) gives H(S),
using L245 (245–250). Conversely any witness excludes equality by D1 and
the emptiness of the designated set (D2, 69–70 and A104, 201–202).
This is a source-level equivalence. The native premises use existentials.
The comparison leaves the empty-set existence and constructor obligations open.

Base proves H(A × B) iff H(A) and H(B). Negating both sides gives the
absence-of-members version of T90 by De Morgan's law. The original
equalities to the empty constant still require the outstanding bridge.
The positive form suffices for T110 and T91.

TARSKI D5 (126–128) returns an object. Base OrderedPairDef returns a set
usable as an object and represents the inner singleton by a repeated
unordered pair, extensionally the same by TARSKI D1–D2. ZFMISC_1 D2
(96–136) and Base CartesianProductDef both quantify over object coordinates
and object members. This comparison concerns their membership laws.
It does not discharge the source construction or uniqueness obligations.

## New native proofs and open cases

Each successful row is a separate aggregate package result. The proofs
import Base directly. They use object coordinates throughout.

| Item | Lines | Native statement and proof | Direct Base imports |
| --- | --- | --- | --- |
| T92 | 1291–1302 | [ProductSquareCancellation](../mathematics/set_theory/products/product_square.miz) recovers A = B from A × A = B × B by testing (x,x) and applying SetExtensionality. Neither set needs an inhabitant. | relations, product_membership, membership_agreement, extensionality |
| T94 | 1348–1361 | [CommonFactorCancellation](../mathematics/set_theory/products/product_common.miz) uses H(Z) and either X × Z ⊆ Y × Z or Z × X ⊆ Z × Y to infer X ⊆ Y. Fix z ∈ Z and test the corresponding column or row. X may be empty. | relations, subset, product_membership |
| T114 (Th113) | 1854–1865 | [InhabitedProductInclusion](../mathematics/set_theory/products/product_inclusion.miz) uses A × B ⊆ C × D and H(A × B) to infer both A ⊆ C and B ⊆ D. Transport each source pair. Decompose one source member to supply a fixed coordinate for each projection. | relations, subset, product_membership |

The last two statements curry the inclusion premise before the witness
premise. Neither requires an inhabitant of a target factor. Without H(Z),
both common-factor inclusions could hold for arbitrary X and Y. Without
H(A × B), an empty B could conceal failure of A ⊆ C.

Two independent attempts stopped at the repair limit. Neither proof enters
the candidate.

* **T89 (1186–1207)** requires agreement of membership on every ordered
  pair to imply equality of the two products. Every member on either side
  is a pair by CartesianProductDef, so the intended argument extends the
  agreement to all objects before applying SetExtensionality. The first
  package failed the single-file path check. Moving the unchanged entry
  to the package source root gave `kernel.theorem.unproved`.
* **T115 (1869–1885)** assumes H(A) and either A × B ⊆ C × D or
  B × A ⊆ D × C, and concludes B ⊆ D. Both the initial transfer argument
  and its explicit two-direction repair gave `kernel.theorem.unproved`.
  A mathematical consequence of T114 remains available. For any b ∈ B
  choose a ∈ A. The applicable source product has member (a,b) or (b,a),
  respectively. T114 gives B ⊆ D in either case, hence b ∈ D. The test
  is vacuous for empty B. This derivation has no successful native consumer.

## Dependency evidence and limits

| Existing module | Evidence reused | Role |
| --- | --- | --- |
| Base relations, subset | Fixed tree, also imported by the prior order and intersection checks | Pair, product, intersection and subset laws |
| Base product_membership, ordered_pair_injectivity, intersection_bounds | Base #10 product, ordered, bounds | T87, coordinate identification and intersection bounds |
| Base product_order, product_intersection | Base #11 order-1, meet | T96 and T100. The latter imports monotonicity, pair injectivity, membership, bounds and subset antisymmetry. |
| Base product_inhabited, product_factors | Base #11 inhabited, factors | Witness equivalence and recovery from an inhabited equal product |
| MML intersection_order | Prior MML order package | T101 uses its absorption equivalence. The package also imports subset_trans. |

The Base #12 nested and order receipts corroborate reuse of the same
product modules. No #12 entry is a dependency. The existing MML order
comparison used the earlier Base #10 snapshot. Its entry and relevant
Base sources agree with the fixed inputs. No combined T101 test was run.

The MML parent is `f0e940b9d4b82f44d2150223268cd3098a7fa552`.
The local Base staging commit `26a2ba810460922ecd94ccf0ed925c7df26ff093`
has the supplied #11 tree `ff3cb69b27cd76a24e68a6fc949460851dfbb008`.
The prebuilt comparator at `b909a5faba5cb31877c17e0d6f6359db3972eb55`
ran `cargo-mizar mizar verify --locked --offline --message-format json`
on isolated single-entry packages with unchanged source bytes, staged as
top-level modules. Successful runs returned exit 0 and JSON success.
The comparison does not test repository path resolution as a group.

Independent parent review, official pins, declaration admission and
individual Kernel certificates remain open. This review assigns no item
credit or article completion.
