# FUNCT_2 · Restricting a function by source or target

28 December 2026 JST · MML parent `ed34ce84a0fac3bae84587f11884ac4d0ae57184`, tree `9c983f7f8d63a9989a8174c00d4105e40ea2b299`

**Comparison.** [T34](../mathematics/set_theory/functions/target_restriction.miz#L37-L49) passed in isolation on the first attempt. T32 stopped after its second correction repeated the preceding diagnostic. Only the T34 source enters the library.

**Formal acceptance.** None claimed. The CLI returned package results. Individual certificates, declaration admission and obligation counts remain unavailable. The [official pin and accounting](../doc/design/first100.md#x-order-receipt) are unchanged. No original item, article, G2 or qualification credit.

## Statement correspondence

X, Y and Z are arbitrary sets. Write F(u,v) for membership of the ordered pair in F. All coordinates, including x, range over objects (FUNCT_2 line 34). RELSET_1:38, PARTFUN1:149, FUNCT_1:34–36 and FUNCT_2:39–41,89 give the following graph conditions for a Function of X,Y.

- F ⊆ X × Y and F(u,v) ∧ F(u,w) implies v = w for all u,v,w.
- If Y is inhabited, each u ∈ X has a v ∈ Y with F(u,v). The product bound gives the reverse domain inclusion (RELAT_1:216 and XTUPLE_0:354–356).
- If Y is empty, the product bound already forces F empty, even for inhabited X.

Both comparisons use Base intersection and product directly. Intersection separates inside F, so neither restriction can contain stray nonpairs. The product bound on F makes the unused coordinate test redundant in each rectangle. No restriction graph, domain set or membership law is assumed.

### [T34](../doc/design/first100/items-01-25.tsv#L1897) · Value preserved by target restriction

For a Function F of X,Y, if **Y ≠ ∅, x ∈ X and F(x) ∈ Z**, then restricting F to outputs in Z preserves its value at x. There is no Z ⊆ Y hypothesis. With R = F ∩ (X × Z), RELAT_1:1444–1446 gives R(u,v) iff v ∈ Z and F(u,v). RELSET_1:441 refines the relation type.

The first two guards put x in dom F. Under FUNCT_1:138–140 the third guard is therefore equivalent to ∃ y ∈ Z, F(x,y). The [conclusion](../mathematics/set_theory/functions/target_restriction.miz#L46-L49) expresses the equality at x by

    ∃ y, F(x,y) ∧ R(x,y) ∧ (∀ z, R(x,z) ⇒ z = y).

The [proof](../mathematics/set_theory/functions/target_restriction.miz#L64-L104) retains the selected output y and compares every restricted output with it in F. This both puts x in dom R and identifies the unique value there. Conversely, under the guards the F-edge survives, so equal values give this common witness (compare FUNCT_1:T54–55, lines 1554–1558). Neither off-domain default is used, even if the selected value is itself the empty set. For empty X or empty Z no point satisfies the guards. This is a graph comparison with object outputs. It makes no static conversion of arbitrary objects to sets and gives no separate admission of the original value operator.

### [T32](../doc/design/first100/items-01-25.tsv#L1895) · Totality on a source subset, stopped

For a Function F of X,Y, if **Y = ∅ implies X = ∅**, and **Z ⊆ X**, then F restricted to Z is a Function of Z,Y. The fixed header writes the first guard contrapositively as inhabited(X) ⇒ inhabited(Y), separately from conditional coverage of X. For S = F ∩ (Z × Y), RELAT_1:1068–1070 gives S(u,v) iff u ∈ Z and F(u,v). The attempted conclusion was

    S ⊆ Z × Y
    ∀ x ∈ Z, ∃ y ∈ Y, S(x,y)
    ∀ x,y,z, S(x,y) ∧ S(x,z) ⇒ y = z.

Under the guards this is equivalent to the original type. If Y is empty then X, Z, F and S are empty. Otherwise the function type requires full coverage. Mathematically, each x ∈ Z witnesses that X is inhabited, hence Y is inhabited. The F-output at x survives the cut. Two surviving outputs agree in F. This argument also allows empty Z with inhabited X. The comparator did not establish the result.

## Prior results and stops

The selection used local headers and stop records before any run. The evidence includes file and header hashes. No previous comparison input or proof trace was used.

- [Rectangular laws](https://github.com/aabaa/mizar-evo-base/tree/b9b40e89e2ee0960be45b122aed3e2031f0c99ea/foundation/src) concern range, nesting and monotonicity. [RestrictionLocation and related tests](https://github.com/aabaa/mizar-evo-base/blob/e419910f8a58f92c0c7420d4f590928d734a0b76/foundation/src/relation_restriction.miz) concern edges, images and fibers. [ColumnSelectionPair](https://github.com/aabaa/mizar-evo-base/blob/0ea7c0cd8eaf160f7bf901897935efa3e1e71a82/foundation/src/column_selection.miz) takes a supplied domain and tests one edge. A row with two distinct selected outputs satisfies that test but fails the uniqueness clause of T34. None proves totality on the selected source.
- [Base #35](https://github.com/aabaa/mizar-evo-base/blob/27a52bf267a1e39c27699f2ee0de8b469fb886e3/foundation/transversal_restriction.md) compared an isolated-edge partial inverse and, separately, covered row families. Its stopped transversal statement includes totality as one conjunct. T32 asks only for the original restricted function type, with the empty-target guard. It asks for no inverse or criteria for injectivity, surjectivity or bijectivity. T34 permits collisions between different inputs, even a constant function on two inputs.
- [Base #36 preimages](https://github.com/aabaa/mizar-evo-base/blob/0d82903a376c94240a7d4e94b98809c341434107/foundation/bounded_preimage.md) construct input sets. [Path tests](https://github.com/aabaa/mizar-evo-base/blob/0d82903a376c94240a7d4e94b98809c341434107/foundation/composite_paths.md) use a supplied composite. Neither restriction uses a second map, composite graph or any stopped construction or preservation result.

## Locked source

*Functions from a Set to a Set*, Czesław Byliński, © Association of Mizar Users. Mizar 8.1.15 / MML 5.106.1517. The [lock](../provenance/mml-source.lock.json) matched `~/dot-mml-source-locked.YY27LnXZ/archive.tar` (55,941,120 bytes, SHA-256 `2ca6aa03a8a19aa1d96e4d80c15e32b59bd789c9aff7b0ca9168834c468e8637`). The [inner archive](../doc/design/first100/README.md#distribution-identity) `mizshare.tar.gz` matched `53873cb4336200642f1927f8c2bb4a5307ad015ea95e1940f89af639ef272622`. The order, [rank 23](../doc/design/first100/articles.tsv#L24) source and abstract digests and both inventory spans agreed. Lines are inclusive. Byte ranges start at zero and exclude the end offset, counting the final LF.

| Member or span | Lines | Bytes | SHA-256 |
| --- | --- | --- | --- |
| `./mml/funct_2.miz` | 1–2714 | [0, 67124) | `3220eb2d590429f0548129b8560006ea8aa14b6553c756283b9be9a837124215` |
| T32 statement | 700–702 | [17072, 17183) | `897f870f4ead9291294c3942056d68aeab7f967c6f34fcff400be0e3e14de626` |
| T32 item | 700–724 | [17072, 17622) | `fd96cf1bc06c93eeee82e4bde33e4464723b945a35de0233e77e23a557248a97` |
| T34 statement | 729–731 | [17702, 17795) | `5be336db804b7d8d7d01a31bcdaab3b8428636cefd9d62e12b615ab5aa0c44bb` |
| T34 item | 729–740 | [17702, 17982) | `5c74f2f1edda3df40a15448b4bb8debc8aa00ae413f6137fd67b97ec973885c5` |
| `./abstr/funct_2.abs` | 1–930 | [0, 25302) | `c2364bc65edf36b7c94b671763b83c483a8140ad314f2bc6d41ce522616a1181` |
| T32 abstract | 241–243 | [7015, 7135) | `2346c2679c20bea6004f7050a11427001c5cbacd4be31aa8c2844dad2ccfc72a` |
| T34 abstract | 248–250 | [7214, 7322) | `8e8369ebde68231be73deca30ee8ffb51479c4cf04476604d5c52e7568566820` |

## Isolated comparison evidence

The read-only comparator matched [the recorded identity and fixed inputs](eqrel_1_t8_t30_t40.md#isolated-comparison-evidence) by SHA-256 `d4f752059d3ae98b2dff32e336921e0898db7e2ed8a49cb0fcd8860c8b4df03d` and ELF build ID `70ab2d00e6d30c48ab3fd6327c20e947309faa63`. Its embedded path led to a clean checkout at `b909a5faba5cb31877c17e0d6f6359db3972eb55`, tree `44340024bf08b11641e3910adcd7c2e1be615690`. The six Base inputs exported from `0d82903a376c94240a7d4e94b98809c341434107` matched those fixed hashes. Only base.relations and base.subset were imported.

The unchanged runner used a fresh `runs/<item>/<attempt>/mml` per invocation, one new theorem, empty src/lib.rs and the fixed Cargo manifest and lock. Each expanded command used `env -i`, private home, Cargo home, target and temporary directories, one job, single-thread settings and hidden GPUs. The runner verified fixed files, executable and inputs before and after each comparison.

```sh
/usr/bin/time -v -o ../usage /usr/bin/taskset -c 7 /usr/bin/timeout --signal=KILL 59s \
  /usr/bin/prlimit --core=0:0 --cpu=55:55 --as=2147483648:2147483648 -- \
  /data/project/run-targets/dot-252-b909a5fa.epQhLnvA/debug/cargo-mizar \
  mizar verify --locked --offline --message-format json >../stdout 2>../stderr
```

| Run | Exit | Wall s | Entry SHA-256 | Stdout SHA-256 |
| --- | ---: | ---: | --- | --- |
| T32/01 | 1 | 0.21 | `9690d138b0620894443b7ddfdd9e6070358f7a7f306de96b1a3be03e85cc58e4` | `c1c6c68fb737faf6fba92454bb8a5e25e9d13f2bcfb6e8dc84759225326e38ae` |
| T32/02 | 1 | 0.24 | `ac2f2a4ed644490c6500a664ac49a978393cb37dfb42ab5b84517e3ca0dba2aa` | `14efec969e56cb5d3a9d9e8e77b2c81f68768b9ec1269a2fdf6e3332227ab5cd` |
| T32/03 | 1 | 0.24 | `f01642b490f775321c0be1ad1932dcdc62ce0cdfd3e8f35c2516cba06fa47834` | `14efec969e56cb5d3a9d9e8e77b2c81f68768b9ec1269a2fdf6e3332227ab5cd` |
| T34/01 | 0 | 0.22 | `3cb1e0ec7277f36de4fd49f73827767254be5877d9a643c54400c72a2d51a402` | `afc48738041d7bd38fbf66dbd3df24abc25ff6da99d6cf67048abfedf5dc97d7` |

Two originals, four invocations, one success and three failures. Each emitted one JSON record and empty stderr (SHA-256 `e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855`). Statement hashes cover the theorem line through the line before proof.

- T32 (`a9c8f43ed2ba938eb6422ba0e1b05165e4b6ba1d9e7b60698e330db3f75b2b89` throughout) first returned `subset.source.unsupported_or_inconsistent`. Grouping the guards privately and separating the coverage steps returned `kernel.theorem.unproved`. The second correction grouped the full premise and isolated the inhabitedness, pair membership and single-valuedness steps. The identical kernel diagnostic ended the branch. Neither diagnostic located a failing step.
- T34 (`7deaa2a84ae9737706ae59f812395035955bad9bd0abd6c653dcdb6fbd823bff`) returned `success: true`. The library file matches the isolated input byte for byte.

Local handoff `/tmp/mml-funct2.Yb6Ye7ay/raw.tar.gz` (SHA-256 `77a7f805c4f4cc76cc95801d899391b538e5f5a51ea35426596472c411f8d653`) preserves all original and corrected packages, statements, expanded commands, raw streams, exits, resource logs, fixed inputs, metadata and hashes.
