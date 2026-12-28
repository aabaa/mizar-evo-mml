# EQREL_1 · Reflexive relations, universal unions and singleton families

28 December 2026 JST · MML parent `ad1e2ee54f1926653ccef82188fbc931cc32159b`

**Comparison.** [T8](../mathematics/set_theory/relations/inhabited_reflexive_relation.miz) and [T40](../mathematics/set_theory/partitions/singleton_partition_family.miz) passed separately. T30 stopped on a repeated diagnostic. Only the two passing inputs enter the library.

**Formal acceptance.** None claimed. Each CLI result concerns one synthetic package. No individual certificate, obligation count or declaration admission is available. The [official pin and accounting](../doc/design/first100.md#x-order-receipt) remain unchanged. No article completion, G2 or qualification credit.

## Statements and correspondence

Sets X, R, E, F and P are arbitrary subject to the conditions below. Write R(x,y) for membership of the ordered pair in R and S for X × X. Point and membership variables range over objects unless explicitly restricted.

- **[T8](../doc/design/first100/items-78-100.tsv#L3711)** — For every total reflexive relation R on X, if some **set** x belongs to X, then R ≠ ∅. The native statement keeps that set quantifier and expresses nonemptiness by an object in R. The proof takes ⟨x,x⟩.
- **[T30](../doc/design/first100/items-78-100.tsv#L3739)** — For equivalence relations E and F on X, E ∪ F = S implies E = S or F = S. The premise tests every object p for p ∈ S iff p ∈ E or p ∈ F. This is ordinary union, distinct from the equivalence join. Both conclusions are literal set equalities. X may be empty.
- **[T40](../doc/design/first100/items-78-100.tsv#L3770)** — For every partition P of X, {P} is a Part-Family of X. Each object p in `unordered_pair(P,P)` must equal a set Q satisfying the full partition conditions on X. The singleton law gives p = P, so P witnesses Q. This includes P = ∅ on X = ∅.

RELSET_1 lines 38 and 600 give R ⊆ S. Totality means dom R = X (PARTFUN1 D2), so the field is X. Reflexivity on the field (RELAT_2 D9) then gives every diagonal pair of X. Conversely, with the square bound those pairs give totality and reflexivity. For T30, totality, symmetry and transitivity (EQREL_1 line 104) imply the diagonal by reversing and composing an outgoing edge at each point. The native equivalence conditions therefore use the square bound, the diagonal and unrestricted edge reversal and composition. All endpoints lie in X, so these agree with the field conditions of RELAT_2 D11 and D16. EQREL_1 D1 identifies nabla X with S.

For T40, [D4](../doc/design/first100/items-78-100.tsv#L3742) requires a subset-family of X with union X, nonempty blocks and equal or disjoint blocks. Every object in P has a set witness C ⊆ X with a member. Coverage gives the union equality since no block extends outside X. Uniqueness at each point is equivalent to equality of any two intersecting blocks. Applied to Q, these clauses give Q ⊆ ℘(X), so {P} ⊆ ℘(℘(X)). This supplies the Family-Class typing as well as [D7](../doc/design/first100/items-78-100.tsv#L3765) at lines 1464–1474 and the Part-Family mode at 1489–1492. No choice of a partition for arbitrary X is required.

**T30 mathematical argument only.** If E misses (a,b) in S, then F contains it. For u ∈ X, either F(a,u) or E(a,u). In the latter case E(u,b) would contradict transitivity, so F(u,b). Symmetry and F(a,b) give F(a,u). Thus every point is F-related to a, and symmetry and transitivity give F = S. If no such pair is missing, E = S.

## Ownership and fixed bytes

MML owns the native statements and proofs by [subject](../doc/design/first100/subjects.tsv#L92). Base owns the subset, pair and product vocabulary. [Base #33](https://github.com/aabaa/mizar-evo-base/pull/33) comparison snapshot `dea977619126614c01e99b72485379d360a547f0`, tree `1434cd3b6fdacbe0a17ed955e3b982cb1772df74`, supplies the comparison conventions. T40 uses the exact three partition clauses of [PartitionEquivalence](https://github.com/aabaa/mizar-evo-base/blob/dea977619126614c01e99b72485379d360a547f0/foundation/src/partition_equivalence.miz#L38-L44). Its graph construction is unnecessary. T30 uses the equivalence clauses of [RowFamilyUniqueness](https://github.com/aabaa/mizar-evo-base/blob/dea977619126614c01e99b72485379d360a547f0/foundation/src/row_family_uniqueness.miz#L30-L36) for each graph. T8 requires neither symmetry nor transitivity. No item supplies two row families, fiber families or refinements. No Base theorem, private owner definition or proof trace was imported or replayed. T39 was left out given the one-block case already described in Base's membership quotient.

The reference is *Equivalence Relations and Classes of Abstraction* by Konrad Raczkowski and Paweł Sadowski, © Association of Mizar Users. Mizar 8.1.15 / MML 5.106.1517, [rank 91](../doc/design/first100/articles.tsv#L92). The [lock](../provenance/mml-source.lock.json) matched `~/dot-mml-source-locked.YY27LnXZ/archive.tar` (55,941,120 bytes, SHA-256 `2ca6aa03a8a19aa1d96e4d80c15e32b59bd789c9aff7b0ca9168834c468e8637`). Its `mizshare.tar.gz` matched `53873cb4336200642f1927f8c2bb4a5307ad015ea95e1940f89af639ef272622`. Lines are one-based inclusive. Byte intervals are zero-based, end exclusive, including final LF. Lines 38 and 131 bind the implicit carrier and equivalences.

| Member or span | Lines | Bytes [start, end) | Length | SHA-256 |
| --- | --- | --- | ---: | --- |
| `./mml/eqrel_1.miz` | 1–2454 | [0, 68906) | 68906 | `edac1469f90b85e4777202dcd850a4526cbe221296b5fb6f3bbb14b4e48cf1a4` |
| T8 statement and item | 177–179 | [5085, 5189) | 104 | `8e37e51a2fb95559605d744867dbbe72a408b2e146db01cbb25595892fdd1ef6` |
| T30 statement | 977–978 | [27217, 27291) | 74 | `751540a36417269e5dddda739aa5c317e6db646f486341fa08754d72ff3ffef7` |
| T30 item | 977–999 | [27217, 27776) | 559 | `4c7206276a29c798908632994eb6501228583e4df744a783c2ead29d558ac6a0` |
| T40 statement | 1506–1507 | [39779, 39867) | 88 | `ab54a213ece88442c94c40fd9c62150fad3882531ea75a0f75c16656c947e96b` |
| T40 item | 1506–1513 | [39779, 40019) | 240 | `6378d2d63a38241d0d1187b953788110b5b434ccd3d55e33d77fa00429560660` |

The abstract `./abstr/eqrel_1.abs` (14,682 bytes, SHA-256 `78a0d59ea1c567c1af115d74dc8ba2c6300232cdc0dfff038f111ccf3d2eac65`) confirmed T8 at 96–98, T30 at 209–210 and T40 at 367–368. Original article bytes stay outside the native corpus.

## Isolated comparison evidence

The read-only executable matched SHA-256 `d4f752059d3ae98b2dff32e336921e0898db7e2ed8a49cb0fcd8860c8b4df03d` and ELF build ID `70ab2d00e6d30c48ab3fd6327c20e947309faa63` in the [Base record](https://github.com/aabaa/mizar-evo-base/blob/dea977619126614c01e99b72485379d360a547f0/foundation/family_uniqueness.md#comparison-evidence). The embedded build path led to a clean checkout at `b909a5faba5cb31877c17e0d6f6359db3972eb55`, tree `44340024bf08b11641e3910adcd7c2e1be615690`. No rebuild. The [earlier MML template](relat_1_t9_t10.md#fixed-inputs) supplied Cargo.toml and Cargo.lock. Its only dependency was `../../../../base/foundation`. The six Base files were exported from the exact snapshot above.

| Input | SHA-256 |
| --- | --- |
| MML Cargo.toml | `76bde9395cf6382c926096f60e67dcfb98be5f2302eee4de175aab8fef737ddd` |
| MML Cargo.lock | `8c364e27a6850850d477ab4608f2898ef7c2cba9c4b2c0869457c91fddd401cb` |
| Base Cargo.toml | `97ae9155103ab3032725aea1b888233b0ae82edfaa05b0147b15966f5f8e4f61` |
| Base Cargo.lock | `2d9d9301273868279d116bfb1ddfb3cc16ec1493fd780af1688c00ba81cb4ef3` |
| foundation/Cargo.toml | `a86afd0159d58178b53d83e992c612f3e372a1a6a01a23de88fe833f43b1c4d3` |
| foundation/src/lib.rs | `01ba4719c80b6fe911b091a7c05124b64eeece964e09c058ef8f9805daca546b` |
| base.relations | `2ccec4aa046dedb0b3b47b67d0a38837c4a8694687466b7fef136a72fc0031ae` |
| base.subset | `5981a51bd130df2239ca66040e84593e65c5db8c806b26c44700c142f78c1f27` |

Each invocation ran once in a fresh `runs/<item>/<attempt>/mml` with one new theorem and an empty src/lib.rs. The clean environment had private home, Cargo home, target and temporary directories, offline Cargo, one build job, single-thread settings and no visible GPUs. Each command used CPU 7, a hard 59-second wall timeout, 55 CPU seconds and 2 GiB address space. Fixed files and entry bytes matched before and after. The archive contains every expanded `env -i` command including its paths.

```sh
/usr/bin/time -v -o ../usage /usr/bin/taskset -c 7 /usr/bin/timeout --signal=KILL 59s \
  /usr/bin/prlimit --core=0:0 --cpu=55:55 --as=2147483648:2147483648 -- \
  /data/project/run-targets/dot-252-b909a5fa.epQhLnvA/debug/cargo-mizar \
  mizar verify --locked --offline --message-format json >../stdout 2>../stderr
```

| Run | Exit | Wall s | Entry SHA-256 | Stdout SHA-256 |
| --- | ---: | ---: | --- | --- |
| T40/01 | 1 | 0.16 | `60a80077fd43d02c87afbca3e2318f77b0e735d477056892a8b884a6d62d4154` | `246f0ebc1f0314189ad1c971c1f0e10b8036981c203c98d0136c99880dfa5c95` |
| T40/02 | 0 | 0.18 | `f04336ddb87ef9f12064eaa025b3f56e9beb9edb55b87010f1de1c9c77e82fbe` | `afc48738041d7bd38fbf66dbd3df24abc25ff6da99d6cf67048abfedf5dc97d7` |
| T30/01 | 1 | 0.23 | `bad79c0fb2e15c8e32da2b263199f5df234de203714839f7783718e9bd9c97c3` | `4abe1aa5767f2dee50460f521dce64cb1f7efc731a0f439971a523274a9268cd` |
| T30/02 | 1 | 0.27 | `7cd86317fb9b4257644175d57cc444a962dd27b2f576dfb88093d54e19632d98` | `4abe1aa5767f2dee50460f521dce64cb1f7efc731a0f439971a523274a9268cd` |
| T8/01 | 0 | 0.16 | `a328de4510467025d3cc099f9804693ce6c9908a0705b8dbbdb7a6939a2c6652` | `afc48738041d7bd38fbf66dbd3df24abc25ff6da99d6cf67048abfedf5dc97d7` |

Five invocations, two successes, three failures. Each stdout contained one JSON record. All stderr streams and MML src/lib.rs were empty (SHA-256 `e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855`). All failures reported `subset.source.unsupported_or_inconsistent` without locating a step. Both corrections preserved the statement bytes. T40 grouped the partition clauses privately and separated singleton membership from the existential witness. T30 separated the all-pairs argument from set equality and made the symmetry and transitivity instances explicit. Its diagnostic recurred and the branch stopped. No previous accepted or stopped input ran.

Local handoff `/tmp/mml-eqrel.t4wgLq7k/raw.tar.gz` (SHA-256 `f9b33067d77ac5447f3b60695d824d35e76548e5dd5b4f2d59771309fccf7379`) preserves all five original packages, statements, commands, raw streams, exits, timings, hashes and the source audit.
