# Recovering a partial function from its total extensions

**FUNCT_2 T89–T91 · [Isolated comparison passed](#isolated-comparison).**
If g contains an edge missing
from f, we can exhibit a total extension of f that disagrees with g at
that input, unless the input is vacant in f and Y has just one element.

## Exact statements

[Locked MML 5.106.1517](../provenance/mml-source.lock.json), article 23,
*Functions from a Set to a Set*, Czesław Byliński, © Association of Mizar
Users. MML owns all three items. The public numbers come from the abstract.
The local proof labels differ by one.

| Original | Local label | Statement / full item / abstract lines | SHA-256 of statement bytes |
| --- | --- | --- | --- |
| [T89](../doc/design/first100/items-01-25.tsv#L1969) | Th88 | 1511–1513 / 1511–1545 / 552–554 | `71e384c259a3665e3cf633babc48c21284b23502d533679671d6c2c1676ead50` |
| [T90](../doc/design/first100/items-01-25.tsv#L1970) | Th89 | 1547–1549 / 1547–1600 / 556–558 | `db77656068b421b615bd37fed96080c878db42239351d4f933c4055f567334ac` |
| [T91](../doc/design/first100/items-01-25.tsv#L1971) | none | 1602–1604 / 1602–1605 / 560–562 | `20b2cd85086feace20bf19198256076c161606b820ee8b5d6f16570567ebaf34` |

Each digest includes the theorem line and original line endings. Following
the [reserve](../doc/design/first100/items-01-25.tsv#L1848), quantify universally
over sets X,Y and over f,g of type PartFunc of X,Y. Write E(f) for TotFuncs f
on **these same carriers**. The variable y ranges over objects.

* **T89** (dom g ⊆ dom f ∧ E(f) ⊆ E(g)) ⇒ g ⊆ f.
* **T90** (E(f) ⊆ E(g) ∧ (∀ y, Y ≠ {y})) ⇒ g ⊆ f.
* **T91** ((∀ y, Y ≠ {y}) ∧ E(f) = E(g)) ⇒ f = g.

## Definitions and set existence

Write F(u,v) for ⟨u,v⟩ ∈ F. By [PARTFUN1](../doc/design/first100/items-01-25.tsv#L1603),
[RELSET_1](../doc/design/first100/items-01-25.tsv#L1527) and
[FUNCT_1 D1](../doc/design/first100/items-01-25.tsv#L1057), a partial map is a
subset of X × Y with at most one output per input. The
[subset type](../doc/design/first100/items-01-25.tsv#L600-L601) has its usual
meaning since the power set contains the product itself. This excludes nonpairs.
[Domain](../doc/design/first100/items-01-25.tsv#L813) is the
[first projection](../doc/design/first100/items-01-25.tsv#L332), so u ∈ dom F
means ∃ v, F(u,v).

[RELSET_1 D1–D2](../doc/design/first100/items-01-25.tsv#L1531-L1532) test the
conclusions on pairs of elements of X,Y. This is ordinary graph inclusion
or equality. Every actual edge supplies both elements by the product bound
and [TARSKI T1](../doc/design/first100/items-01-25.tsv#L4). If either carrier
is empty both graphs are empty, so even the [fallback element](../doc/design/first100/items-01-25.tsv#L600)
cannot give an edge. The comparisons of domains and extension sets use
[ordinary inclusion](../doc/design/first100/items-01-25.tsv#L8) and equality.

By [PARTFUN1 D5](../doc/design/first100/items-01-25.tsv#L1681), an object H
belongs to E(f) exactly when H itself is a partial map on X,Y,
[dom H = X](../doc/design/first100/items-01-25.tsv#L1646), and
[f tolerates H](../doc/design/first100/items-01-25.tsv#L1662). Substitute H
for the equal witness in D5, or use H as that witness. Tolerance means

> ∀ u,v,w, (f(u,v) ∧ H(u,w)) ⇒ v = w.

Indeed, shared edges put u in both domains, and on a common input both
outputs exist and are unique. These are precisely the
[defined values](../doc/design/first100/items-01-25.tsv#L1064). No evaluation
outside a domain is used.

The following bounds suffice in ordinary Tarski–Grothendieck set theory.
By [pairing](../doc/design/first100/items-01-25.tsv#L6-L7) and union form
S = X ∪ Y. The [ordered pair](../doc/design/first100/items-01-25.tsv#L13)
{{u,v},{u}} lies in 𝒫(𝒫(S)) for u ∈ X, v ∈ Y. Its common elements across
the two components form {u}, and their union is {u,v}, which recovers v
once u is known, also when v = u. Separate the pairs with the indicated
coordinates to form [X × Y](../doc/design/first100/items-01-25.tsv#L412-L414).
Separate the D5 condition inside 𝒫(X × Y) to obtain E(f). Every D5 witness
lies in that bound. Each [separation](../doc/design/first100/items-01-25.tsv#L16)
uses only [replacement](../doc/design/first100/items-01-25.tsv#L12) on the
partial identity that returns its argument exactly when the test holds.

## Hand proof

Fix E(f) ⊆ E(g) and an arbitrary member of g. Write it as ⟨x,b⟩, so x ∈ X
and b ∈ Y. For any d ∈ Y, separate a graph H from X × Y by the rule

> H(u,v) ⇔ f(u,v) ∨ (u ∈ X ∧ u ∉ dom f ∧ v = d).

Both alternatives lie in the product. On each occupied input of f the
first alternative gives exactly its unique output and the second is
impossible. On each remaining input of X only d occurs. Thus H is a
partial map, dom H = X, and H agrees with f on dom f. Consequently
H ∈ E(f) ⊆ E(g). Totality gives some H(x,w), and tolerance with g gives
w = b. Substitution into the rule yields

> f(x,b) ∨ (x ∉ dom f ∧ b = d).

**T89.** Take d = b. Since x ∈ dom g ⊆ dom f, the second alternative is
impossible. Thus every member of g belongs to f.

**T90.** Since b ∈ Y and Y ≠ {b}, there exists d ∈ Y with d ≠ b.
Otherwise Y and {b} have the same members and are equal by
[extensionality](../doc/design/first100/items-01-25.tsv#L5). With this d
the second alternative is again impossible. Hence g ⊆ f without any
domain assumption. Only one value was chosen for all vacant inputs.

**T91.** Equality gives both inclusions of extension sets. Apply T90 first
to f,g and then to g,f with the same guard. Every object belongs to f
iff it belongs to g, so extensionality gives f = g.

If Y is empty no initial g-edge exists, even when X is inhabited and
there are no total maps. With X empty the only graph is empty and total.
To see why the guards matter, take X = {x}, Y = {b}, f empty and
g = {⟨x,b⟩}. Both extension sets equal {g}, yet g ⊈ f. Here T89's domain
condition and T90–T91's nonsingleton condition all fail.

## Independence and checks

[T88](function_agreement.md) starts from graph inclusion. It cannot
recover an edge, as the singleton example shows. [PARTFUN1 T72 and
FUNCT_2 T84](total_extensions.md) identify particular extension sets.
The earlier selection left construction and variation of extensions open.
The displayed separation supplies both. A single common completion as in
PARTFUN1 T67 would be insufficient. For X = {x}, Y = {a,b} with a ≠ b,
the empty map and x ↦ b share a completion, but x ↦ a separates their
extension sets. The construction neither joins arbitrary compatible maps
nor overwrites an existing row.

The comparison at [MML #50](subset_1_t15.md) concerns relative complements.
Base #54–57 concern listings and indices. None supplies a premise here.
No use of #58, Seg, or a held or stopped result. All STOP, HOLD and
NO-RETEST decisions stand.

A fresh finite diagnostic used all 64 pairs of subsets of a three-object
universe as carriers. It filtered candidate graphs including a possible
nonpair and compared D5 membership with all assignments to vacant inputs.
Among 8,296 ordered partial-map pairs, the hypotheses held in 1,360,
1,168 and 325 cases for T89, T90 and T91 respectively. Every conclusion
held in those cases. Removing the guards gave 183 inclusion failures and
294 equality failures, all with singleton targets.

## Isolated comparison

The original #51 derivation at `795f865` was hand work only.
[ExtensionRecovery](../mathematics/set_theory/functions/extension_recovery.miz#L94-L136)
checks one conjunction. Its three implications start at lines 103, 115 and
126. D5 excludes every candidate except a total map on X,Y from **both**
families. On every such H, inclusion therefore tests implication between
the two agreement predicates and equality tests equivalence.

[Complete](../mathematics/set_theory/functions/extension_recovery.miz#L139-L320)
filters X × Y with a private bounded membership definition. It proves
coverage, single-valuedness and agreement for each d ∈ Y.
[Recover](../mathematics/set_theory/functions/extension_recovery.miz#L323-L494)
starts with a g-edge, so even the first default needs no inhabitance
hypothesis. If the edge is missing, every d ∈ Y equals b, and b ∈ Y
gives the reverse inclusion in the singleton test.
[T91](../mathematics/set_theory/functions/extension_recovery.miz#L525-L594)
applies recovery in both directions. No completion or earlier theorem
is supplied as a premise.

The [fixed inputs](funct_2_t32_t34.md#isolated-comparison-evidence) matched
the prior SHA-256 manifest. Only `base.relations` and `base.subset` were
imported. Comparator `b909a5faba5cb31877c17e0d6f6359db3972eb55` ran
`mizar verify --locked --offline --message-format json` on CPU 6 with
one job, 55 CPU seconds, 59 wall seconds and 2 GiB address space per
attempt. Each had fresh input, home, Cargo home, target and scratch paths.

| Attempt | Exit and JSON result | Wall seconds | Input SHA-256 |
| --- | --- | ---: | --- |
| 01 | 1 · `kernel.theorem.unproved` | 0.57 | `863583a684d2274962a4d11427bfb858c733e91862c4eb67130f68730648d5f2` |
| 02 | 0 · `success: true` | 0.61 | `fdbc20af2c0757cc423c453cd0cff7a9452bbb6bcf87c9eaab8860a4da76e2f5` |

The diagnostic gave no step. Several inferences exceeded the
[six-atom Boolean check](https://github.com/aabaa/mizar-evo/blob/b909a5faba5cb31877c17e0d6f6359db3972eb55/crates/mizar-kernel/src/checker.rs#L4963-L5000).
The sole correction separated the row cases, projected the relevant
hypotheses and derived each guarded inclusion separately. Definitions and
statement stayed byte-identical. Both stderr streams were empty.

Local evidence at `/tmp/funct2-extensions.wRVUwZjp/raw.tar.gz` includes
both packages, commands, streams, resource logs, origin spans, proof diff
and independent audit. One package result, no individual certificates,
admission, pin change or article credit. All prior exclusions stand.
