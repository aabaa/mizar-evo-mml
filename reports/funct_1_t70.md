# FUNCT_1 · Preimage under restriction

28 December 2026 JST · MML parent `ed34ce84a0fac3bae84587f11884ac4d0ae57184`, tree `9c983f7f8d63a9989a8174c00d4105e40ea2b299`

**Comparison.** [RestrictionPreimage](../mathematics/set_theory/relations/restriction_preimage.miz#L24-L29) passed in isolation after one correction. One new original, two CLI invocations. T71 and T74 were screened out before testing.

**Formal acceptance.** None claimed. Package success gives no independent certificate, declaration admission or obligation count. The [official pin and accounting](../doc/design/first100.md#x-order-receipt) are unchanged. No article, G2, qualification or Stage2 credit.

## [T70](../doc/design/first100/items-01-25.tsv#L1152) · Exact correspondence

For arbitrary sets X and Y and any Relation R, **(R|X)⁻¹[Y] = X ∩ R⁻¹[Y]**.
The reserves are at FUNCT_1 lines 30 and 76–77, abstract lines 26 and 53–54.
Write R(x,y) for membership of [the ordered pair](https://github.com/aabaa/mizar-evo-base/blob/0d82903a376c94240a7d4e94b98809c341434107/foundation/src/relations.miz#L9-L18) in R.
RELAT_1 lines 30, 34–36 and 45 require a set R with

    ∀ p ∈ R, ∃ u,v, p = ⟨u,v⟩.

All p, u, v, x and y range over objects. The only guard on R is the displayed relation condition.
[Restriction](../doc/design/first100/items-01-25.tsv#L884) (RELAT_1 D11, 1068–1070, local label Def9) tests x ∈ X on an edge.
[Preimage](../doc/design/first100/items-01-25.tsv#L968) (RELAT_1 D14, 2104–2106, local label Def12) tests for an edge ending in Y.
Expanding both sets by these tests and XBOOLE_0 D4 (102–104) gives the comparison statement by extensionality.

    ∀ x, (∃ y ∈ Y, x ∈ X ∧ R(x,y)) ⇔ (x ∈ X ∧ ∃ y ∈ Y, R(x,y)).

[Forward](../mathematics/set_theory/relations/restriction_preimage.miz#L38-L59), the witness gives the source test and still reaches Y.
[In reverse](../mathematics/set_theory/relations/restriction_preimage.miz#L60-L81), the source test retains that same edge.
Outside X or the domain both tests fail. Empty sets and multivalued rows are allowed.
The private predicates abbreviate formulas only. No graph, preimage set or constructor is supplied as a premise.
The comparison proves the expanded law and makes no construction claim.

[Base #36](https://github.com/aabaa/mizar-evo-base/blob/0d82903a376c94240a7d4e94b98809c341434107/foundation/src/bounded_relation_preimage.miz#L24-L31) constructs a preimage within a given product. The witness test here uses the same order of conjuncts without importing that proof or imposing its bounds. T70 filters **sources**. For example, if one source reaches two distinct targets, it belongs to both singleton preimages, even though the targets have empty intersection. T70 still holds. No function, surjection, saturation, composition or image bound enters the proof.

## Overlap review

For both remaining items F is a Function, a Relation with F(x,y) ∧ F(x,z) ⇒ y = z (FUNCT_1 lines 34–36 and 54). These are selection arguments only.

- [T71](../doc/design/first100/items-01-25.tsv#L1153) says that disjoint sets A and B have disjoint F-preimages (XBOOLE_0 154–156). Equivalently no object x has both an F-edge into A and one into B. This is the empty-intersection case of preimage intersection. The [prior comparison](https://github.com/aabaa/mizar-evo-base/blob/0d82903a376c94240a7d4e94b98809c341434107/foundation/src/preimage_intersection.miz#L25-L41) used a surjection. Viewing F on its domain into its actual range and intersecting A and B with that range leaves their preimages unchanged. The locked proof at 1933–1940 itself uses the intersection law.
- [T74](../doc/design/first100/items-01-25.tsv#L1156) says every y in the range of F has a singleton fiber iff F is injective. Its exact left side is ∀ y, (∃ u, F(u,y)) ⇒ ∃ x, ∀ z, (F(z,y) ⇔ z = x). The right side is ∀ u,v,y, F(u,y) ∧ F(v,y) ⇒ u = v. All are objects (FUNCT_1 156–157, 202–205, 784–786, 1831–1833 and TARSKI 32–34). In the [stopped Base #35 criterion](https://github.com/aabaa/mizar-evo-base/blob/27a52bf267a1e39c27699f2ee0de8b469fb886e3/foundation/transversal_restriction.md#L46-L68), taking B = S = dom F and C = rng F leaves F unchanged and makes coverage automatic. The final equivalence then gives exactly this singleton test. The isolated partial inverse pass gives no credit for that stopped criterion.

## Locked reference

*Functions and Their Basic Properties*, Czesław Byliński, © Association of Mizar Users.
Mizar 8.1.15 / MML 5.106.1517. The [lock](../provenance/mml-source.lock.json) matched
`~/dot-mml-source-locked.YY27LnXZ/archive.tar` (55,941,120 bytes, SHA-256 `2ca6aa03a8a19aa1d96e4d80c15e32b59bd789c9aff7b0ca9168834c468e8637`).
The [inner archive](../doc/design/first100/README.md#distribution-identity) `mizshare.tar.gz` matched `53873cb4336200642f1927f8c2bb4a5307ad015ea95e1940f89af639ef272622`.
Both [rank 14 members](../doc/design/first100/articles.tsv#L15) were read directly. Lines are inclusive. Byte offsets start at zero and exclude the end, counting the final LF.

| Member or span | Lines | Bytes [start, end) | SHA-256 |
| --- | --- | --- | --- |
| `./mml/funct_1.miz` | 1–3507 | [0, 81415) | `9a61e41d3f4b33e56a1f0195448bb9826f75552e0289cc2dee79dc766150c222` |
| T70 statement | 1905–1906 | [44803, 44834) | `19d6241fd1211a2ae96252161ea4bbb6e9eb6c38c7b8c28a0e5cc4ddb927a5c1` |
| T70 item | 1905–1929 | [44803, 45421) | `27bec0a7fc1a7eafbf5ed7ca0a4ad44b352c9df145d48e9127184bd58bb318a6` |
| T71 statement | 1931–1932 | [45422, 45503) | `6280590a6c546cea3a4b4e22e737c693154d246e0c88ae72de1e1fa9cf9cf4b4` |
| T71 item | 1931–1940 | [45422, 45654) | `f46c9fcc3c828b34ceb65f150d958bb5035970bc5cdb74e83aec65c31de06dd4` |
| T74 statement | 1974–1975 | [46384, 46462) | `c5e8cff36337b936d2a401ee484fb77728c7aedbdaaee5fb7284bfc567c015a2` |
| T74 item | 1974–2023 | [46384, 47623) | `7591049e4a7cf013f6ac1d51834c448dceb2656a5b49a41d420da9074ed08b57` |
| `./abstr/funct_1.abs` | 1–782 | [0, 17347) | `e93d23617ff57589741d06a839e2560287ed5623d594666635c36a629d54f865` |
| T70 abstract | 389–390 | [8996, 9042) | `8e2886fcf8c8fa0b57fc8c6dd9c22aad707bf2648dda5e8d3f5deb01e4f29a63` |
| T71 abstract | 392–393 | [9043, 9139) | `82d50177af6d9cfebd86b8ecff78f7da92ada73b749717de00fcdf21844f9576` |
| T74 abstract | 401–402 | [9274, 9361) | `05769cf43fda4efc243185e2565b345ccff0c588523cb64fc9cbb444f2e4ba29` |

## Isolated comparison evidence

The executable matched the [prior identity](eqrel_1_t46_t57.md#isolated-comparison-evidence) before and after, SHA-256 `d4f752059d3ae98b2dff32e336921e0898db7e2ed8a49cb0fcd8860c8b4df03d`, ELF build ID `70ab2d00e6d30c48ab3fd6327c20e947309faa63`. Its embedded checkout was clean at `b909a5faba5cb31877c17e0d6f6359db3972eb55`, tree `44340024bf08b11641e3910adcd7c2e1be615690`.
The [six shared files](https://github.com/aabaa/mizar-evo-base/blob/0d82903a376c94240a7d4e94b98809c341434107/foundation/bounded_preimage.md#sha-256) came from Base `0d82903a376c94240a7d4e94b98809c341434107`, tree `e7025b77e00f58b2ef6fadc59d114b0d04b82f99`. The only import was `base.relations`. No prior theorem module, stopped input or proof trace ran.

Each fresh `runs/T70/{01,02}/mml` held one new source, empty Rust library and the unchanged MML template. The existing runner used CPU 6, a clean environment with private home, Cargo home, target and temporary directories, offline Cargo, one build job, single-thread settings and hidden GPUs. Fixed and run input hashes matched before and after each invocation. The archive retains both expanded commands including the environment.

```sh
/usr/bin/time -v -o ../usage /usr/bin/taskset -c 6 /usr/bin/timeout --signal=KILL 59s \
  /usr/bin/prlimit --core=0:0 --cpu=55:55 --as=2147483648:2147483648 -- \
  /data/project/run-targets/dot-252-b909a5fa.epQhLnvA/debug/cargo-mizar \
  mizar verify --locked --offline --message-format json >../stdout 2>../stderr
```

| Run | Exit | Wall s | Source SHA-256 | Stdout SHA-256 |
| --- | ---: | ---: | --- | --- |
| 01 | 1 | 0.16 | `bdc6ddf0ce3bfbf41e09cb9401872f4a5c62a18e2ae385e6cb2a6057b8cf2383` | `91d22729a291d0d0045058aacc17cd893318d62accad3e21c2c3ea2ccdbe8704` |
| 02 | 0 | 0.19 | `c0eb78c93f9bbaf2ec48bbd29a8a21ea63df05c6351430e986f465060eac2370` | `afc48738041d7bd38fbf66dbd3df24abc25ff6da99d6cf67048abfedf5dc97d7` |

One failure and one pass. Each produced one JSON line (190 and 94 bytes respectively) and empty stderr (SHA-256 `e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855`).
Run 01 reported `subset.source.unsupported_or_inconsistent` without a step location. Run 02 grouped the relation guard in a private predicate, proved the law using the abbreviations and made both existential eliminations explicit. The public statement from `theorem` through the LF before `proof` was byte-identical (SHA-256 `82934ebbcc7cb6d8b5145cffd2153329b736e11308d9417c36a707a1cab3e031`).

Local handoff `/tmp/mml-funct1.n8tQUsMW/raw.tar.gz` (SHA-256 `748e261b0595f300cebc51f243cd7c323f2131656b8bc27c7bdd264925e9c352`) preserves both packages, statements, identity and source checks, commands, exits, streams and resource logs.
