# FUNCT_1 · Images, preimages and restrictions

29 December 2026 JST · MML parent `ff7ce973056de0955479b0a957e9f7c3627c4321`, tree `30d21044a0e5f81f648b8c6892c1c681bb550ce8`

**Comparison only.** Four original statements enter the library. Five isolated packages passed on attempt 03, but the post-run audit found that T113 is equivalent to a prior stop. T113 is withheld and excluded from the count. The archive preserves all 15 inputs, including the ten failures. Package success supplies no independent certificate, declaration admission or obligation count. The [official pin and accounting](../doc/design/first100.md#x-order-receipt) are unchanged. No formal, item, article, G2, qualification or Stage2 credit.

## Shared correspondence

Write R(x,y) for membership of the ordered pair in R. All coordinates and graph members range over **objects**. A, B, X and Y are arbitrary sets, with A and B standing for X1 and X2. The reserves are FUNCT_1 30 and 76–77 (abstract 26 and 53–54).

* A [Relation](../doc/design/first100/items-01-25.tsv#L798) is a set whose every member is an ordered pair (RELAT_1 30, 34–36, 45). A [Function](../doc/design/first100/items-01-25.tsv#L1057) additionally has at most one output at each input (FUNCT_1 34–36, 54). [Injectivity](../doc/design/first100/items-01-25.tsv#L1094) means F(u,w) and F(v,w) imply u = v. Indeed each edge gives a defined input and its value, and a defined input has exactly one such edge. These are the graph readings of FUNCT_1 156–157 and 784–786. No evaluation theorem is imported.
* [Image](../doc/design/first100/items-01-25.tsv#L946) membership I(y,R,A) means ∃ x ∈ A, R(x,y). [Preimage](../doc/design/first100/items-01-25.tsv#L968) membership P(x,R,Y) means ∃ y ∈ Y, R(x,y). RELAT_1 1731–1733 and 2104–2106 give these tests directly. FUNCT_1 [1582–1586](../doc/design/first100/items-01-25.tsv#L1139) and [1831–1833](../doc/design/first100/items-01-25.tsv#L1149) describe the same operations using defined values.
* Equality of sets is expanded at every object, and equality of relations at every ordered pair since both sides contain only pairs. Inclusion is expanded as implication at every object or via Base `SubsetDef`. [Intersection and difference](../doc/design/first100/items-01-25.tsv#L21-L22) use conjunction and exclusion (XBOOLE_0 102–104, 125–127).

Each file states the expanded formula in full. Private predicates name parts of it inside the proof. The only imports are `base.relations` and, for T87, `base.subset`. No original label, supplied image, inverse, restriction, composite or other group member serves as a premise.

## Four retained statements

### [T63](../doc/design/first100/items-01-25.tsv#L1144) · Detecting injectivity

For any Function F, if **F[A ∩ B] = F[A] ∩ F[B] for every A and B**, then F is injective. The [statement](../mathematics/set_theory/functions/intersection_detects_injectivity.miz#L26-L36) keeps the full biconditional for every output in the hypothesis. Given F(u,w) and F(v,w), specialize it at {u} and {v}. Both images contain w. A common source in the intersection must equal both u and v. The singletons are unordered pairs with repeated entries, so their elements need no set type.

### [T64](../doc/design/first100/items-01-25.tsv#L1145) · Removing sources

For any injective Function F, **F[A ∖ B] = F[A] ∖ F[B]**. The [statement](../mathematics/set_theory/functions/image_difference.miz#L33-L43) permits sources outside the domain. A witness in A outside B excludes any B-witness for the same output by injectivity. Conversely, a witness in A for an output absent from F[B] cannot belong to B. For distinct a,b with a common output, A = {a} and B = {b} would violate the forward implication.

### [T87](../doc/design/first100/items-01-25.tsv#L1169) · Reflecting image inclusion

For a Function F, **F[A] ⊆ F[B], A ⊆ dom F and injectivity imply A ⊆ B**. In the [statement](../mathematics/set_theory/functions/image_order_reflection.miz#L39-L49) only A requires coverage. For each x in A take an output y, transfer y to F[B], then identify its B-source with x. The empty graph with A nonempty and B empty shows why the domain guard matters.

### [T90](../doc/design/first100/items-01-25.tsv#L1172) · Extending a preimage witness

For **arbitrary Relations R and S**, rng R ⊆ dom S implies **R⁻¹[X] ⊆ (R*S)⁻¹[S[X]]**. The [statement](../mathematics/set_theory/relations/preimage_path_extension.miz#L58-L67) uses [projections](../doc/design/first100/items-01-25.tsv#L332-L333) (XTUPLE_0 354–356, 384–386 and RELAT_1 216, 223). Here [R*S](../doc/design/first100/items-01-25.tsv#L835-L836) follows R first (RELAT_1 504–506, 535). Given R(x,y) with y in X, coverage gives S(y,z). The conclusion requires some z with I(z,S,X) and ∃ t (R(x,t) ∧ S(t,z)). Both existential tests can use y. Neither uniqueness nor totality on X is required. With R containing just (a,b), X = {b} and S empty, dropping coverage would make the inclusion false.

T87 and T90 use t ∈ {t,t} internally to handle an unrestricted witness. Unordered pair membership proves this for every object.

## [T113](../doc/design/first100/items-01-25.tsv#L1231) · Withheld after comparison

For every Y and Function F, the [target restriction](../doc/design/first100/items-01-25.tsv#L916) to Y equals the [source restriction](../doc/design/first100/items-01-25.tsv#L884) to F⁻¹[Y] (RELAT_1 1444–1446 and 1068–1070). The archived statement (`runs/T113/03/statement`) tests **y ∈ Y ∧ F(x,y) iff P(x,F,Y) ∧ F(x,y)**. Use y itself going forward. In reverse, functionality identifies the preimage witness with y. A row with two distinct outputs, only one in Y, would invalidate the reverse implication.

The original selection missed an equivalence with the stopped [EQREL_1 T46](eqrel_1_t46_t57.md#t46--image-bound). For fixed F and Y, T46 says that for every X, X ⊆ F⁻¹[Y] implies F[X] ⊆ Y. Take X = {x} to get the reverse implication of T113. Conversely, apply that implication to each edge from any such X to get T46. The forward implication of T113 always holds. The distinct source labels thus give the same condition, even for a general relation. No prior input ran, but the new comparison overlapped the mathematical stop. The three attempts remain in the archive for audit only. No further attempt or replacement was made.

## Selection and independence

One survey of the three fixed articles used the first-25 item index, 222 distinct local theorem headers (including the 221 from the preceding review) and local stop reports. The retained group excludes the [screened-out singleton-fiber and disjointness statements](funct_1_t70.md) and the stopped [image bound](eqrel_1_t46_t57.md), [composite coverage and range reflection](funct_1_composite_restrictions.md) and [restriction totality](funct_2_t32_t34.md). T63 assumes preservation for every pair of sets, with no hypothesis about singleton fibers. T64 concerns direct image difference. T87 reflects **direct** image order for partial injections, distinct from preimage order for surjections. [T29](funct_1_composite_restrictions.md#stopped-comparisons) shares the use of injectivity. Its coverage test is the special case of T87 with the entire domain of G as A and the range of another Function as B. T87 allows any covered A and any B. For example, let F contain (a,c) and (b,d) with distinct inputs and outputs. With A = B = {a}, image inclusion holds, while the image of B misses d and the full-range premise of T29 fails. No second graph or composite is present in T87.

[T57](eqrel_1_t46_t57.md) follows a fixed value through two total maps. T90 allows multivalued graphs, an arbitrary set X and a range-to-domain condition. [T99/T100](funct_1_composite_restrictions.md) compare restricted composites of functions. T90 establishes an inclusion for unrestricted relations. Neither [diagonal coverage](relset_1_t16.md) nor [nested projection recovery](relset_1_t23.md) was reused. The bounded universal preimage and complement comparisons require different hypotheses. No new Base pin or prior input was used.

## Locked source

*Functions and Their Basic Properties*, Czesław Byliński, © Association of Mizar Users. Mizar 8.1.15 / MML 5.106.1517. The [locked archive](../provenance/mml-source.lock.json) at `/home/nakasho/dot-mml-source-locked.YY27LnXZ/archive.tar` matched 55,941,120 bytes and SHA-256 `2ca6aa03a8a19aa1d96e4d80c15e32b59bd789c9aff7b0ca9168834c468e8637`. The [inner archive](../doc/design/first100/README.md#distribution-identity) matched `53873cb4336200642f1927f8c2bb4a5307ad015ea95e1940f89af639ef272622` and the first 100 names matched in order. Both [rank 14](../doc/design/first100/articles.tsv#L15) members matched. Each statement agreed with its numbered abstract after removing layout, the theorem marker and the abstract's final semicolon. Lines are inclusive. Byte intervals are zero-based and end-exclusive, including the final LF.

| Member or span | Lines | Bytes | SHA-256 |
| --- | --- | --- | --- |
| `./mml/funct_1.miz` | 1–3507 | [0, 81415) | `9a61e41d3f4b33e56a1f0195448bb9826f75552e0289cc2dee79dc766150c222` |
| `./abstr/funct_1.abs` | 1–782 | [0, 17347) | `e93d23617ff57589741d06a839e2560287ed5623d594666635c36a629d54f865` |
| T63 statement | 1728–1729 | [40339, 40422) | `c444c013b8124a01d8f286bf8e26172c5f30a659b8c5756ce8f60480f298a00d` |
| T63 item | 1728–1743 | [40339, 40788) | `7872500d760020c21b63a6045a3c921a86976c85b745ee45b45a44fd475bea55` |
| T63 abstract | 360–361 | [8366, 8464) | `699c8b8c95bf365c4245b07aa98349527b01e0393bdb77bb6d3b00ba7cc8db92` |
| T64 statement | 1745–1746 | [40789, 40852) | `845b6a902f91076f7d00c13762ea43f96f9082a989f4048c8b0e39f885c184ad` |
| T64 item | 1745–1769 | [40789, 41430) | `22f5d59f60354a25aa11f2c33afec88cdcd5511eca748547a8c50e634ad18eb6` |
| T64 abstract | 363–364 | [8465, 8543) | `f822a22e00c4836705c56999702b24d658fef34b6400b75013ca7979ef9368f4` |
| T87 statement | 2251–2252 | [52673, 52747) | `24ec749601e9855853f51dd421dd7a175a0875f896b736d42c96821d2cf6840c` |
| T87 item | 2251–2264 | [52673, 53014) | `0d7d4c0bda7c16564c32028f15abd9b375cc7947a2e712157ea04ac092be3f50` |
| T87 abstract | 442–443 | [10103, 10192) | `b08cbe1be02d087752e024351ad8f6fa9ecdce68adfba15159db41c92c38325f` |
| T90 statement | 2328–2329 | [54402, 54455) | `5ab9ebebb1cbb5a4f5d34a082f2e4a8be060c790241c3c0a2ede16aa32bc9831` |
| T90 item | 2328–2343 | [54402, 54846) | `b3c8d17c043efbebf0195a4c2f1cbaa0c1e80b9d1e5a11e63de2a3b32e8606a1` |
| T90 abstract | 451–452 | [10336, 10404) | `39899af6acafa3752df4eee6a905a6d7ac45db227aed8c0206a19a2144040f0b` |
| T113 statement | 3455–3456 | [80369, 80434) | `4c880f53816eb4f88e6d829531d4144ebdb256ec28661d60b75ab4020bec7db1` |
| T113 item | 3455–3472 | [80369, 80779) | `bba8140503848789bf1744edda6dc0b7ba3b1f21583342ee3328a734f7c37e25` |
| T113 abstract | 769–770 | [17048, 17129) | `c61119e6bd9172700b27d7f210a90b473f509deffccbee0293373f0fb7459149` |

## Isolated comparison evidence

The [existing comparator](funct_1_composite_restrictions.md#isolated-comparison-evidence) matched before and after. SHA-256 `d4f752059d3ae98b2dff32e336921e0898db7e2ed8a49cb0fcd8860c8b4df03d`, ELF build ID `70ab2d00e6d30c48ab3fd6327c20e947309faa63`. The embedded checkout was clean at `b909a5faba5cb31877c17e0d6f6359db3972eb55`, tree `44340024bf08b11641e3910adcd7c2e1be615690`. The six fixed Base files matched `5686bd5733c05520f8a81a61c43126ba437923dc`, tree `2efb9aec6e7c586a2942cc281c17ce5b57fa93f6`.

Each fresh package contained the fixed manifest and lock, empty src/lib.rs and one source. With r set to `/tmp/ev-relations.5M7qiwIj/runs/<item>/<attempt>`, the runner executed from `$r/mml`.

```sh
/usr/bin/env -i HOME=$r/home CARGO_HOME=$r/cargo CARGO_TARGET_DIR=$r/target TMPDIR=$r/tmp \
  PATH=/home/nakasho/.rustup/toolchains/stable-x86_64-unknown-linux-gnu/bin:/usr/bin:/bin \
  LC_ALL=C CARGO_NET_OFFLINE=true CARGO_BUILD_JOBS=1 CARGO_PROFILE_DEV_DEBUG=0 \
  CARGO_PROFILE_TEST_DEBUG=0 CARGO_INCREMENTAL=0 RAYON_NUM_THREADS=1 RUST_TEST_THREADS=1 \
  OMP_NUM_THREADS=1 OPENBLAS_NUM_THREADS=1 CUDA_VISIBLE_DEVICES= ROCR_VISIBLE_DEVICES= HIP_VISIBLE_DEVICES= \
  /usr/bin/time -v -o ../usage /usr/bin/taskset -c 5 /usr/bin/timeout --signal=KILL 59s \
  /usr/bin/prlimit --core=0:0 --cpu=55:55 --as=2147483648:2147483648 -- \
  /data/project/run-targets/dot-252-b909a5fa.epQhLnvA/debug/cargo-mizar \
  mizar verify --locked --offline --message-format json >../stdout 2>../stderr
```

Every branch returned exit 1 with `subset.source.unsupported_or_inconsistent` on 01. Naming quantified assumptions privately on 02 changed the result to exit 1 with `kernel.theorem.unproved`. Neither diagnostic identified a failed step. On 03 the proofs specialized the intersection law at the two singletons (T63), made the equal-source argument explicit (T64 and T87), separated the projection tests and path witnesses (T90), and identified the two outputs explicitly (T113). All five returned exit 0 with one JSON record reporting `success: true`. Each branch ended there. The header from `theorem` through LF before `proof` stayed byte-identical across all three attempts.

| Item | Wall seconds 01 / 02 / 03 | Native header SHA-256 | Successful file SHA-256 |
| --- | --- | --- | --- |
| T63 | 00.17 / 00.18 / 00.19 | `23b86c31c46dd0f668c6c59d5d2897c9c3646c33f3635d0558082b425be3fcd2` | `6c17c088012c21a2fa744a3ccedf77c4bfa5877be8fed6151587f6a70e6efaf7` |
| T64 | 00.30 / 00.18 / 00.22 | `2b6fbd13b57a77eb9cf0bdc6a3998deb8349b0d91762804021c7a70ce7e38409` | `9ca252acbb89092b4b446414efbc12a9685833d1fba187825695dd4d7d3cbe97` |
| T87 | 00.18 / 00.19 / 00.23 | `9c3bd0f3f6f8e011c655e3bf030e72c6f5bf344b603f3227c7ddabb5180e9337` | `95021989a0c8accb1f9302e6fef9cb29bae1550181ff0b956d46f683e7e2c2a4` |
| T90 | 00.18 / 00.18 / 00.21 | `5ffdb5588198d1aff47c703660414351fd421f16f084808ca403ae1e39a7fa36` | `e9f6ef44b3781debed9c7b1f530d51801bbff1c2845f8130671cac5dd5b7dfdc` |
| T113 | 00.16 / 00.15 / 00.17 | `240d7bf46868e6981e411689fe9cb3e0a9967324d9028678da0dda227af14252` | `866a8415dcc3b5d08527e519b62c07082ba5ea9536662c4d781047d05f8f14fa` |

All stderr streams were empty. Each successful stdout was 94 bytes, SHA-256 `afc48738041d7bd38fbf66dbd3df24abc25ff6da99d6cf67048abfedf5dc97d7`. The four library files matched their successful inputs byte for byte. The T113 hashes identify archive evidence only.

Local handoff `/tmp/ev-relations.5M7qiwIj/raw.tar.gz` (SHA-256 `4dfea8b6d10e1c4abe9123719dad2a7e132686ca6c1c728f75ff0721bae600ed`) contains all packages, commands, streams, timings, exits, input hashes, identities, surveyed headers and stop records. See `raw/results.tsv` for per-attempt hashes and resource use, `raw/spans.tsv` for reference offsets and `manifest.sha256` for the inventory. Original excerpts and notices are isolated under `reference-GPL` outside the library.
