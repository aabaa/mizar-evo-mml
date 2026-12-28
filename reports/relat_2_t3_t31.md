# RELAT_2 · Antisymmetry and transitivity

29 December 2026 JST · MML parent `d6ae609656ef89994863229159505a1b086a7709`

**Two bounded comparison passes in four runs.** No formal admission, certificate, pin change, item or article credit.

## Two tests for a proposed order

[WELLORD1 D4](../doc/design/first100/items-01-25.tsv#L1465) requires both properties. On three points, the arrows a → b and b → c pass antisymmetry and fail transitivity until a → c is added. All four arrows on two points pass transitivity and fail antisymmetry. Neither test decides whether a relation is a well-order.

* [T3](../mathematics/set_theory/relations/diagonal_deletion.miz) says R is antisymmetric on X iff deleting the identity on X makes R asymmetric on X. If two opposite edges survived, antisymmetry would identify their endpoints, placing the edge on the deleted diagonal. Conversely, opposite edges with distinct endpoints would both survive. X is arbitrary, and R can have edges outside X.
* [T31](../mathematics/set_theory/relations/field_transitivity.miz) says R is transitive on its field iff every path x → y → z in R has the edge x → z in R. The first two points have outgoing edges and the last an incoming edge. This supplies the three field guards. The reverse direction applies the unrestricted rule.

Both public statements keep [RELAT_1 D1 and A41](../doc/design/first100/items-01-25.tsv#L798), so each member of R is an ordered pair of objects. Only `base.relations` is imported. [RELAT_2 D4–5](../doc/design/first100/items-01-25.tsv#L1281) test both endpoints in X. [Identity](../doc/design/first100/items-01-25.tsv#L868) tests first-coordinate membership and equality, in the corresponding order for each edge. [Difference](../doc/design/first100/items-01-25.tsv#L22) excludes that test. [D16](../doc/design/first100/items-01-25.tsv#L1293) applies D8 on [the field](../doc/design/first100/items-01-25.tsv#L823), expanded as membership in either [projection](../doc/design/first100/items-01-25.tsv#L332). Private predicates abbreviate these tests. No constructor existence is claimed.

## Selection

The fixed Base tree has no representation for the enumeration over ω in [FINSET_1 D1](../doc/design/first100/items-26-53.tsv#L772), the finite subsets in [FINSUB_1 D5](../doc/design/first100/items-26-53.tsv#L1494), or the cardinal and equipotence interface of [CARD_1 D1–2](../doc/design/first100/items-26-53.tsv#L860). FINSUB_1 T1–9 concern closure of families under set operations. No finite comparison ran.

The screen extended the [previous corpus](xboole_1_access.md) through the ZFMISC_1 T135/T137/T138 STOP, totaling 258 distinct headers and 83 reports. It also checked the later Base compatible-union, adjunction and closure work. All HOLD, STOP and NO-RETEST boundaries remain. T3 changes edges on one fixed region. Square restriction, connectedness, inclusion asymmetry and diagonal existence have different guards or conclusions. T31 changes the quantification of paths in one graph. It makes no projection equality, restriction, order transport or composite construction claim. T4 was too close to the reverse of T3, and T27 expands to T31 via composition.

## Source and evidence

[Locked MML 5.106.1517](../provenance/mml-source.lock.json), [rank 16](../doc/design/first100/articles.tsv#L17), Edmund Woronowicz and Anna Zalewska, © Association of Mizar Users. Inclusive source and abstract lines. SHA-256 covers the statement bytes including LF, then the passing native source.

| Item | Statement / item / abstract | Exit and wall seconds | SHA-256 |
| --- | --- | --- | --- |
| [T3](../doc/design/first100/items-01-25.tsv#L1297) | 185–186 / 185–221 / 112–113 | 1 · 0.19 → 0 · 0.21 | `fbfbeaa3b7949c9512ea60db06831ba000a5f840270128f3b8a5178e1568c2b9`<br>`db318c6be4bcf35fa4c226e9e5c70903c88591b9abd1a1ee31461d5de8679ac8` |
| [T31](../doc/design/first100/items-01-25.tsv#L1331) | 968–969 / 968–986 / 243–244 | 1 · 0.20 → 0 · 0.23 | `71ed51600a92d4468ef9b823f00f7de51370aefdc9dc84f225da285661b3f693`<br>`d672f0e1b225633b44c4b8de2c59ac0108c9fadf053105bc0bc8ef31e382e2c2` |

Comparator `b909a5faba5cb31877c17e0d6f6359db3972eb55`, Base `5686bd5733c05520f8a81a61c43126ba437923dc`. Sequential `cargo-mizar mizar verify --locked --offline --message-format json` with fresh targets on CPU 6, one job, 55 CPU seconds, 59 wall seconds and 2 GiB address space per run. Peak RSS 35,452 KiB.

T3 initially returned `subset.source.unsupported_or_inconsistent`. The block lacked the explicit witness required by the source profile. The correction exhibited the shared endpoint and specialized both tests. T31 returned `kernel.theorem.unproved`. The correction separated the field disjunctions and instantiated each rule at the given triple. Neither diagnostic located a step. Both headers stayed fixed.

The offline audit checked 38 source spans, pinned inputs, commands, streams and retained bytes. A separate parser evaluated both sides of each native header against direct set operations on four points. T3 matched on 1,048,576 graph and carrier pairs, T31 on 65,536 graphs. With X the whole carrier, 8,160 graphs passed only antisymmetry and 490 only transitivity. These checks are bounded. Local raw evidence, including failed inputs and separately held GPL references, is in `/tmp/original-laws.zcj3GIkt/raw.tar.gz`.
