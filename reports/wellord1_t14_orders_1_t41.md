# Restricting predecessor segments and reversing partial orders

29 December 2026 JST · MML parent `14f14042149569de815c9b281cd403f3c4f02788`

**Two comparison passes, two stops, ten runs.** Only the passing sources are retained in the library. No new axiom, Base pin, formal admission, certificate, item or article credit.

## What the comparisons establish

[WELLORD1 T14](../mathematics/set_theory/orders/restricted_segment.miz) compares the strict predecessors of an object a before and after cutting R to X × X. A predecessor in the cut still points to a in R and still differs from a. The inclusion can be strict. For a single edge b → a with b distinct from a and X = {b}, the cut loses b from the segment of a. Neither a ∈ X nor a well-order is required.

The [segment definition](../doc/design/first100/items-01-25.tsv#L1459) removes {a} from the [inverse image](../doc/design/first100/items-01-25.tsv#L968) of {a} via [Coim](../doc/design/first100/items-01-25.tsv#L1008). Both sides retain the target witness y = a. The proof uses the [square intersection](../doc/design/first100/items-01-25.tsv#L1476) and takes a itself. It needs no T1, field containment or inverse-image construction. [T24](../doc/design/first100/items-01-25.tsv#L1492) cites T14 and T13. T13 restates the stopped T12 containment, so T24 stays out of scope. The locked sources also cite T14 in SURREAL1 line 316 and PCOMPS_2 line 101.

[ORDERS_1 T41](../mathematics/set_theory/orders/converse_partial_order.miz) reverses a partial order on the same X. The [converse test](../doc/design/first100/items-01-25.tsv#L829) exchanges arguments. Loops stay fixed, a reversed path x → y → z uses the original path z → y → x, and two opposite edges still force equality. The [three tests](../doc/design/first100/items-26-53.tsv#L1558) apply only on X. For example, the loops at a and b together with a → b and b → c order {a,b} despite the missing shortcut a → c on the full field. [T64](../doc/design/first100/items-26-53.tsv#L1614) uses T41 at line 1749. Its other prerequisites remain separate.

Both headers require [a Relation](../doc/design/first100/items-01-25.tsv#L798), with object coordinates and a supplied set X. Only `base.relations` is imported. The proofs invoke no comparison theorem. The guards concern neither [diagonal deletion nor field transitivity](relat_2_t3_t31.md). ORDERS_1 T35 shrinks the carrier of an unchanged graph. WELLORD1 T18–20 concern antisymmetry and iterated cuts. Neither comparison repeats those operations or constructs a converse.

## Stops and evidence

The screen covered 263 distinct header texts, including the previous 258, RELAT_2 T3/T31 and three subsequent Base comparisons, plus 96 hashed reports and screening notes. All prior holds and stops stand, including ZFMISC_1 T135/T137/T138. No finite or cardinal encoding was added.

[Locked MML 5.106.1517](../provenance/mml-source.lock.json), WELLORD1 by Grzegorz Bancerek and ORDERS_1 by Wojciech A. Trybulec, © Association of Mizar Users. Spans are inclusive. S denotes exit 1 with `subset.source.unsupported_or_inconsistent`, U denotes exit 1 with `kernel.theorem.unproved`, and P denotes exit 0 with JSON success. Times are wall seconds.

| Original | Statement / item / abstract | Attempts in order | Last input SHA-256 |
| --- | --- | --- | --- |
| [WELLORD1 T14](../doc/design/first100/items-01-25.tsv#L1482) | 356–357 / 356–367 / 126–127 | S 0.14 → U 0.15 → P 0.15 | `14bddde1d535badd6edce13a4a826875eae9d337b2b4068027fa6f8057f49869` |
| [ORDERS_1 T41](../doc/design/first100/items-26-53.tsv#L1581) | 707–708 / 707–709 / 270–271 | U 0.20 → P 0.21 | `305297caaec3adb4012f18847177ea82f2707156330e791ac6aca5d94f0d6985` |
| [ORDERS_1 T53](../doc/design/first100/items-26-53.tsv#L1601) | 943–944 / 943–959 / 339–340 | S 0.17 → U 0.19 → U 0.20 · STOP | `ea2a619cb360235c20d0f1702f3ea8ca4c9def0aad4c677a7f9c43be220360e0` |
| [ORDERS_1 T55](../doc/design/first100/items-26-53.tsv#L1603) | 979–980 / 979–994 / 345–346 | U 0.19 → U 0.19 · STOP | `9268b3da547b9a370b3c22f039ae47a4bcf39da708f5454a2a9f2b90d46fd92a` |

T14 isolated the quantified premises, then used the specified endpoint directly. T41 grouped all four premises in one definition and separated the path endpoints. T53 goes from inferior to minimal under antisymmetry. After isolating the premises and exhibiting a common endpoint, the last proof tested exclusion at a putative predecessor. T55 goes from minimal to inferior under connectedness. Its repair isolated predecessor existence behind a predicate. Both preserve the original set quantifiers for x and y and object quantifiers for the relation tests. Neither stop identifies a failed step. Keep both closed.

Comparator `b909a5faba5cb31877c17e0d6f6359db3972eb55`, Base `5686bd5733c05520f8a81a61c43126ba437923dc`. Sequential `cargo-mizar mizar verify --locked --offline --message-format json`, fresh isolated targets, CPU 5, one job, 55 CPU seconds, 59 wall seconds and 2 GiB address space per run. Peak RSS 35,648 KiB. All stderr streams were empty. Headers stayed byte-identical within each series.

A separate parser checked the header clauses over all 65,536 four-point graphs. Of 4,194,304 graph, X and endpoint triples, 3,047,424 lost at least one predecessor. Among 1,048,576 graph and X pairs, 280,283 satisfied the three order tests. Reversal preserved all of them and changed the order on X in 58,586. Removing the respective guards from T53 and T55 gave 29,872 and 26,188 counterexamples among 262,144 pointed graphs with four set points. These checks confer no proof status.

Local raw evidence in `/tmp/order-laws.F6OklqUO/raw.tar.gz` includes every attempt, exact commands, streams, usage, hashes, screen, audit scripts and 52 separately held GPL reference spans.
