# Singleton and pair products in ZFMISC_1

Two isolated packages passed the local development comparison. They cover
the three equalities in [T29 and T30](../doc/design/first100/items-01-25.tsv#L458-L459)
for arbitrary objects, including coincident endpoints.

| Ledger item | Source lines | Local label | Equality and native proof |
| --- | --- | --- | --- |
| T29 | 564–585 | Th28 | {x} × {y} = {(x,y)} · [ProductOfSingletons](../mathematics/set_theory/products/product_singletons.miz#L8) |
| T30, first conjunct | 587–632 | Th29 | {x} × {y,z} = {(x,y),(x,z)} · [SingletonTimesPair](../mathematics/set_theory/products/product_pairs.miz#L8) |
| T30, second conjunct | 587–632 | Th29 | {x,y} × {z} = {(x,z),(y,z)} · [PairTimesSingleton](../mathematics/set_theory/products/product_pairs.miz#L89) |

[T28](../doc/design/first100/items-01-25.tsv#L457) at 557–562 has no local
theorem label. Applying CartesianProductMembership to (x,y) in {x₁} × {y₁}
and simplifying both singleton tests gives x = x₁ and y = y₁. This is a
mapping only, with no run or credit.

## Membership and dependencies

The [ledger](../doc/design/first100/items-01-25.tsv#L456-L459) gives
TARSKI D1 and T2 for T29, adding D2 for T30. Both refer locally to
ZFMISC_1 D2 and L544 (Lm16). The native proofs import only five modules
from Base #10.

- `base.relations` supplies UnorderedPairDef, OrderedPairDef and
  CartesianProductDef. TARSKI D2 (52–67) gives membership by equality
  with either endpoint. For `unordered_pair(x,x)` this reduces to equality
  with x, precisely D1 (33–50). D5 (126–128) uses the unordered pair of
  {x,y} and {x}. Base returns this ordered pair as a set usable directly
  as an object, including inside another unordered pair.
- `base.ordered_pair_injectivity` supplies OrderedPairInjectivity, the
  coordinate equivalence of XTUPLE_0 T1 cited by L544 (544–553).
  `base.product_membership` supplies the ordered-pair test of L544.
- `base.membership_agreement` and `base.extensionality` supply
  MemberAgreementDef and SetExtensionality for TARSKI T2 (29–30).

In each proof, take any object p. By ZFMISC_1 D2 (96–136), p belongs to
A × B iff there are objects a ∈ A and b ∈ B with p = (a,b). The native
`Images` step checks these coordinates against the listed pairs. For
example, in the second conjunct of T30, a = x or a = y, and b = z.
The two coordinate equivalences therefore put (a,b) in {(x,z),(y,z)}.
Equality transfers this membership to p. Conversely, each listed pair
passes the product test. Equality with either one puts p in the product.
These alternatives can overlap. The argument assumes no pair shape for p
and no distinctness. Agreement for every p gives equality by extensionality.

## Source and comparison record

The [rank 9 inventory](../doc/design/first100/articles.tsv#L10) for MML
5.106.1517 matches the supplied `zfmisc_1.miz` byte for byte by SHA-256
`e43fd7c6d607240fd9abd952e2c64b9fec268c8fe7d3bcff7618e4ae7e1009c9`
(57,358 bytes). The [source lock](../provenance/mml-source.lock.json)
matches the supplied lock at
`7b6c61806f0ac9f8acd02a322a61c9372e70d32a549942c614909b6f4c2587cc`.
The archive manifest and [distribution record](../doc/design/first100/README.md#distribution-identity)
agree on `2ca6aa03a8a19aa1d96e4d80c15e32b59bd789c9aff7b0ca9168834c468e8637`.
The packet omitted the tar and raw TARSKI article. Their identities were
checked against records only. The TARSKI comparison uses the member report,
inventory and Base laws. Original GPL reference spans stay outside the repository.

MML parent `b5d04761f9ecd239029e08e55c246af4cfeec00a`, Base dependency
`2bca74b41cd0e6f9017772feb1d6c5017af3c67e`, prebuilt processor
`b909a5faba5cb31877c17e0d6f6359db3972eb55`. Each trial used the same
Cargo template and one top-level entry under `src`, with a fresh target
and temporary directory. The command was
`cargo-mizar mizar verify --locked --offline --message-format json`.

| Trial | Entry | Result |
| --- | --- | --- |
| t29 | product_singletons.miz | Exit 1, `kernel.theorem.unproved`. The direct coordinate simplification attempt had no step diagnostic. |
| t30 | product_pairs.miz | Exit 0, JSON success for both conjuncts together. |
| t29-1 | product_singletons.miz | Exit 0, JSON success after one correction making the pair comparison and equality transport explicit. |

These aggregate results give no individual Kernel certificates, official
pin changes, constructor admission or article completion credit. The
[previous product cases](products.md) remain unchanged. T89 and T115 stay
stopped and literal T90 stays on hold. No prior package was rerun.
