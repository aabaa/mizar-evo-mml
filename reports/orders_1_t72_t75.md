# ORDERS_1 T72 and T75 · Comparisons on an induced relation

**Both originals passed one joint comparison after a proof correction.**
Let R be a relation and X any set. Put S = R ∩ (X × X).

* [T72](../mathematics/set_theory/orders/induced_comparisons.miz#L30-L70).
  If R has a loop at every point of X, then S has a loop at every point
  of its field. The point supplies both coordinates of the loop.
* [T75](../mathematics/set_theory/orders/induced_comparisons.miz#L73-L129).
  If R compares each pair of distinct points of X in at least one direction,
  then S compares each pair of distinct points of its field. Both orientations
  lie in X × X, so the cut keeps whichever edge R supplies.

For example, let R have just a → b and c → c, with X = {a,b} and all
three points distinct. The premise of T75 holds even though c is incomparable
with a in the parent field. The target b belongs to the cut field despite
having no outgoing edge. T72 has a different premise. Two isolated loops
on X satisfy it and fail comparability.

## Exact tests and scope

The [reserves](../doc/design/first100/items-26-53.tsv#L1533) supply R and X.
The [relation guard](../doc/design/first100/items-01-25.tsv#L798-L800)
requires every member of R to be a pair of objects. For the
[square restriction](../doc/design/first100/items-01-25.tsv#L1476),
[intersection](../doc/design/first100/items-01-25.tsv#L21) and
[product membership](../doc/design/first100/items-01-25.tsv#L516) require
both endpoints in X and the edge in R. In the [field](../doc/design/first100/items-01-25.tsv#L823),
[the two projections](../doc/design/first100/items-01-25.tsv#L332-L333)
both require x ∈ X. Factoring it out leaves an outgoing or incoming edge
with the other endpoint in X. This gives [the exact field predicate](../mathematics/set_theory/orders/induced_comparisons.miz#L4-L12),
including the empty cut. [RELAT_2 D1, D6, D9 and D14](../doc/design/first100/items-01-25.tsv#L1278-L1291)
use object variables and impose distinctness only for connectedness.

The screen covered 455 prior headers and 526 reports and notes. Base
#76–81 informed the treatment of ambient guards and witnesses, particularly
#79's use of both endpoint bounds. Only `base.relations` is imported.
There is no map or order premise. RestrictedOrderTests treats paths and
opposite edges. WELLORD1 T12–13 also seek containment in the parent field.
T15–16 assume properties on that field. ORDERS_1 T7 decomposes strong
connectedness on one graph and T35 shrinks the test set on an unchanged
graph. Neither selected result reverses edges, constructs a composite or
passes to a quotient. All earlier HOLD, STOP and NO-RETEST decisions stand.

## Evidence

[ORDERS_1 rank 47](../doc/design/first100/articles.tsv#L48) and
[RELAT_2 rank 16](../doc/design/first100/articles.tsv#L17) were checked before
extraction. The [locked archive](../provenance/mml-source.lock.json), inner
archive, order prefix, source and abstract hashes matched. MML 5.106.1517,
*Partially Ordered Sets*, Wojciech A. Trybulec, © Association of Mizar Users.
Hashes cover each complete two-line source item including LF and the local
proof citation.

| Original | Source / abstract lines | Item SHA-256 |
| --- | --- | --- |
| [T72](../doc/design/first100/items-26-53.tsv#L1624) | 2462–2463 / 447–448 | `be83d07db0ec22479933ae3212749deef6fc64426f1fb5a86582c4b7f9a4c86e` |
| [T75](../doc/design/first100/items-26-53.tsv#L1627) | 2471–2472 / 456–457 | `73df200b23aff4a840d055424c3ca8ed828ce17702b301cf78847e5bcd51d5e5` |

Finite controls checked all 1,048,576 four-point graph and subset pairs.
The factored field agreed with direct endpoint collection in 4,194,304
point tests. T72 had 331,776 active premises and T75 had 744,848, with
zero counterexamples. Using just the domain changed the conclusions in
74,372 and 39,440 cases respectively.

MML parent `a828689fa08b7e04c9505c02802f789d27daebd3`, six Base files from
`0d82903a376c94240a7d4e94b98809c341434107`, prebuilt processor
`b909a5faba5cb31877c17e0d6f6359db3972eb55`. Locked offline metadata
resolved only local Base and MML. Each call used a fresh package, home,
Cargo home, target and temporary directory on CPU 6 with one job, 55 CPU
seconds, 59 wall seconds and 2 GiB address space.

| Joint verify | Exit / wall time | Native SHA-256 |
| --- | --- | --- |
| 01 | 1 / 0.20 s | `e6bc3160c21e73a22defeffeab2a815ebd425fc2980fc3ed6b8f949a57ac4acf` |
| 02 | 0 / 0.22 s | `8e6cfbaf07b8427239c598acaf9971fe23e7173ad0c48000dff4961dc10ae6b3` |

Run 01 returned `kernel.theorem.unproved` without a step location.
Run 02 cited both pair definitions at the two product membership steps
to reduce pair equality to coordinate equalities. Both headers and all
definitions stayed byte-identical. Prebuilt
`cargo-mizar mizar verify --locked --offline --message-format json`
returned success with null error. Both stderr streams were empty.
Local evidence in `/tmp/fixed-order.Wg2A1UVR/comparison.tar.gz` preserves
both inputs and results. No build, solver, full run, pin change, formal
admission or coverage credit.
