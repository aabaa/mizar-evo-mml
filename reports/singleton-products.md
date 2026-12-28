# Singleton-product membership (ZFMISC_1 T28)

One new original theorem, T28, passed an isolated development comparison on
2026-12-28. **Formal admission remains open.** No article completion,
individual Kernel certificate, constructor admission or official pin change
follows from the package result.

Independent review found T29 and T30 were already comparison-accepted in
prior fixed candidate `f62db922a52d7909af4cb77ec645976ead22357b`. The worker
repeated those original propositions using different proof sources. The
repeated work is excluded from this candidate and counted as no new result;
all raw evidence and original report are retained unchanged. No comparisons
were rerun during this correction.

## Statements and correspondence

All variables below range over objects, including coincident endpoints.
The [item inventory](../doc/design/first100/items-01-25.tsv#L457) uses
abstract numbering across the canceled T27 slot.

| ZFMISC_1 | Native theorem | Full statement |
| --- | --- | --- |
| T28 | [SingletonProductMembership](../mathematics/set_theory/products/singleton_product_membership.miz) | (x,y) ∈ {a} × {b} ↔ (x = a ∧ y = b) |

T28 renames x1 and y1 to a and b. In Base, `unordered_pair(a,a)`
has membership test t = a ∨ t = a, exactly TARSKI D1 by D2.
`ordered_pair(x,y)` implements D5 in its written order and its set
result is usable as an object. Base `CartesianProductMembership` gives
the coordinate test of ZFMISC_1 L544. T28 applies it to both singleton factors.

## Locked source

Mizar 8.1.15 / MML 5.106.1517, Czesław Byliński, *Some Basic Properties
of Sets*, © 1990–2026 Association of Mizar Users. See [NOTICE](../NOTICE).
These proofs are original MIT work. The original text stayed outside the
library. The [lock](../provenance/mml-source.lock.json) matched the supplied
copy and the 55,941,120-byte archive, SHA-256
`2ca6aa03a8a19aa1d96e4d80c15e32b59bd789c9aff7b0ca9168834c468e8637`.
The first 100 names of `./mml.lar` matched the index in order.
Both [rank 9](../doc/design/first100/articles.tsv#L10) members in
`mizshare.tar.gz` matched the inventory.

| Member or inclusive span | SHA-256 of raw bytes including line endings |
| --- | --- |
| `./mml/zfmisc_1.miz` | `e43fd7c6d607240fd9abd952e2c64b9fec268c8fe7d3bcff7618e4ae7e1009c9` |
| `./abstr/zfmisc_1.abs` | `d272adef2ef0c7d95363d00846f5ed0f61762ef8de8baa4b27cd1ecafd31ffca` |
| Object reservations 30–31 | `03ae4e63e57473cd914211eb4fa87cb724ba36dbecf402c08671969e966b38e1` |
| T28 557–562, abstract 153–154 | `70bedc2a12db7d90f41cf619a50c919234fbd517ab76d1f320653e946fbfe0cf` |
| T29 564–585, abstract 156–157 | `c1040e8df590f6a9e2baa01023c202228400fd4875518f0890ee6d6aad893e65` |
| T30 587–632, abstract 159–160 | `58e893cbed5b8414796dda1bc004be787ee2aea26cce7f4ee1dd318c468fc1b1` |

Span hashes above cover the source. Abstract ranges identify the public
statements. Independent comparison with the prior fixed product candidate established that T28 was previously mapping-only; T29 and T30 had accepted machine comparisons already.

## Comparison record

MML parent `6d00c7bc19892fb449888031d4f12c8abbd1de57`.
The comparator SHA-256 was
`d4f752059d3ae98b2dff32e336921e0898db7e2ed8a49cb0fcd8860c8b4df03d`,
matching the previous product receipt. The corresponding processor checkout
was `b909a5faba5cb31877c17e0d6f6359db3972eb55`, tree
`44340024bf08b11641e3910adcd7c2e1be615690`. Driver and source checker
hashes also matched. No build or earlier entry replay.

The T28 package used the linked file above under `src/`, an empty
`src/lib.rs`, and the unchanged manifest and lock from the successful
T92 comparison. The relative dependency `../../../../base/foundation`
resolved to a byte-checked copy of Base `26a2ba810460922ecd94ccf0ed925c7df26ff093`,
tree `ff3cb69b27cd76a24e68a6fc949460851dfbb008`. The imported files
matched the earlier product membership and extensionality inputs.
Only the first two Base modules below are needed for T28. No previous MML theorem or proof trace was supplied.

| File | SHA-256 |
| --- | --- |
| MML Cargo.toml | `76bde9395cf6382c926096f60e67dcfb98be5f2302eee4de175aab8fef737ddd` |
| MML Cargo.lock | `8c364e27a6850850d477ab4608f2898ef7c2cba9c4b2c0869457c91fddd401cb` |
| relations.miz | `2ccec4aa046dedb0b3b47b67d0a38837c4a8694687466b7fef136a72fc0031ae` |
| product_membership.miz | `31aef4ee96a405cee2be10d99914c330079deac2b609c5165b224af2be04f9f4` |
| membership_agreement.miz | `5d7e34c1f0430c7a1e6bc6565604c81e05b3328688aaecc215cf75bbc4fa75ae` |
| extensionality.miz | `8aecc64ad63e858b226307e08339589f08cf88bb82f0d12ef3d57d867e3f85b5` |

One invocation for T28, CPU 3, one worker, offline, 55 CPU seconds,
59 wall seconds, 2 GiB address space. Exact original argv and output are
retained in the private evidence. No retries or failed T28 comparison.

| Item | UTC start | Exit | Native input SHA-256 |
| --- | --- | --- | --- |
| T28 | 02:20:30 | 0 | `13d878356685a800a036ed5f42752dc9200747563c65b0486823ce9fb6856f5c` |

T28 produced the aggregate success JSON, SHA-256
`afc48738041d7bd38fbf66dbd3df24abc25ff6da99d6cf67048abfedf5dc97d7`.
Stderr was empty, SHA-256
`e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855`.
The comparator and input hashes were unchanged after the invocation.
The retained theorem file matches the compared bytes. A separate finite check over four hereditarily finite sets found no discrepancy in 256 T28 assignments. It adds no proof credit.
