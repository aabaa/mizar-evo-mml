# Subsets of singletons and unordered pairs

[MML #3](https://github.com/aabaa/mizar-evo-mml/issues/3) · 28 December 2026 JST · MML parent `6d00c7bc19892fb449888031d4f12c8abbd1de57`

**Comparison** — Both native proofs passed separately on the pinned comparator. Four invocations covered two initial failures and one successful correction per item. Each package contained one new theorem and no other MML source.

**Formal acceptance** — Neither item was submitted for official admission. The [official pin and coverage rules](../doc/design/first100.md#x-order-receipt) are unchanged. No article, G2, qualification or downstream import credit is claimed.

## Correspondence

The [locked distribution](../provenance/mml-source.lock.json) is Mizar 8.1.15 / MML 5.106.1517. The [rank 9 member](../doc/design/first100/articles.tsv) `mizshare.tar.gz:./mml/zfmisc_1.miz` has SHA-256 `e43fd7c6d607240fd9abd952e2c64b9fec268c8fe7d3bcff7618e4ae7e1009c9`. The [item spans](../doc/design/first100/items-01-25.tsv) were hashed with their original line endings. Lines 30–31 reserve the endpoints as objects and the candidate subset as a set.

| Item and native proof | Lines | Raw SHA-256 |
| --- | --- | --- |
| [T33 · SingletonSubsets](../mathematics/set_theory/pairs/singleton_subsets.miz) | 657–658 | `08211e852de821207f7695d56648003f7aca7fe82b0db5bc707c29cd02d83cbf` |
| [T36 · PairSubsets](../mathematics/set_theory/pairs/pair_subsets.miz) | 666–667 | `3cc997de77b3db97042894a21f31bb4cd8988d8e0e530732f76cfa704b187c49` |

For arbitrary objects a, b, write P(a,b) for Base's set `unordered_pair(a,b)`. By `UnorderedPairDef`, an object x belongs exactly when x = a or x = b. Thus P(a,a) represents the singleton. In both proofs `U c= P` uses `SubsetDef` with U on the left and quantifies over every object.

- **T33** takes x, Y to a, U. Under inclusion in P(a,a), every member equals a. If a is absent, U is empty. If present, U and P(a,a) have identical members. Conversely, the empty set and P(a,a) are each included in P(a,a).
- **T36** takes x1, x2, Z to a, b, U. Under inclusion in P(a,b), x belongs to U exactly when it equals an endpoint that belongs to U. The four membership cases give the empty set, P(a,a), P(b,b) and P(a,b), respectively. Each is included in P(a,b). When a = b the two one-sided cases are impossible and all populated alternatives coincide.

Both proofs use `MemberAgreementDef` to express pointwise agreement, `EmptySetIdentification` for the empty case and `SetExtensionality` for the populated cases. Every set witness is the displayed pair itself. No choice of an element from an arbitrary nonempty set is needed. Neither proof imports the other.

## Fixed inputs

The transferred Base archive SHA-256 was `62ff635031474eed55063983ef5ccc81f429cdab9f7b31c16f255d6042fca722`. Its Git archive header identified `b5dee0fafb3221b764b87b51ffab189a02089a6b`. The tree reconstructed from the fresh extraction was `f963de44cdb4fcb04ee10a0bb9c1b4e038c60844`. All 53 files, the package template and the comparator matched the before and after hashes in both supplied receipts. The five direct imports were as follows.

| Base source | SHA-256 |
| --- | --- |
| `relations.miz` | `2ccec4aa046dedb0b3b47b67d0a38837c4a8694687466b7fef136a72fc0031ae` |
| `subset.miz` | `5981a51bd130df2239ca66040e84593e65c5db8c806b26c44700c142f78c1f27` |
| `membership_agreement.miz` | `5d7e34c1f0430c7a1e6bc6565604c81e05b3328688aaecc215cf75bbc4fa75ae` |
| `extensionality.miz` | `8aecc64ad63e858b226307e08339589f08cf88bb82f0d12ef3d57d867e3f85b5` |
| `empty_set_identity.miz` | `9d8129c1da07b1911809ef86fb555a5468f8e5fe8762279ab441a79b165ee433` |

The receipts identify processor `b909a5faba5cb31877c17e0d6f6359db3972eb55` and executable SHA-256 `d4f752059d3ae98b2dff32e336921e0898db7e2ed8a49cb0fcd8860c8b4df03d`. The executable was used in place. Host Cargo, rustc and timeout hashes differ from the receipt host. The comparison establishes results for this environment only.

## Runs

Each run used a fresh `mml` package, empty `src/lib.rs`, the supplied manifest and lockfile, and private target and temporary directories. Cargo was offline, job and thread counts were one, GPU visibility was disabled and core dumps were disabled. The bounded command in each package was

```sh
/usr/bin/taskset -c 6 /usr/bin/prlimit --core=0:0 --cpu=55:55 --as=2147483648:2147483648 -- \
  /usr/bin/timeout --signal=TERM --kill-after=1s 59s \
  <pinned-comparison-cargo-mizar> \
  mizar verify --locked --offline --message-format json
```

| Run | Exit | Result | Input SHA-256 | Stdout SHA-256 |
| --- | ---: | --- | --- | --- |
| t33/01 | 1 | `kernel.theorem.unproved` | `efb7a6b1923ef51a58657fd7d045ffb2d6daf17426bc938e46a812e67f4be80d` | `2f25b07a4cc17b1a5600011def2cb45b6934063fbdeb0c20073c6b7c30b05195` |
| t33/02 | 0 | success | `54abe21a234b3fd031a83b911c3c09e876acea1b0324a92935612dc74a90cfc1` | `afc48738041d7bd38fbf66dbd3df24abc25ff6da99d6cf67048abfedf5dc97d7` |
| t36/01 | 1 | `subset.source.unsupported_or_inconsistent` | `dfe339166e41dbadce7c868f6340de7ff26770fc9499bb42f3ed2aa439e76ada` | `1311b2ec9ecb2c1161483637a6aae3100450fb42d903f0ae6cbbae130d1b0232` |
| t36/02 | 0 | success | `57eb0afb42836323d6c4bd1a56f7217c7a27fede272c3cbef297c0ceffdb3b42` | `afc48738041d7bd38fbf66dbd3df24abc25ff6da99d6cf67048abfedf5dc97d7` |

Each stdout contained one JSON completion record. All four stderr streams were empty (SHA-256 `e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855`). The success record contains no per-dependency counts.

T33 made equality transport explicit and specialized the empty-set law through membership agreement. T36 supplied each populated candidate explicitly with `take` in the agreement proof. The diagnostics gave no failing line. Both corrections preserved the entire statement byte for byte. Only the new packages were checked, with Base dependencies processed in the same invocation.

The local evidence bundle `comparison.tar` (SHA-256 `9591816ceb4fb1b9242b38e0ffeeeb20e8ba604acae3a7cac6ea73390c9ba476`) retains all four original inputs, expanded commands and environments, times, exits, raw streams and hashes under `evidence/<run>/`. It also records fixed input hashes, including receipts 02 and 03. The bundle is outside the library checkout.
