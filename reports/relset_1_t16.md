# RELSET_1 T16 · Domain and range of a relation containing the source diagonal

29 December 2026 JST · MML parent `13fbd893a4c8aa9afcce48a5672294474a784fba`, tree `975234682a18e66b6b9144d33970b640daca4ee6`

**Comparison.** [DiagonalCoverage](../mathematics/set_theory/relations/diagonal_coverage.miz#L19-L23) passed on the second correction. One original, three isolated invocations, two failures and one success.

**Formal acceptance.** None. The package result supplies no declaration admission, independent certificate or obligation count. The [official pin and accounting](../doc/design/first100.md#x-order-receipt) remain unchanged. No item, article, G2, qualification or Stage2 credit.

## Exact statement and proof

[RELSET_1 T16](../doc/design/first100/items-01-25.tsv#L1560) says that for a Relation R of X,Y, **id X ⊆ R implies X = dom R and X ⊆ rng R**. X and Y are arbitrary sets. The reserves and mode occur at source lines 30, 37–38 and 67, abstract lines 26, 33–34 and 47. The original proof cites [T15](../doc/design/first100/items-01-25.tsv#L1559) (395–414, abstract 161–162), which projects each loop on an arbitrary A in both directions. Taking A = X gives both inclusions. The domain bound at 49–58 and 229–230 supplies the reverse inclusion.

Write R(x,y) for ⟨x,y⟩ ∈ R. All coordinates are objects. The comparison expands the theorem as

    R ⊆ X × Y  ∧  (∀ u ∈ X, R(u,u))
      ⇒  (∀ x, x ∈ X ⇔ ∃ y, R(x,y))  ∧  X ⊆ graph_range(R).

- [RELAT_1 D10](../doc/design/first100/items-01-25.tsv#L868) (871–893, local Def8) gives exactly the pairs ⟨u,u⟩ for u ∈ X. Thus diagonal inclusion gives every loop. Conversely every member of the identity is a pair, so the loop test gives inclusion ([RELAT_1 T47](../doc/design/first100/items-01-25.tsv#L874), 954–963).
- [XTUPLE_0 D12–13](../doc/design/first100/items-01-25.tsv#L332-L333) and RELAT_1 lines 216 and 223 identify the projections. The first conjunct is equality by extensionality. [Base graph_range](https://github.com/aabaa/mizar-evo-base/blob/0d82903a376c94240a7d4e94b98809c341434107/foundation/src/relations.miz#L26-L30) tests for an incoming edge.
- [The domain proof](../mathematics/set_theory/relations/diagonal_coverage.miz#L43-L79) takes x itself as the output for x ∈ X. Conversely every edge lies in X × Y, so its first coordinate lies in X. The internal witness test y ∈ {y,y} follows from unordered pair membership for every object. It adds no premise. [The range proof](../mathematics/set_theory/relations/diagonal_coverage.miz#L80-L96) takes x as the input to the same loop.

No identity, domain or preimage set is assumed. Empty X forces R empty. Empty Y also forces X empty under the loop condition. For X = {a}, Y = {a,b} with a ≠ b, the two edges (a,a) and (a,b) satisfy the hypotheses. The range strictly contains X and the row has two values.

## Independence and Base correspondence

The [Base diagonal comparison](https://github.com/aabaa/mizar-evo-base/blob/5686bd5733c05520f8a81a61c43126ba437923dc/foundation/src/diagonal_relation.miz#L25-L32) (592) constructs and identifies the exact diagonal. T16 concerns an arbitrary relation containing it. The [stopped unit laws](https://github.com/aabaa/mizar-evo-base/blob/5686bd5733c05520f8a81a61c43126ba437923dc/foundation/diagonal_relation.md#compositeunits--stopped) compare supplied composites. [EQREL_1 T8](eqrel_1_t8_t30_t40.md) establishes nonemptiness from a set witness on a square. T16 covers every object of X in a rectangle, including the strict example above.

For the [bounded preimage](https://github.com/aabaa/mizar-evo-base/blob/0d82903a376c94240a7d4e94b98809c341434107/foundation/src/bounded_relation_preimage.miz#L24-L31), take target Y itself. Every edge ends in Y by the product bound (ZFMISC_1 T87, 1176–1177). Thus ∃ y R(x,y) and ∃ y ∈ Y R(x,y) are equivalent, so T16 identifies that preimage with all of X under the diagonal hypothesis. Construction and the source bound alone permit the empty relation on inhabited X. [FUNCT_1 T70](funct_1_t70.md) filters sources by restriction. Neither result gives this coverage. The passing proof uses the unbounded domain test directly.

The review included local MML and Base headers, graph and projection proofs and stop reports. Earlier GRFUNC_1 subgraph results compare functions under inclusion. PARTFUN1 T1/T67/T79 concern agreement, and ORDERS_1 T7/T35/T57 concern connectedness, order restriction and chains. No function, order, composition or family construction enters T16. No prior test, stopped input, theorem module or proof trace ran.

## Locked source

*Relations Defined on Sets*, Edmund Woronowicz, © Association of Mizar Users. Mizar 8.1.15 / MML 5.106.1517. The [lock](../provenance/mml-source.lock.json) matched `~/dot-mml-source-locked.YY27LnXZ/archive.tar` (55,941,120 bytes, SHA-256 `2ca6aa03a8a19aa1d96e4d80c15e32b59bd789c9aff7b0ca9168834c468e8637`). The [inner archive](../doc/design/first100/README.md#distribution-identity) `mizshare.tar.gz` matched `53873cb4336200642f1927f8c2bb4a5307ad015ea95e1940f89af639ef272622`. The first 100 identifiers and both [rank 19](../doc/design/first100/articles.tsv#L20) hashes agreed. The source and numbered abstract formulas matched after removing layout and the abstract terminator. Lines are inclusive. Byte intervals start at zero, exclude the end and include the final LF.

| Member or span | Lines | Bytes | SHA-256 |
| --- | --- | --- | --- |
| `./mml/relset_1.miz` | 1–897 | [0, 21139) | `b6529a2cffeed585b3304e92b18d5dd5f310743a50043503e8a1a32afc6f7ce0` |
| T16 statement | 416–417 | [10051, 10102) | `8a9b15923d214042dbfba52c3fa234cf9fa9fcbefe3c7ff2433771c962c83d97` |
| T16 item | 416–418 | [10051, 10111) | `ceff4ca29b29d4e6926d3a135d2d4108c9a2efd8d508c005ae69cbb60180fc8a` |
| `./abstr/relset_1.abs` | 1–323 | [0, 7451) | `210cd39836141a24321e19a8832bb64885f3816cc7353a4193e65633be42bd30` |
| T16 abstract | 164–165 | [3707, 3774) | `ef01021a4274def90f4b634de432d5c42e8f056225bc88d06718aa51985611df` |

## Isolated comparison evidence

Before and after, the read-only comparator matched the [prior identity](funct_1_t70.md#isolated-comparison-evidence), SHA-256 `d4f752059d3ae98b2dff32e336921e0898db7e2ed8a49cb0fcd8860c8b4df03d`, ELF build ID `70ab2d00e6d30c48ab3fd6327c20e947309faa63`. The embedded path led to a clean checkout at `b909a5faba5cb31877c17e0d6f6359db3972eb55`, tree `44340024bf08b11641e3910adcd7c2e1be615690`. Six fixed files came from Base `0d82903a376c94240a7d4e94b98809c341434107`, tree `e7025b77e00f58b2ef6fadc59d114b0d04b82f99`. Only base.relations and base.subset were imported.

Each fresh `runs/T16/{01,02,03}/mml` contained the fixed manifest and lock, empty src/lib.rs and one new source. The existing runner used the following command from each package, with r set to the absolute parent directory. It checked fixed files and package inputs before and after each invocation.

```sh
/usr/bin/env -i HOME="$r/home" CARGO_HOME="$r/cargo" CARGO_TARGET_DIR="$r/target" TMPDIR="$r/tmp" \
  PATH=/home/nakasho/.rustup/toolchains/stable-x86_64-unknown-linux-gnu/bin:/usr/bin:/bin \
  LC_ALL=C CARGO_NET_OFFLINE=true CARGO_BUILD_JOBS=1 RAYON_NUM_THREADS=1 RUST_TEST_THREADS=1 \
  OMP_NUM_THREADS=1 OPENBLAS_NUM_THREADS=1 CUDA_VISIBLE_DEVICES= ROCR_VISIBLE_DEVICES= HIP_VISIBLE_DEVICES= \
  /usr/bin/time -v -o ../usage /usr/bin/taskset -c 7 /usr/bin/timeout --signal=KILL 59s \
  /usr/bin/prlimit --core=0:0 --cpu=55:55 --as=2147483648:2147483648 -- \
  /data/project/run-targets/dot-252-b909a5fa.epQhLnvA/debug/cargo-mizar \
  mizar verify --locked --offline --message-format json >../stdout 2>../stderr
```

| Run | Exit | Wall s | Source SHA-256 | Stdout SHA-256 |
| --- | ---: | ---: | --- | --- |
| 01 | 1 | 0.18 | `5e013cc831d328b683ce0dc04b181a72cc71ac57f8abd34c3dfbaa315c5826e3` | `d05c5e0b71721da97c65433da6162459eb43570344fadd4cffd250f8676cb866` |
| 02 | 1 | 0.20 | `1c55f72095b74f9d4a10caf5f2d1aafb56b92ce9df3c6164d260b676a06e7645` | `2fcde89e8bd5fd2e0bef2543a6e9b81147d69d665696b81c65320ec2709fd7df` |
| 03 | 0 | 0.20 | `d5a4e674b705a30ffa1b8abfb2d504e3cef7e87baf2b653d11ae0aca47d4baab` | `afc48738041d7bd38fbf66dbd3df24abc25ff6da99d6cf67048abfedf5dc97d7` |

Each produced one JSON line (184, 166, 94 bytes respectively) and empty stderr (SHA-256 `e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855`). The statement from theorem through the LF before proof was identical throughout (`a84bd94882e27aa07a43fa1c8a7b8b1c4087e9562d7e1984b5f9e434a5e8a1cf`).

1. The direct proof returned `subset.source.unsupported_or_inconsistent`.
2. Grouping the hypotheses in a private predicate returned `kernel.theorem.unproved`. Neither failure located a step.
3. Abbreviating the outgoing test, separating both implications and proving the range inclusion explicitly returned `success: true`. The library file is byte-identical to this input.

Local handoff `/tmp/mml-grfunc.dLeWl6Je/raw.tar.gz` (SHA-256 `56be0ce702e6579f3bd1cd9f53cb8d65386f2e0a773b2a492786bc31354017d6`) contains all three packages, expanded commands, exits, streams, timings, fixed inputs, prior comparisons' file hashes, source spans and identity checks.
