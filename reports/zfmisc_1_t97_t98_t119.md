# ZFMISC_1 T97, T98 and T119 · Unions of Cartesian products

The [three native proofs](../mathematics/set_theory/products/product_unions.miz)
passed one joint development comparison after a proof-only correction.
The result is package-level. No formal admission, constructor, item or article
credit, or pin change follows.

## Original clauses and equivalence

[Locked MML 5.106.1517](../provenance/mml-source.lock.json), [article 9](../doc/design/first100/articles.tsv#L10),
Czesław Byliński, *Some Basic Properties of Sets*. The source and abstract
hashes matched the inventory. Lines 30–31 reserve arbitrary sets and object
coordinates. Write A, B, C, D for X1, X2, Y1, Y2 and AC for A × C.

| Original and inclusive lines | Native result | Full clause |
| --- | --- | --- |
| [T97](../doc/design/first100/items-01-25.tsv#L529), local Th96, 1396–1441, abstract 397–398 | [ProductUnion](../mathematics/set_theory/products/product_unions.miz#L8) | (A ∪ B) × C = AC ∪ BC **and** C × (A ∪ B) = CA ∪ CB, with A, B, C for X, Y, Z |
| [T98](../doc/design/first100/items-01-25.tsv#L530), 1443–1450, abstract 400–401 | [ProductOfUnions](../mathematics/set_theory/products/product_unions.miz#L78) | (A ∪ B) × (C ∪ D) = AC ∪ AD ∪ BC ∪ BD |
| [T119](../doc/design/first100/items-01-25.tsv#L552), 2023–2036, abstract 480–481 | [UnionProductBound](../mathematics/set_theory/products/product_unions.miz#L134) | N ⊆ AC and M ⊆ BD imply N ∪ M ⊆ (A ∪ B) × (C ∪ D) |

T97 and T98 have no premises. For any ordered pair, XBOOLE_0 D3 (72–74)
turns union membership into disjunction and Base `CartesianProductMembership`
gives the two coordinate tests (ZFMISC_1 T87). T98 groups the disjunction
by first factor, preserving all four combinations. Equality implies these
tests. Conversely every member on either side is a pair by [ZFMISC_1 D2](../doc/design/first100/items-01-25.tsv#L414),
so agreement on these tests covers every object and TARSKI T2 gives equality.
This last equivalence is a correspondence argument. No union constructor
or general theorem about pair agreement is imported.

T119 expands the conclusion using TARSKI D3, union membership and D2.
For any object p in N or M, the corresponding bound supplies a pair
equal to p. Its two witnesses belong to the respective unions. Conversely
these witnesses put p in the target product. Neither pair shape nor
nonemptiness is assumed. Base uses the TARSKI D5 pair with its singleton
written as a repeated unordered pair.

## Prior work

The screen covered 423 distinct native headers and 451 reports and other
records, including failed attempts. [products.md](https://github.com/aabaa/mizar-evo-mml/blob/b5d04761f9ecd239029e08e55c246af4cfeec00a/reports/products.md)
records monotonicity for a single product and intersection laws. Neither
gives the mixed rectangles or the two independent subset bounds.
[product_membership.md](https://github.com/aabaa/mizar-evo-mml/blob/078abf7d69104e06c8e59577216d8e80d8421ace/reports/product_membership.md), [pair_products.md](https://github.com/aabaa/mizar-evo-mml/blob/f62db922a52d7909af4cb77ec645976ead22357b/reports/pair_products.md), [singleton-products.md](singleton-products.md)
and [mcart_1_t68_t79.md](mcart_1_t68_t79.md) concern reversal, specified
finite factors or nested witnesses. [UnionProjections](function_family_union.md)
uses a family of functions. T119 allows arbitrary subsets of the two products.

T89 assumes pair agreement, T103 subtracts a rectangle and T115 recovers
a factor inclusion. Those stops, the T90 hold, the joint FUNCT_4 T26/T69/T71
stop and all other earlier exclusions remain closed.

## Bounded comparison

MML parent `95daa72f61fa7b246040af6b89215c19beb8622d`.
The prebuilt processor `b909a5faba5cb31877c17e0d6f6359db3972eb55`
had executable SHA-256 `d4f752059d3ae98b2dff32e336921e0898db7e2ed8a49cb0fcd8860c8b4df03d`.
Only `relations`, `product_membership` and `subset` from Base
`26a2ba810460922ecd94ccf0ed925c7df26ff093` were used, as in the
earlier T94/T114 comparison. Offline locked metadata found only Base
and the new MML package.

Each fresh package contained the one new file and an empty Rust library.
`cargo-mizar mizar verify --locked --offline --message-format json` ran
on CPU 6 with one job, 55 CPU seconds, 59 wall seconds and 2 GiB address
space. Both stderr streams were empty.

| Attempt · 30 Dec 2026 JST | Exit | Wall | Native SHA-256 |
| --- | ---: | ---: | --- |
| 01 · `subset.source.unsupported_or_inconsistent` | 1 | 0.29 s | `6a7a6fac9199e37e97ed0d87120c8e8eb2668f2905d9ed7e107135e964fb3dfb` |
| 02 · success | 0 | 0.32 s | `78279ccc98d69ff4e075ca172273d4b35ddb28f1b23e1acdc03d1f477916a0fe` |

The diagnostic gave no location. [The source checker](https://github.com/aabaa/mizar-evo/blob/b909a5faba5cb31877c17e0d6f6359db3972eb55/crates/mizar-checker/src/source_sequent.rs#L3996-L4006)
requires explicit existential introduction in each block proof. T97 and
T98 lacked it. The correction takes the tested pair as the common witness
for two membership tests. All three statements and the entire T119 proof
were byte-identical. Both inputs, commands, streams and receipts are retained
in the local evidence under `/tmp/mml-product.qbten3rd/`.

A separate two-point check of the frozen formulas covered 64 T97 assignments
in both orientations, 256 T98 assignments and 2,209 guarded T119 cases,
including empty factors. Omitting any one rectangle failed in 49 T98 cases.
Allowing arbitrary subsets of the four pairs plus a nonpair, dropping either
one of the bounds gave 16,057 T119 counterexamples per bound. These finite
checks carry no proof credit.
