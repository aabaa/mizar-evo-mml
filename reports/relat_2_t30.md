# RELAT_2 T30 · When two orientations cover the field square

[FieldSquare](../mathematics/set_theory/relations/field_square.miz#L32-L46)
passed one isolated comparison. For any relation R, put F = dom R ∪ rng R.
Then **R is strongly connected on F iff F × F = R ∪ Rᵀ**, where Rᵀ reverses
each edge.

[Strong connectedness](../doc/design/first100/items-01-25.tsv#L1284)
requires an edge in either direction for every pair of points, including
equal points. For example, the three edges (a,a), (a,b), (b,b) suffice on
{a,b}. Removing (b,b) leaves both endpoints in the field but loses (b,b)
from the union. Isolated points outside the field impose no condition.
The empty relation satisfies both sides.

## Why the pair test is exact

The [relation guard](../doc/design/first100/items-01-25.tsv#L798-L800)
requires every member of R to be an ordered pair of objects.
The [converse](../doc/design/first100/items-01-25.tsv#L829) is itself a
relation, and [product members](../doc/design/first100/items-01-25.tsv#L414)
are pairs. Thus testing every ordered pair suffices for set equality by
[extensionality](../doc/design/first100/items-01-25.tsv#L5). Without the
guard, an extra nonpair in R would escape every test.

Write R(x,y) for (x,y) ∈ R. The [field](../doc/design/first100/items-01-25.tsv#L823)
contains x iff some R(x,a) or some R(b,x) holds by the
[two projections](../doc/design/first100/items-01-25.tsv#L332-L333).
[Product membership](../doc/design/first100/items-01-25.tsv#L516) tests both
endpoints. [Union](../doc/design/first100/items-01-25.tsv#L20) with the
converse tests R(x,y) or R(y,x).

* [Endpoints](../mathematics/set_theory/relations/field_square.miz#L53-L87)
  takes v as the outgoing witness for u and u as the incoming witness for v
  from any edge (u,v). Applying this in both orientations puts the union
  inside the square.
* [Coverage](../mathematics/set_theory/relations/field_square.miz#L88-L116)
  uses [D15](../doc/design/first100/items-01-25.tsv#L1292) to obtain the
  other inclusion. [Conversely](../mathematics/set_theory/relations/field_square.miz#L117-L138),
  evaluate the equality at any two field points to recover an orientation.

Only Base ordered pairs are used. The four private predicates expand in
the public statement. No field, converse or union set is supplied as an
extra premise. The comparison checks the expanded law and makes no
constructor existence claim.

## Independence and checks

The stopped [ORDERS_1 T7](../doc/design/first100/items-26-53.tsv#L1526)
splits comparability on an arbitrary X into loops and distinct pairs.
It gives no containment of all edges in X × X. Take X empty and R a
single loop. Both T7 tests hold while the square of X misses the edge.
T30 fixes X to the field and proves containment using the edge itself.
[RELAT_2 T3 and T31](relat_2_t3_t31.md) concern opposite edges after
diagonal deletion and shortcuts along paths. The lone edge (a,b) with
a ≠ b is antisymmetric and transitive but misses both loops. No path,
composition or function hypothesis enters T30.

The screen covered 328 distinct prior headers and 260 distinct reports
and notes, including #57. All HOLD, STOP and NO-RETEST decisions stand.
A separate finite check translated the two native clauses and compared
each with direct set operations on all 65,536 relations on four points.
Both held for 860 graphs. Dropping equal-point tests would admit another
11,745. Adding a nonpair to each positive example defeated set equality
while leaving every pair test unchanged.

## Fixed source and comparison

[Locked MML 5.106.1517](../provenance/mml-source.lock.json),
[article 16](../doc/design/first100/articles.tsv#L17), *Properties of Binary
Relations*, Edmund Woronowicz and Anna Zalewska, © Association of Mizar
Users. Archive, inner archive, article and abstract hashes matched.
[T30](../doc/design/first100/items-01-25.tsv#L1330) uses the reserves at
29–30. SHA-256 includes the final LF.

| Text | Lines | SHA-256 |
| --- | --- | --- |
| Statement | 928–929 | `33695816fe1c4c6d021117745373f42bb36fff9c6e77bf3f0f7b4142f91a7331` |
| Item, bytes [22242,23491) | 928–966 | `49af1c55d9a4e065c076acd8b1866937deefdb5a4deb6868a5fe23fe55498912` |
| Abstract | 240–241 | `de2829fe40c41079ab07edd50e1bd8eefaa2c8618250b8b605105d79b146314e` |
| Native file | 1–142 | `b3e51357b432fea00d9db92ea16e7e4cf3048990f3ee696c86af424629197802` |

MML parent `b672e64e747ac821f60e28971e04cdb2466c53c7`, processor
`b909a5faba5cb31877c17e0d6f6359db3972eb55`, six Base files from
`0d82903a376c94240a7d4e94b98809c341434107`.
The [fixed inputs](eqrel_1_t8_t30_t40.md#isolated-comparison-evidence)
matched before and after both commands. Each used a fresh package, home,
Cargo home, target and temporary directory, CPU 6, one job, 55 CPU seconds,
59 wall seconds and 2 GiB address space.

`cargo metadata --locked --offline --format-version 1` found only local
MML and Base in 0.03 s. Prebuilt `cargo-mizar mizar verify --locked --offline --message-format json`
returned success with null error in 0.22 s. Both exited 0 with empty
stderr. Local evidence is in `/tmp/mml-relation-proof.uI9g53i3/raw.tar.gz`.
No build, solver, full suite, formal admission, certificate or coverage credit.
