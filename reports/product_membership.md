# Product membership in ZFMISC_1

Three original native proofs passed separate single-entry package checks.
The [MML 5.106.1517 inventory](../doc/design/first100/items-01-25.tsv)
uses T88 for local Th87. In all three statements x, y and z range over
objects and X and Y range over arbitrary sets.

| Item and source lines | Native proof | Statement | Passing trial |
| --- | --- | --- | --- |
| T88 · 1179–1184 | [ProductMembershipReversal](../mathematics/set_theory/products/product_reversal.miz) | (x,y) ∈ X × Y ⇒ (y,x) ∈ Y × X | T88-1 |
| T105 · 1635–1641 | [LeftSingletonProductMembership](../mathematics/set_theory/products/product_left_singleton.miz) | (x,y) ∈ {z} × Y ⇔ x = z ∧ y ∈ Y | T105-1 |
| T106 · 1643–1649 | [RightSingletonProductMembership](../mathematics/set_theory/products/product_right_singleton.miz) | (x,y) ∈ X × {z} ⇔ x ∈ X ∧ y = z | T106 |

Each entry imports only `base.relations` and `base.product_membership`.
[T87 and L544](products.md) already correspond to Base #10
`CartesianProductMembership`. T88 applies it to both orders of the
coordinates and factors. T105 and T106 use `UnorderedPairDef` at
`unordered_pair(z,z)`. For an object u, membership reduces to
u = z ∨ u = z, exactly the singleton test of TARSKI D1. Neither pair
equality nor injectivity needs a separate proof here.

## Source and comparison

The [article index](../doc/design/first100/articles.tsv) identifies the raw
member of the [locked release](../provenance/mml-source.lock.json).
SHA-256 below covers the inclusive source lines with their original LF.

| Item | SHA-256 |
| --- | --- |
| T88 | `4d49dd83d8a34fc60940a967c89f47ac514751997ff35e69836d747af267db4e` |
| T105 | `cc59fcff08e7d578222450fb33343864d12808de94e61b7f1f1e090362a930e2` |
| T106 | `eace7436e6ae4c2464ed1832bc9a7823a79c128478ef5cc770d055bbbf7aa85b` |

MML parent `b5d04761f9ecd239029e08e55c246af4cfeec00a`, Base
`2bca74b41cd0e6f9017772feb1d6c5017af3c67e`, prebuilt comparator
`b909a5faba5cb31877c17e0d6f6359db3972eb55`. The comparator, package
template and both imported modules match the prior square receipt byte
for byte. The full Base tree and host tool hashes differ.

Each passing trial returned exit 0 and JSON success from
`cargo-mizar mizar verify --locked --offline --message-format json`.
The initial T88 and T105 trials returned
`subset.source.unsupported_or_inconsistent`. Each passed after one repair
that introduced an explicit local witness, the reversed pair for T88 and
the repeated pair for T105. T106 used the latter method on its first run.

These are aggregate development checks. Constructor existence and admission,
independent root review, individual Kernel certification and signatures
remain open. No item or article credit is claimed.
