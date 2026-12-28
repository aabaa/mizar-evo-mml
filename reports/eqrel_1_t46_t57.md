# EQREL_1 · Images and fibers of functions

28 December 2026 JST · MML #35 parent `bed3d97aced42b93b0e8aafb8b75a5d375b1c989`, tree `f9a05a2984b392c2bc952bb17854a4926a100d56`

**Comparison.** [T57](../mathematics/set_theory/functions/composite_fiber_inclusion.miz#L36-L52) passed in isolation after one correction. T46 stopped on a repeated diagnostic. Only the passing source enters the library.

**Formal acceptance.** None claimed. The CLI reported package results only. Individual certificates, declaration admission and obligation counts remain unavailable. The [official pin and accounting](../doc/design/first100.md#x-order-receipt) are unchanged. No article, G2 or qualification credit.

## Correspondence and selection

Write R(u,v) for membership of the ordered pair ⟨u,v⟩ in R. Coordinates and membership tests range over all objects except where a set binder is specified. Base owns the pair, product and subset vocabulary. The new comparison inputs use no prior theorem or proof trace.

### [T57](../doc/design/first100/items-78-100.tsv#L3794) · Fiber inclusion

For **nonempty** sets X, Y, Z, an element y of Y and supplied functions F from X to Y and G from Y to Z,

    F⁻¹[{y}] ⊆ (G ∘ F)⁻¹[{G(y)}].

The [reserve at 2096](../doc/design/first100/items-78-100.tsv#L3790) applies to all three carriers. SUBSET_1 D1 (67–68) gives y the type set with y ∈ Y. For (A,B,R) equal to (X,Y,F) or (Y,Z,G), the exact graph conditions are

    R ⊆ A × B
    ∀ u ∈ A, ∃ v ∈ B, R(u,v)
    ∀ u,v,w, R(u,v) ∧ R(u,w) ⇒ v = w.

RELSET_1:38 and PARTFUN1:149 give the product bound and single-valuedness. Since both codomains are inhabited, FUNCT_2 D1 (39–41) and line 89 require domain A. These are the map clauses of [Base #33](https://github.com/aabaa/mizar-evo-base/blob/dea977619126614c01e99b72485379d360a547f0/foundation/src/fiber_family_uniqueness.miz#L45-L68) without that theorem's surjectivity, family or equal-fiber hypotheses.

RELAT_1 D6 (504–506), its notation at 535 and the operand reversal at FUNCT_1:445 put F first. PARTFUN1:304 and RELSET_1:522 refine the types. Since y ∈ dom G, G(y,z) characterizes the unique value z = G(y) by FUNCT_1 D2 (138–140). Expanding singleton membership and inverse images gives exactly

    ∀ x, F(x,y) ⇒ ∃ z, G(y,z) ∧ (∃ t, F(x,t) ∧ G(t,z)).

At [each input](../mathematics/set_theory/functions/composite_fiber_inclusion.miz#L62-L103), totality supplies z over y. Take t = y, then use z for the outer witness. The formula includes every x, even outside X. It works when y has no F-preimage and when G identifies distinct values. No composite graph is supplied or constructed. The [stopped partition comparison](https://github.com/aabaa/mizar-evo-base/blob/dea977619126614c01e99b72485379d360a547f0/foundation/partition_fiber_inclusion.md#pointwise-composition-remains-open-in-comparison) asked for a biconditional identifying a separate coarse projection via a map between partitions. T57 has no third graph, partition or refinement.

### [T46](../doc/design/first100/items-78-100.tsv#L3782) · Image bound

For arbitrary sets X and T (X1 at line 1906) and any Function F, **X ⊆ F⁻¹[T] implies F[X] ⊆ T**. Every member of F is an ordered pair of objects and F is single-valued (RELAT_1:34–36,45 and FUNCT_1:34–36,54). RELAT_1 D11 and D12 (1731–1733 and 2104–2106) give

    (∀ x ∈ X, ∃ c, F(x,c) ∧ c ∈ T) ⇒
    (∀ b, (∃ x, F(x,b) ∧ x ∈ X) ⇒ b ∈ T).

If X contains an object outside dom F, the premise is false. No domain restriction was added. For each image witness x, the premise supplies c ∈ T at x, so b = c. This argument is mathematical only. The [stopped order reflection](https://github.com/aabaa/mizar-evo-base/blob/dea977619126614c01e99b72485379d360a547f0/foundation/equal_fiber_order.md#relationship-to-prior-results-and-stopped-goals) compares two target subsets through a surjection. For example, a function missing one target value cannot distinguish its singleton from the empty set by inverse image, yet T46 still holds. T46 also demands no inverse-image construction, recovery equality or intersection law.

### [T42](../doc/design/first100/items-78-100.tsv#L3774) · Excluded before comparison

The item ends at 1570. Line 1572 starts a definition. For nonempty X, a partition S of X and a set A ∈ S, there is an element x of X with A = EqClass(x,S). By D4 (1043–1045) and D6 (1389–1392), this asks for a point whose unique containing block is A. The [Base projection](https://github.com/aabaa/mizar-evo-base/blob/dea977619126614c01e99b72485379d360a547f0/foundation/src/partition_projection.miz#L31-L58) already includes surjectivity and exact incidence fibers. Restricted to inhabited carriers, its surjectivity clause expresses this same representative property. No separate claim or run.

## Locked source

*Equivalence Relations and Classes of Abstraction*, Konrad Raczkowski and Paweł Sadowski, © Association of Mizar Users. Mizar 8.1.15 / MML 5.106.1517. The [lock](../provenance/mml-source.lock.json) matched `~/dot-mml-source-locked.YY27LnXZ/archive.tar` (55,941,120 bytes, SHA-256 `2ca6aa03a8a19aa1d96e4d80c15e32b59bd789c9aff7b0ca9168834c468e8637`). The [inner archive](../doc/design/first100/README.md#distribution-identity) `mizshare.tar.gz` matched `53873cb4336200642f1927f8c2bb4a5307ad015ea95e1940f89af639ef272622`. Both [rank 91](../doc/design/first100/articles.tsv#L92) members were hashed directly. Lines are inclusive, byte ranges zero-based and end-exclusive with final LF included.

| Member or span | Lines | Bytes [start, end) | SHA-256 |
| --- | --- | --- | --- |
| `./mml/eqrel_1.miz` | 1–2454 | [0, 68906) | `edac1469f90b85e4777202dcd850a4526cbe221296b5fb6f3bbb14b4e48cf1a4` |
| T42 item | 1558–1570 | [41206, 41558) | `fc73edb815672ecf74663a5340ac7d8fcbbee47446c6408b8c7a1548404b0e71` |
| T46 statement | 1908–1909 | [53027, 53088) | `bdfc44ab8f007a227263d60bb64205909d750c15196fbb17c792ea10076ead56` |
| T46 item | 1908–1917 | [53027, 53236) | `1c9367739c386d89dd2ab2124a4652246ad10ac905fd8027c4faa3e5229ff697` |
| T57 statement | 2207–2209 | [61897, 62027) | `7ea3ca15066071713ee75fd59ab7b1e84ea23708e51d2d9378d5f18b4ed9c737` |
| T57 item | 2207–2215 | [61897, 62192) | `d04ed230f1f19a8f55bfb050d85a039d6feb1fcda10f945dc6b8e09919d36157` |
| `./abstr/eqrel_1.abs` | 1–531 | [0, 14682) | `78a0d59ea1c567c1af115d74dc8ba2c6300232cdc0dfff038f111ccf3d2eac65` |
| T42 abstract | 379–381 | [9868, 10023) | `71d7702210c3e118eda7953b754940070ab4a4ee87a88e13dc2b63d3fae20d4f` |
| T46 abstract | 419–420 | [10904, 10980) | `a1c8c4c83529b6e554ac51f26946aa7dd92befb56c4c49ffdcdc1a919da56cdd` |
| T57 abstract | 468–470 | [12625, 12770) | `2afc7110e9807716665679f7b3b7c66d858838beb2d00bb2433e03da1f74d5e7` |

## Isolated comparison evidence

The executable matched [the prior identity and fixed inputs](eqrel_1_t8_t30_t40.md#isolated-comparison-evidence) by SHA-256 `d4f752059d3ae98b2dff32e336921e0898db7e2ed8a49cb0fcd8860c8b4df03d` and ELF build ID `70ab2d00e6d30c48ab3fd6327c20e947309faa63`. Its embedded path led to a clean checkout at `b909a5faba5cb31877c17e0d6f6359db3972eb55`, tree `44340024bf08b11641e3910adcd7c2e1be615690`. No rebuild. The six Base files were exported from `dea977619126614c01e99b72485379d360a547f0`, tree `1434cd3b6fdacbe0a17ed955e3b982cb1772df74`. Fixed files, template, executable and run inputs matched before and after. No prior comparison input ran.

Each fresh `runs/<item>/<attempt>/mml` held one new theorem, empty src/lib.rs and the unchanged Cargo manifest and lock. The existing runner used `env -i`, private home, Cargo home, target and temporary directories, offline Cargo, one build job, single-thread settings and hidden GPUs. The archive stores the expanded command for every run.

```sh
/usr/bin/time -v -o ../usage /usr/bin/taskset -c 7 /usr/bin/timeout --signal=KILL 59s \
  /usr/bin/prlimit --core=0:0 --cpu=55:55 --as=2147483648:2147483648 -- \
  /data/project/run-targets/dot-252-b909a5fa.epQhLnvA/debug/cargo-mizar \
  mizar verify --locked --offline --message-format json >../stdout 2>../stderr
```

| Run | Exit | Wall s | Entry SHA-256 | Stdout SHA-256 |
| --- | ---: | ---: | --- | --- |
| T46/01 | 1 | 0.15 | `e2d45b72a7eb0467b075555d1a01f600d41f8e6ce6fbabfdcdc42f300db0f7a8` | `2106c5fdbfb1c0dd694d474f3b94725859f4ec1da7b9e194e5f7fe43e5db0103` |
| T46/02 | 1 | 0.16 | `b99a6e7fed7cd90aa479435a1f785e624840f07c5c497e26dec847e8ed898d60` | `2106c5fdbfb1c0dd694d474f3b94725859f4ec1da7b9e194e5f7fe43e5db0103` |
| T57/01 | 1 | 0.20 | `90bec2edfa5d1768992c53a7c48560fa03b9b5775c2fbda047624e6df8775609` | `386972bf5750129b2326a78ba8ecd5abd7c0fd5292a85606786367132b146b0d` |
| T57/02 | 0 | 0.21 | `30b1badcdc25322baf25292f83963605bf395f77248c1b769bda51520f3549df` | `afc48738041d7bd38fbf66dbd3df24abc25ff6da99d6cf67048abfedf5dc97d7` |

Four invocations, one pass and three failures. Each emitted one JSON record and empty stderr (SHA-256 `e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855`). Both corrections retained identical public statement bytes from the theorem line up to, excluding, the proof line.

- T46 (`9c685cd719a846a1db55f83804827b9079d5d3b6ca4b4df7e42690520cb50e30`) returned `subset.source.unsupported_or_inconsistent` twice. The correction grouped the function and preimage conditions privately and isolated the single-valuedness instance. The repeated diagnostic ended the branch.
- T57 (`6a34d0b46e609c8344528a0fd89f9e15a58b36cf73781c51e46b452f4a874ee6`) initially returned `kernel.theorem.unproved`. The correction isolated the G guard and named the two nested existential tests privately. Neither diagnostic identified a failing step.

Local handoff `/tmp/mml-eqrel-followon.Xlbyxb4k/raw.tar.gz` (SHA-256 `5f782a2daf654cfa2e9bc1903434c7d2815631a60b7a2fda65713224d699a9ec`) preserves all original and corrected packages, statements, fixed inputs, source digests, commands, exits, raw streams and resource logs.
