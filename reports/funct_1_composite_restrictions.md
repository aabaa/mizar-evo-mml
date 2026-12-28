# FUNCT_1 · Restricting a composite of partial functions

29 December 2026 JST · MML parent `61f64fe6a1f6da5d346b80113039b16e1b09959f`, tree `2e167587df80292fb2c1157c52519b1885188285`

**Comparison only.** T99 and T100 each passed on the first attempt. T101 and T29 stopped. Four original statements, seven isolated invocations, two successes and five failures. Only the two passing inputs enter the library.

The CLI reports package success. It supplies no independent certificate, declaration admission or obligation count. The [official pin and counting rules](../doc/design/first100.md#x-order-receipt) stand. No item, article, G2, qualification or Stage2 credit.

## Exact correspondence

Write F(x,y) for membership of the [ordered pair](https://github.com/aabaa/mizar-evo-base/blob/5686bd5733c05520f8a81a61c43126ba437923dc/foundation/src/relations.miz#L9-L18) in F. Every coordinate ranges over objects. X and Y are arbitrary sets. Both F and G have exactly the two conditions for a Function in [FUNCT_1 D1](../doc/design/first100/items-01-25.tsv#L1057) and [RELAT_1 D1](../doc/design/first100/items-01-25.tsv#L798).

- Every member of the graph is an ordered pair of objects.
- Outputs with the same input agree.

See FUNCT_1 lines 30, 34–36, 54, 76–77 (abstract 26, 30–33, 45, 53–54) and RELAT_1 lines 30, 34–36, 45. Neither graph needs a specified domain or codomain. The proofs use no totality, nonemptiness, supplied composite or construction hypothesis.

[RELAT_1 D8 and A204](../doc/design/first100/items-01-25.tsv#L835-L836) and [FUNCT_1 A119](../doc/design/first100/items-01-25.tsv#L1077) (lines 504–506, 535 and 445 respectively) make G ∘ F follow F first. Put P(x,z) = ∃ y (F(x,y) ∧ G(y,z)). [Restriction](../doc/design/first100/items-01-25.tsv#L884) tests the source coordinate. [Image](../doc/design/first100/items-01-25.tsv#L946) and [preimage](../doc/design/first100/items-01-25.tsv#L968) test for incoming and outgoing edges respectively. These are the same operations after the function refinements at FUNCT_1 1582–1586 and 1831–1833 by [T1](../doc/design/first100/items-01-25.tsv#L1065). As both sides of each equality are relations, equivalence on every pair is necessary and sufficient by extensionality. Private predicates abbreviate the tests within each isolated proof.

### [T99](../doc/design/first100/items-01-25.tsv#L1198) · Restrict the second function to the image

**(G | F[X]) ∘ (F | X) = (G ∘ F) | X.** The [comparison](../mathematics/set_theory/functions/composite_image_restriction.miz#L34-L45) checks

    ∃ y (x ∈ X ∧ F(x,y) ∧ (∃ u ∈ X, F(u,y)) ∧ G(y,z))
      ⇔ x ∈ X ∧ P(x,z).

[Forward](../mathematics/set_theory/functions/composite_image_restriction.miz#L55-L78), discard the image witness and keep the two edges. [In reverse](../mathematics/set_theory/functions/composite_image_restriction.miz#L80-L111), take u = x. The internal test y ∈ {y,y} holds for every object by unordered pair membership. It imposes no bound. This proof needs no uniqueness step.

### [T100](../doc/design/first100/items-01-25.tsv#L1199) · Pull an arbitrary intermediate restriction back to the source

**(G | Y) ∘ (F | X) = (G ∘ F) | (X ∩ F⁻¹[Y]).** Y denotes the original X1. By [XBOOLE_0 D4](../doc/design/first100/items-01-25.tsv#L21), the [comparison](../mathematics/set_theory/functions/composite_preimage_restriction.miz#L34-L46) checks

    ∃ y ∈ Y (x ∈ X ∧ F(x,y) ∧ G(y,z))
      ⇔ (x ∈ X ∧ (∃ t ∈ Y, F(x,t))) ∧ P(x,z).

[Forward](../mathematics/set_theory/functions/composite_preimage_restriction.miz#L56-L80), use y for both witnesses. [In reverse](../mathematics/set_theory/functions/composite_preimage_restriction.miz#L82-L115), single-valuedness at x identifies the preimage witness t with the middle of the path. The G-edge therefore starts in Y.

T99 is related to T100 by choosing Y = F[X] and observing that every path starting in X already reaches that image. The two original statements have different scope. For example, allow a multivalued row F(a,b), F(a,c) with b ≠ c and take G with only G(c,d). For X = {a}, Y = {b}, the right side of T100 holds at (a,d) and the left fails. T99 still holds because c belongs to F[X]. Both comparisons keep the original Function guards. Empty X or a missing first or second edge creates no path on either side.

## Prior results and selection

The review compared local MML and Base theorem headers, earlier reports and stopped statements. [T70](funct_1_t70.md) filters a single relation's preimage. [FUNCT_2 T34](funct_2_t32_t34.md) preserves a point value. [EQREL_1 T57](eqrel_1_t46_t57.md) gives a fiber inclusion. [RELSET_1 T16](relset_1_t16.md) assumes diagonal inclusion. None identifies both endpoints after restricting **two** factors. No diagonal variant, generic unit law, restriction totality, disjointness, singleton criterion or prior input was tested.

Base's [composite image and path uniqueness](https://github.com/aabaa/mizar-evo-base/blob/5686bd5733c05520f8a81a61c43126ba437923dc/foundation/composite_paths.md) and [composite preimage](https://github.com/aabaa/mizar-evo-base/blob/5686bd5733c05520f8a81a61c43126ba437923dc/foundation/bounded_preimage.md) use total maps and a supplied graph. These proofs expand the two edges directly and retain the starting point and endpoint. No earlier proof or stopped construction ran.

## Stopped comparisons

- [T101](../doc/design/first100/items-01-25.tsv#L1200) asks whether X ⊆ dom(G ∘ F) iff X ⊆ dom F and F[X] ⊆ dom G. The left test is ∀ x ∈ X, ∃ y (F(x,y) ∧ ∃ z G(y,z)). A path supplies the first edge. Uniqueness in F makes every image witness extend. Conversely a first edge reaches F[X] and hence extends. Run 01 returned `subset.source.unsupported_or_inconsistent`. Run 02 grouped the two conditions privately and separated the domain and image arguments. Run 03 made the first-edge witness and image elimination explicit. Both corrections returned `kernel.theorem.unproved`.
- [T29](../doc/design/first100/items-01-25.tsv#L1100) assumes rng(G ∘ F) = rng G and [injectivity of G](../doc/design/first100/items-01-25.tsv#L1094) and concludes dom G ⊆ rng F. This reverses [RELAT_1 T28](../doc/design/first100/items-01-25.tsv#L840) under injectivity. For each z the range equality reads (∃ t ∈ rng F, G(t,z)) ⇔ z ∈ rng G. For every G(y,z), injectivity gives y = t and hence y ∈ rng F. This edge-wise conclusion is exactly domain inclusion by [XTUPLE_0 D12–13](../doc/design/first100/items-01-25.tsv#L332-L333). Both runs returned `kernel.theorem.unproved`. The correction named the intermediate test and isolated uniqueness at z.

Neither diagnostic identified a step. Each recurrence ended that branch. The headers from `theorem` to the LF before `proof` were byte-identical across attempts for each item.

## Locked reference

*Functions and Their Basic Properties*, Czesław Byliński, © Association of Mizar Users. Mizar 8.1.15 / MML 5.106.1517. The [lock](../provenance/mml-source.lock.json) matched `~/dot-mml-source-locked.YY27LnXZ/archive.tar` (55,941,120 bytes, SHA-256 `2ca6aa03a8a19aa1d96e4d80c15e32b59bd789c9aff7b0ca9168834c468e8637`). The [inner archive](../doc/design/first100/README.md#distribution-identity) matched `53873cb4336200642f1927f8c2bb4a5307ad015ea95e1940f89af639ef272622`. The first 100 names matched in order, as did the source and abstract hashes at ranks 14, 19 and 23.

Both [rank 14 members](../doc/design/first100/articles.tsv#L15) matched. Each original formula agreed with its numbered abstract after ignoring layout and the final semicolon. Lines are inclusive. Byte offsets are zero-based and end-exclusive, including the final LF.

| Member or item | Lines | Bytes | SHA-256 |
| --- | --- | --- | --- |
| `./mml/funct_1.miz` | 1–3507 | [0, 81415) | `9a61e41d3f4b33e56a1f0195448bb9826f75552e0289cc2dee79dc766150c222` |
| `./abstr/funct_1.abs` | 1–782 | [0, 17347) | `e93d23617ff57589741d06a839e2560287ed5623d594666635c36a629d54f865` |
| T99 statement | 2773–2774 | [63945, 64011) | `57b35c82e0aba3b47544b4695c5ce5d3db429c473f0762b67affeb51ae384942` |
| T99 item | 2773–2840 | [63945, 65787) | `95e4110cfd9b703a194acbc4f340f859bc762c1a6083e0ce6d3ad18c62484ef1` |
| T99 abstract | 604–605 | [13280, 13361) | `708e4ed600005a8a822322ab93b1c6558985126c6b31ebd608bb28e0111c2741` |
| T100 statement | 2842–2843 | [65788, 65865) | `a2a53a8c9b5b7d98eeff8c6c9d4102eed69f675c359a70ed404209672d41e6a9` |
| T100 item | 2842–2923 | [65788, 68085) | `1681732715cab504d09143428cab22d2d90a5fe85077289b46ad5684a81acc49` |
| T100 abstract | 607–608 | [13362, 13455) | `854535a563f4f3fff753b03470528499b7e4cefe8ca06a5d57e5a0f380ebdc7c` |
| T101 statement | 2925–2926 | [68086, 68170) | `cab30280d5c927957ebfd05e54da311e1d92d7748660498f43eccda22ba85ba0` |
| T101 item | 2925–2948 | [68086, 68690) | `cca69d2a81021279273ed65096476baf201f7eab61556dc6f7bc42d384432554` |
| T101 abstract | 610–611 | [13456, 13556) | `358885dd3a49096bc12e333604c2f00b11a662841c8613e7ae9c26a0ba2b6d75` |
| T29 statement | 941–942 | [22418, 22486) | `a7a558064b78bfa9da27db4206b36065fdd87113b159d5bd91a96f6c2f0c208e` |
| T29 item | 941–959 | [22418, 22862) | `84ec4e2466caab01bdf285636c62442d5834f2d30465effca3082ae555a55bbf` |
| T29 abstract | 202–203 | [4900, 4983) | `47d0f69536c28b5e8ee98013437abe54aa430a9b0e52b7c9aa7fd1948379d2e0` |

## Isolated comparison evidence

Before and after the runs, the [recorded comparator identity](relset_1_t16.md#isolated-comparison-evidence) matched SHA-256 `d4f752059d3ae98b2dff32e336921e0898db7e2ed8a49cb0fcd8860c8b4df03d`, ELF build ID `70ab2d00e6d30c48ab3fd6327c20e947309faa63`. The embedded checkout was clean at `b909a5faba5cb31877c17e0d6f6359db3972eb55`, tree `44340024bf08b11641e3910adcd7c2e1be615690`. The six fixed Base files matched `5686bd5733c05520f8a81a61c43126ba437923dc`, tree `2efb9aec6e7c586a2942cc281c17ce5b57fa93f6`. The only import was `base.relations`.

The existing runner used CPU 9 and a private home, Cargo home, target and temporary directory for each row. With r set to `/tmp/ev-mml.QWr55IEJ/runs/<row>`, the command ran from `$r/mml` with the fixed manifest and lock, empty src/lib.rs and a single new source. Fixed and per-run inputs matched before and after. No build or combined verification was run.

```sh
/usr/bin/env -i HOME="$r/home" CARGO_HOME="$r/cargo" CARGO_TARGET_DIR="$r/target" TMPDIR="$r/tmp" \
  PATH=/home/nakasho/.rustup/toolchains/stable-x86_64-unknown-linux-gnu/bin:/usr/bin:/bin \
  LC_ALL=C CARGO_NET_OFFLINE=true CARGO_BUILD_JOBS=1 CARGO_PROFILE_DEV_DEBUG=0 \
  CARGO_PROFILE_TEST_DEBUG=0 CARGO_INCREMENTAL=0 RAYON_NUM_THREADS=1 RUST_TEST_THREADS=1 \
  OMP_NUM_THREADS=1 OPENBLAS_NUM_THREADS=1 CUDA_VISIBLE_DEVICES= ROCR_VISIBLE_DEVICES= HIP_VISIBLE_DEVICES= \
  /usr/bin/time -v -o ../usage /usr/bin/taskset -c 9 /usr/bin/timeout --signal=KILL 59s \
  /usr/bin/prlimit --core=0:0 --cpu=55:55 --as=2147483648:2147483648 -- \
  /data/project/run-targets/dot-252-b909a5fa.epQhLnvA/debug/cargo-mizar \
  mizar verify --locked --offline --message-format json >../stdout 2>../stderr
```

| Run | Exit | Wall s | Stdout bytes | Source SHA-256 | Stdout SHA-256 |
| --- | ---: | ---: | ---: | --- | --- |
| T100/01 | 0 | 0.22 | 94 | `93489566e5da56e97c48e16472a8207908851d76d9f4f68a02f380a815622646` | `afc48738041d7bd38fbf66dbd3df24abc25ff6da99d6cf67048abfedf5dc97d7` |
| T101/01 | 1 | 0.23 | 202 | `bd1a6578e757e4ab3d89aacb6f8f890532b18a9c7ab76d55613c698ea8c2159b` | `e6f2bcde478d7062438059ac8b2100361daed1b2867bb7bda8060a946d3f8580` |
| T101/02 | 1 | 0.23 | 184 | `f03d1e08398f4c5852c9b8f1ab02f65072af1acd2e6041a36e8fe9b87bae30c2` | `d0eeaad509ba07d97db9584be570816aa3812492e5d1a70a1831ebc58ad19642` |
| T101/03 | 1 | 0.25 | 184 | `08913c0fd4dabef3794140b9d69a3c95daf37e1edcfbafdcb9bbbe2911f52a23` | `d0eeaad509ba07d97db9584be570816aa3812492e5d1a70a1831ebc58ad19642` |
| T99/01 | 0 | 0.22 | 94 | `82d9196101e0e96c732d81b1992c60de868ec46c64650bd1cec645348742ad01` | `afc48738041d7bd38fbf66dbd3df24abc25ff6da99d6cf67048abfedf5dc97d7` |
| T29/01 | 1 | 0.19 | 184 | `1717613586aedf3d0199ee61e73ff4439ecdfa676d8b78de2bc06bc30ec4299e` | `9e2da77e1bf02f3b3e27cb5a1083a7a1ad2805de1368a50156496e3bc6febc57` |
| T29/02 | 1 | 0.18 | 184 | `db322386216c8a1208a3f97dff8748f7da1fae77c8ee4c82b5caaf873a1fe31a` | `9e2da77e1bf02f3b3e27cb5a1083a7a1ad2805de1368a50156496e3bc6febc57` |

Each stdout contained one JSON record. All stderr streams were empty (SHA-256 `e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855`). The two library files match their successful inputs byte for byte.

The local handoff `/tmp/ev-mml.QWr55IEJ/raw.tar.gz` (SHA-256 `f26a391c91d87ce966014f20c17113875ea1a5f62f771ff3ad178843597e74be`) preserves all seven packages including initial failures, expanded commands, exits, timings, streams, statement hashes, fixed inputs, reviewed headers, locked span hashes and identity checks.
