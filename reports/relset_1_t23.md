# RELSET_1 T23 · Recovering both projections by image and preimage

29 December 2026 JST · MML parent `0af62d389a03bce85196b119965734b2fc95e97a`, tree `71916354627bb9f4a43d74cb8f45e2d40f0a606a`

**Comparison only.** [NestedImageProjections](../mathematics/set_theory/relations/nested_image_projections.miz#L47-L56) passed on the first attempt. One original theorem, one isolated invocation. The package result supplies no declaration admission, independent certificate or obligation count. The [official pin and accounting](../doc/design/first100.md#x-order-receipt) remain unchanged. No formal, item, article, G2, qualification or Stage2 credit.

## Exact statement

For arbitrary sets X and Y and a relation R ⊆ X × Y, [T23](../doc/design/first100/items-01-25.tsv#L1571) asserts both equalities

    R[R⁻¹[Y]] = rng R     and     R⁻¹[R[X]] = dom R.

The reserves are at RELSET_1 lines 30 and 67 (abstract 26 and 47). The mode at 37–38 (abstract 33–34) gives the sole hypothesis. Write R(x,y) for ⟨x,y⟩ ∈ R. All coordinates range over objects. By [image](../doc/design/first100/items-01-25.tsv#L946) and [preimage](../doc/design/first100/items-01-25.tsv#L968) membership (RELAT_1 1731–1733 and 2104–2106), the two equalities expand by extensionality to

    ∀ y, (∃ x, R(x,y) ∧ (∃ v ∈ Y, R(x,v))) ⇔ (∃ x, R(x,y)).
    ∀ x, (∃ y, R(x,y) ∧ (∃ u ∈ X, R(u,y))) ⇔ (∃ y, R(x,y)).

[RELSET_1 516–527](../doc/design/first100/items-01-25.tsv#L1568-L1569) refines the result types. [XTUPLE_0 D12–13](../doc/design/first100/items-01-25.tsv#L332-L333) and RELAT_1 216, 223 give the two right sides. No intermediate set, membership law or projection is supplied.

In both forward implications the outer edge suffices. Conversely, [product membership](../doc/design/first100/items-01-25.tsv#L516) places each edge's two coordinates in the respective carriers. For the [range](../mathematics/set_theory/relations/nested_image_projections.miz#L64-L110), take v = y. For the [domain](../mathematics/set_theory/relations/nested_image_projections.miz#L112-L157), take u = x. Each proof reuses the edge without requiring uniqueness. The internal test t ∈ {t,t} holds for every object by unordered pair membership.

If either carrier is empty, R is empty and both equalities hold. With X = {a,b}, Y = {c,d,e} and only the edges (a,c) and (a,d), the two nested operations recover {c,d} and {a}. This allows a multivalued row, an unused source and an unused target all at once.

## Independence

The original proof uses [T22](../doc/design/first100/items-01-25.tsv#L1570) followed by [RELAT_1 T113](../doc/design/first100/items-01-25.tsv#L950) and [T134](../doc/design/first100/items-01-25.tsv#L972). The comparison derives both nested tests directly from the product bound. It imports only the Base definitions in `base.relations` and `base.subset`.

The local review covered 221 distinct headers, including matches for all 174 rows of the previous two header indexes, and checked earlier stop reports. [T16](relset_1_t16.md) requires the source diagonal. [Base bounded preimage](https://github.com/aabaa/mizar-evo-base/blob/5686bd5733c05520f8a81a61c43126ba437923dc/foundation/bounded_preimage.md) constructs a single cut or uses a supplied composite. The [surjection comparisons](https://github.com/aabaa/mizar-evo-base/blob/5686bd5733c05520f8a81a61c43126ba437923dc/foundation/image_preimage.md) concern target subsets of onto functions. T23 recovers the actual projections of one arbitrary bounded relation. It has neither the two functions nor the restricted paths of [FUNCT_1 T99/T100](funct_1_composite_restrictions.md).

FUNCT_2 T95 was excluded before testing because its reverse direction overlaps the stopped [EQREL_1 T46](eqrel_1_t46_t57.md#t46--image-bound). No earlier input was run.

## Locked source

*Relations Defined on Sets*, Edmund Woronowicz, © Association of Mizar Users. Mizar 8.1.15 / MML 5.106.1517. The [locked archive](../provenance/mml-source.lock.json) matched `~/dot-mml-source-locked.YY27LnXZ/archive.tar` (55,941,120 bytes, SHA-256 `2ca6aa03a8a19aa1d96e4d80c15e32b59bd789c9aff7b0ca9168834c468e8637`). The [inner archive](../doc/design/first100/README.md#distribution-identity) matched `53873cb4336200642f1927f8c2bb4a5307ad015ea95e1940f89af639ef272622`, as did the first 100 names in order and both [rank 19](../doc/design/first100/articles.tsv#L20) digests. The formula matched the numbered abstract after removing layout and the final semicolon. Lines are inclusive. Zero-based byte intervals include the last LF and exclude the end offset.

| Member or span | Lines | Bytes | SHA-256 |
| --- | --- | --- | --- |
| `./mml/relset_1.miz` | 1–897 | [0, 21139) | `b6529a2cffeed585b3304e92b18d5dd5f310743a50043503e8a1a32afc6f7ce0` |
| T23 statement | 569–570 | [13104, 13150) | `7b682e33308f917e1653550bfa7150dca702d2b25d40fd108c22a8763be0561f` |
| T23 item | 569–574 | [13104, 13234) | `4ed18e9ef7abbd980f70b51cc0729e0c8c9bd49bfca15c272bac3898758070d9` |
| `./abstr/relset_1.abs` | 1–323 | [0, 7451) | `210cd39836141a24321e19a8832bb64885f3816cc7353a4193e65633be42bd30` |
| T23 abstract | 201–202 | [4357, 4419) | `551fac7cfefd3a9bb010c40dcc3436194e9adff0aef02422779d4a0ce337e49c` |

## Isolated comparison evidence

The [comparator identity](funct_1_composite_restrictions.md#isolated-comparison-evidence) matched before and after. SHA-256 `d4f752059d3ae98b2dff32e336921e0898db7e2ed8a49cb0fcd8860c8b4df03d`, ELF build ID `70ab2d00e6d30c48ab3fd6327c20e947309faa63`. The embedded checkout was clean at `b909a5faba5cb31877c17e0d6f6359db3972eb55`, tree `44340024bf08b11641e3910adcd7c2e1be615690`. The six Base files matched `5686bd5733c05520f8a81a61c43126ba437923dc`, tree `2efb9aec6e7c586a2942cc281c17ce5b57fa93f6`.

The runner used a fresh package with the fixed manifest and lock, empty src/lib.rs and this single source. From `$r/mml` with `r=/tmp/ev-funct2.t6r7aooH/runs/T23/01` it ran

```sh
/usr/bin/env -i HOME="$r/home" CARGO_HOME="$r/cargo" CARGO_TARGET_DIR="$r/target" TMPDIR="$r/tmp" \
  PATH=/home/nakasho/.rustup/toolchains/stable-x86_64-unknown-linux-gnu/bin:/usr/bin:/bin \
  LC_ALL=C CARGO_NET_OFFLINE=true CARGO_BUILD_JOBS=1 CARGO_PROFILE_DEV_DEBUG=0 \
  CARGO_PROFILE_TEST_DEBUG=0 CARGO_INCREMENTAL=0 RAYON_NUM_THREADS=1 RUST_TEST_THREADS=1 \
  OMP_NUM_THREADS=1 OPENBLAS_NUM_THREADS=1 CUDA_VISIBLE_DEVICES= ROCR_VISIBLE_DEVICES= HIP_VISIBLE_DEVICES= \
  /usr/bin/time -v -o ../usage /usr/bin/taskset -c 7 /usr/bin/timeout --signal=KILL 59s \
  /usr/bin/prlimit --core=0:0 --cpu=55:55 --as=2147483648:2147483648 -- \
  /data/project/run-targets/dot-252-b909a5fa.epQhLnvA/debug/cargo-mizar \
  mizar verify --locked --offline --message-format json >../stdout 2>../stderr
```

Exit 0, one JSON record with `success: true`, 0.24 s wall, 0.18 s user, 0.05 s system and 35,448 KiB peak RSS. Fixed files and package inputs matched before and after. The library file is identical to the isolated input.

| Evidence | SHA-256 |
| --- | --- |
| Native statement through LF before proof | `30e89be9870bc37a16fabfd4dbe75408a87a778d4bf37c0bfb60356bdf63dbfb` |
| Native file | `6fb258a930b2c152fa86aab334f7f116e0fd92004e54b377814d81ea3143b7c9` |
| stdout (94 bytes) | `afc48738041d7bd38fbf66dbd3df24abc25ff6da99d6cf67048abfedf5dc97d7` |
| stderr (empty) | `e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855` |

Local handoff `/tmp/ev-funct2.t6r7aooH/raw.tar.gz` (SHA-256 `eba64c93d72d8ec12e49926b4ec38cc387d06bf855cc0753dad1f0f8326a6a8b`) preserves the isolated package, pristine statement, expanded command, streams, exit, timing, fixed inputs, identity checks, reviewed headers and span hashes. The original reference excerpts are separately labeled under `reference-GPL` outside the library.
