# Boolean operations on sets — 集合／集合論

This subject directory follows the Iwanami Dictionary of Mathematics subject
organization. MML identities below are source links, not directory or module names.
This is a statement contract, not an accepted theorem library.
Source release and exact source bytes are pinned in the [source lock](../../../provenance/mml-source.lock.json).
See [NOTICE](../../../NOTICE) for attribution and the dated modification record.

In every statement, X,Y,Z range over `set`; x ranges over `object`.
Membership is primitive. No nonemptiness hypotheses are added.

| Subject item | Exact mathematical statement | Original item |
| --- | --- | --- |
| Subset | X ⊆ Y ↔ ∀x:object (x ∈ X ⇒ x ∈ Y); reflexive | [TARSKI:def 3](https://mizar.uwb.edu.pl/version/current/html/tarski.html#D3) |
| Empty attribute | empty(X) ↔ ¬∃x:object (x ∈ X) | [XBOOLE_0:def 1](https://mizar.uwb.edu.pl/version/current/html/xboole_0.html#D1) |
| Empty set | ∅:set = the empty set; existence of an empty set is an obligation | [XBOOLE_0:def 2](https://mizar.uwb.edu.pl/version/current/html/xboole_0.html#D2) |
| Binary union | X ∪ Y:set is the unique U:set with ∀x:object (x ∈ U ↔ x ∈ X ∨ x ∈ Y); commutative, idempotent | [XBOOLE_0:def 3](https://mizar.uwb.edu.pl/version/current/html/xboole_0.html#D3) |
| Binary intersection | X ∩ Y:set is the unique I:set with ∀x:object (x ∈ I ↔ x ∈ X ∧ x ∈ Y); commutative, idempotent | [XBOOLE_0:def 4](https://mizar.uwb.edu.pl/version/current/html/xboole_0.html#D4) |
| Subset transitivity | ∀X,Y,Z:set ((X ⊆ Y ∧ Y ⊆ Z) ⇒ X ⊆ Z) | [XBOOLE_1:1](https://mizar.uwb.edu.pl/version/current/html/xboole_1.html#T1) |
| Empty subset | ∀X:set (∅ ⊆ X) | [XBOOLE_1:2](https://mizar.uwb.edu.pl/version/current/html/xboole_1.html#T2) |
| Union injection | ∀X,Y:set (X ⊆ X ∪ Y) | [XBOOLE_1:7](https://mizar.uwb.edu.pl/version/current/html/xboole_1.html#T7) |
| Intersection projection | ∀X,Y:set (X ∩ Y ⊆ X) | [XBOOLE_1:17](https://mizar.uwb.edu.pl/version/current/html/xboole_1.html#T17) |
| Intersection introduction | ∀X,Y,Z:set ((Z ⊆ X ∧ Z ⊆ Y) ⇒ Z ⊆ X ∩ Y) | [XBOOLE_1:19](https://mizar.uwb.edu.pl/version/current/html/xboole_1.html#T19) |
| Distributivity | ∀X,Y,Z:set (X ∩ (Y ∪ Z) = (X ∩ Y) ∪ (X ∩ Z)) | [XBOOLE_1:23](https://mizar.uwb.edu.pl/version/current/html/xboole_1.html#T23) |

Construction dependencies are obligations, not imported axioms: empty-set
existence uses source Separation (derived from replacement, TARSKI:sch 1);
union existence uses pairing and general union (TARSKI:def 2,4);
intersection existence uses Separation. Uniqueness uses extensionality
(TARSKI:2, from TARSKI_0:2). Definitions must retain sethood and discharge
their existence, uniqueness and declared-property requirements before use.

Downstream examples to check: for W,X,Y,Z:set,
`W ⊆ X ∧ W ⊆ Y ∧ X ∩ Y ⊆ Z ⇒ W ⊆ Z` (introduction, transitivity),
and `X ∩ Y ⊆ X ∪ Z` (projection, injection, transitivity).

## Test matrix

Cases are scenarios; the six selected theorems and two examples count separately.
All positive scenarios must use the normal independent checker.

| Cases | Input shape | Expected outcome |
| --- | --- | --- |
| 1 | Five scoped definitions, with their stated types and construction/property proofs | Accept all existence, uniqueness, sethood and property obligations |
| 2–7 | Each of the six theorem statements above, with exactly its stated premises and a translated proof | Accept each proof; start with transitivity |
| 8–9 | Each downstream example above, referencing the named accepted results | Accept and record actual theorem reuse |
| 10 | Transitivity proof retaining only X ⊆ Y and attempting X ⊆ Z | Reject invalid proof after positive transitivity succeeds |
| 11 | Attempt ∀X,Y:set ((X ∪ Y) ⊆ X) without extra premises | Reject invalid proof |
| 12 | X:set, proving ∅ ∪ X = X and ∅ ∩ X = ∅ | Accept both empty-boundary equalities |
| 13 | A structure G outside set, used as an argument to the set-only subset/union/intersection interface | Reject at the type boundary; no implicit object-to-set coercion |
| 14 | A separate consumer imports the checked subject module and applies transitivity to supplied premises | Accept with certified dependency reuse and measure import/verification costs |

Case 13 protects typing; it does not prove universe correspondence. That remains
a separate exit obligation below. Unsupported syntax, unavailable services and
metadata-only acceptance cannot satisfy any positive or invalid-proof scenario.

## Open obligations

- Universe correspondence: source [TARSKI_0:1](https://mizar.uwb.edu.pl/version/current/html/tarski_0.html#T1)
  makes every object a set; destination structures are objects outside `set`.
  Keep object membership quantifiers and set-only operation arguments, but do
  not claim equivalence of the full universes. A relative-model correspondence
  must justify membership, extensional equality and constructions for this slice.
- Foundation availability: establish destination empty-set/union/intersection
  existence and uniqueness under its existing foundation; do not assume them.
- Proof and import readiness: normal checking must accept the definitions and
  proofs and transport certified dependencies before downstream reuse is measured.

These are unproved obligations. None is a library theorem or a trusted premise.
