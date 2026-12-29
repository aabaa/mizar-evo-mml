# ORDERS_1 T59 and T61 · Extrema in the converse relation

**Both originals passed one joint comparison.** Take any binary relation R.
Reversing every edge preserves the field and exchanges two pairs of tests.

* [T59](../mathematics/set_theory/orders/converse_extrema.miz#L31-L41).
  A field point x is minimal in R iff it is maximal in the converse.
  A distinct predecessor of x would be a distinct successor after reversal.
* [T61](../mathematics/set_theory/orders/converse_extrema.miz#L43-L53).
  A field point x is inferior in R iff it is superior in the converse.
  An edge from x to every other field point becomes an edge from each of them to x.

Two isolated loops give minimal points with neither inferior. Two opposite
edges between distinct points give inferior points with neither minimal.
These distinguish the tests even without any order hypothesis.

## Scope and dependencies

The [rank 47 row](../doc/design/first100/articles.tsv#L48) matched before
extraction. Archive, inner archive, source and abstract hashes matched the
[lock](../provenance/mml-source.lock.json) and inventory. MML 5.106.1517,
*Partially Ordered Sets*, Wojciech A. Trybulec, © Association of Mizar Users.
Lines are inclusive. Statement hashes include LF.

| Item | Statement / item / abstract | Statement SHA-256 |
| --- | --- | --- |
| [T59](../doc/design/first100/items-26-53.tsv#L1607) | 1057–1058 / 1057–1084 / 359–360 | `867197a6a168d3710d3ba83acdfda7d91b3aff1b63f810f266783303ab94f4a3` |
| [T61](../doc/design/first100/items-26-53.tsv#L1609) | 1115–1116 / 1115–1142 / 365–366 | `2487eae01eabb269b13910a68a9eed02c64d4947d3ef134e96827d86b4bf29c5` |

[The reserves](../doc/design/first100/items-26-53.tsv#L1533) make x and y
sets. [D12–15](../doc/design/first100/items-26-53.tsv#L1597-L1600) require
both field tests and y ≠ x. Every member of [R](../doc/design/first100/items-01-25.tsv#L798-L800)
must be a pair of objects. The [field](../doc/design/first100/items-01-25.tsv#L823)
is the union of the [two projections](../doc/design/first100/items-01-25.tsv#L332-L333)
with object witnesses. The private predicates expand
[converse membership and field equality](../doc/design/first100/items-01-25.tsv#L829-L831)
pointwise. Listing the range first for the converse pairs each witness with
the same witness in R. Only `base.relations` is imported. Neither proof
assumes a comparison theorem or constructs a converse set.

The screen covered 438 distinct headers and 484 reports and notes.
[The stopped T53 and T55](wellord1_t14_orders_1_t41.md) and duals T54 and T56
switch between exclusion and coverage under extra hypotheses. T59 and T61
each preserve one test. T41 transports order axioms on a supplied carrier.
T7, T35, T57 and their variants stay closed. T60 and T62 repeat the new
laws with orientation exchanged and were excluded. No prior HOLD, STOP or
NO-RETEST was reopened. Neither outside-scope article from #982 was used.

## Independent controls and run

The controls checked the frozen clauses against a separately transposed
edge set for all 65,536 four-point graphs. Both sides matched the direct
tests in all 262,144 pointed cases. A separate binder check restricted the
set variables to three points while retaining four possible object witnesses
(196,608 cases). These are finite checks only.

| Change to the converse side | T59 disagreements on four set points | T61 disagreements |
| --- | ---: | ---: |
| Leave edges unreversed | 57,344 | 59,744 |
| Include x among the tested points | 16,384 | 17,200 |
| Drop field membership of x | 2,048 | 4 |

MML parent `32938c06a5a5866fa2cbb27b2133b7a19e83d4c0`, prebuilt processor
`b909a5faba5cb31877c17e0d6f6359db3972eb55`, six Base files from
`0d82903a376c94240a7d4e94b98809c341434107`. The
[fixed inputs](eqrel_1_t8_t30_t40.md#isolated-comparison-evidence) matched
before and after each command. Fresh package, home, Cargo home, target and
temporary directory per call, CPU 6, one job, 55 CPU seconds, 59 wall
seconds and 2 GiB address space.

Locked offline metadata resolved just local MML and Base in 0.03 s.
`cargo-mizar mizar verify --locked --offline --message-format json`
returned JSON success with null error in 0.16 s, peak RSS 35,448 KiB.
Both exits were zero with empty stderr. Native SHA-256
`c96722924a49f89874d7b83a5b9e7e3231d0e051af806ca0528cc7c8931666b2`.
Local evidence resides in `/tmp/fixed100-orders.Bd7zln2J/comparison.tar.gz`.
No build, solver, full suite, pin change, formal admission or coverage credit.
