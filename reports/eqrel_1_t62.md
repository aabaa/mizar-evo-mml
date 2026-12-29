# EQREL_1 T62 · Intersections of partition subfamilies

For any partition D of X and any A, B ⊆ D,
**⋃(A ∩ B) = (⋃A) ∩ (⋃B)**.
[PartitionUnionIntersection](../mathematics/set_theory/partitions/partition_union_intersection.miz#L22-L32)
passed one isolated comparison. No formal admission, certificate, pin change
or coverage credit.

## Correspondence and proof

[D4](../doc/design/first100/items-78-100.tsv#L3742) and
[Subset-Family](../doc/design/first100/items-01-25.tsv#L743) give the
[existing partition test](../mathematics/set_theory/partitions/singleton_partition_family.miz#L5-L14).
Every block is a nonempty subset of X. Coverage then gives ⋃D = X.
Two blocks intersect only at points of X, so uniqueness there is equivalent
to the equal-or-disjoint condition. X, A and B may all be empty.

The header expands [union](../doc/design/first100/items-01-25.tsv#L9) and
[intersection](../doc/design/first100/items-01-25.tsv#L21) membership for
every object x. By [extensionality](../doc/design/first100/items-01-25.tsv#L5)
this tests the entire equality. A common block witnesses both memberships.
Conversely, choose witnesses C ∈ A and E ∈ B containing x. From C ∈ D
obtain C ⊆ X, hence x ∈ X. [Specializing uniqueness](../mathematics/set_theory/partitions/partition_union_intersection.miz#L94-L139)
at x leaves four memberships and C = E in the Boolean step, within the
[six-atom limit](https://github.com/aabaa/mizar-evo/blob/b909a5faba5cb31877c17e0d6f6359db3972eb55/crates/mizar-kernel/src/checker.rs#L5458-L5497).
Transfer E ∈ B separately and use C again.

[MML owns T62](../doc/design/first100/subjects.tsv#L92). Only Base
`relations` and `subset` supply intersection and inclusion. The screen
covered 334 prior headers and 264 reports and notes. Base's
[PreimageIntersection](https://github.com/aabaa/mizar-evo-base/blob/0d82903a376c94240a7d4e94b98809c341434107/foundation/src/preimage_intersection.miz#L24-L40)
would give another proof after constructing the partition projection
and identifying its inverse images with unions of blocks. T62 takes no
map as input. The proof uses neither projection nor preimage results.
[T40](eqrel_1_t8_t30_t40.md) types a singleton family of partitions.
All prior HOLD, STOP and NO-RETEST decisions stand.

A finite check covered 10,589 subfamily pairs across 203 partitions of
subsets of five points. All agreed, including tests outside the carrier.
Among the 109 covers of three points by nonempty blocks, exactly the 104
with overlapping distinct blocks failed for some pair. Indeed, take one
such block in each subfamily. No block is common, yet their unions meet.

## Fixed source and comparison

[MML 5.106.1517](../provenance/mml-source.lock.json),
[article 91](../doc/design/first100/articles.tsv#L92), *Equivalence Relations
and Classes of Abstraction* by Konrad Raczkowski and Paweł Sadowski,
© Association of Mizar Users. Archive, inner archive, article and abstract
hashes matched. The [unlabelled item](../doc/design/first100/items-78-100.tsv#L3799)
agrees with the numbered abstract. Byte ranges include the final LF.

| Text | Lines | Bytes [start, end) | SHA-256 |
| --- | --- | --- | --- |
| Statement | 2261–2263 | [63473, 63591) | `e6052b08c6b1cef07ee022d010a1ae2e161bda5d913f061936764d04d4fb5672` |
| Item | 2261–2284 | [63473, 64192) | `db17ca69bc35aab6200595ad36f599bd5b17ad2f7d2726636b651d4577182bc7` |
| Abstract | 488–490 | [13301, 13434) | `a0c5225f230f9ee5a9cb56d05b3dde7a738c11717cf6e2127b3da19d55c5b027` |

MML parent `f5bac26298865a86540c3ca7e0b5bb73df64137b`, processor
`b909a5faba5cb31877c17e0d6f6359db3972eb55`, six Base files from
`0d82903a376c94240a7d4e94b98809c341434107`.
[Fixed inputs](eqrel_1_t8_t30_t40.md#isolated-comparison-evidence)
matched before and after both commands. Each used its own package, home,
Cargo home, target and temporary directory on CPU 6, one job, 55 CPU
seconds, 59 wall seconds and 2 GiB address space.

`cargo metadata --locked --offline --format-version 1` found only local
MML and Base in 0.03 s. Prebuilt `cargo-mizar mizar verify --locked --offline --message-format json`
returned success with null error in 0.23 s. Both exited 0 with empty stderr.
Native SHA-256 `6412aa057f11771e64dabea2139899b8d2594e93bbb3a9b1c97837bc3d6ec2ab`.
Local evidence is in `/tmp/mml-order.HkhaHNcR/raw.tar.gz`.
No build, solver, full suite or prior replay.
