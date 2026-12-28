# Singleton and pair intersections · 28 December 2026

[MML #3](https://github.com/aabaa/mizar-evo-mml/issues/3) · [Rank 9](../doc/design/first100/articles.tsv) · [Item inventory](../doc/design/first100/items-01-25.tsv)

**Comparison** — Two of four native entries passed individually. T45 and T55 remain open. Only the two passing files enter the mathematics directory.

**Formal acceptance** — None claimed. The CLI returned one package result per invocation, without independent theorem evidence or obligation counts. Base declaration admission, general intersection existence and independent validation remain open. The [official pin and accounting](../doc/design/first100.md#x-order-receipt) are unchanged. No article or G2 credit.

## Correspondence

Mizar 8.1.15 / MML 5.106.1517, `./mml/zfmisc_1.miz`, 57,358 bytes. The local member, source map and rank-9 inventory agree on SHA-256 `e43fd7c6d607240fd9abd952e2c64b9fec268c8fe7d3bcff7618e4ae7e1009c9`. The dispatch abbreviated the ending as `00c9`. The actual ending is `09c9`. All four supplied span hashes match the original bytes, including final LF.

Write S(x) for `unordered_pair(x,x)`, P(x,y) for `unordered_pair(x,y)` and ∩ for `set_intersection` in the displayed order. The endpoints and membership tests range over arbitrary objects. X and Z range over all sets.

| Original | Statement | Original span SHA-256 |
| --- | --- | --- |
| T45 · 721–722 | X ∩ S(x) = S(x) ⇒ x ∈ X | `c25e7776d9ed7433f36f941179f1c01a8253327c8ebb9343e4d0fb865fc49f67` |
| [T46 · 724–725](../mathematics/set_theory/pairs/intersection_fixes_singleton.miz) | x ∈ X ⇒ X ∩ S(x) = S(x) | `ab2982aaee61ede240b3d9cdf6ef049f0a4f4545eda4b56f382c792442689777` |
| [T47 · 727–728](../mathematics/set_theory/pairs/intersection_fixes_pair.miz) | x ∈ Z ∧ y ∈ Z ⇒ P(x,y) ∩ Z = P(x,y) | `c8503d0213113a907f850a70f741ee850fe7a26c24242d892d20bda4b66b2201` |
| T55 · 782–789 | P(x,y) ∩ X = P(x,y) ⇒ x ∈ X | `baebab6dd6baf4126eb497f2a80e859f38e8c55eba0f55e01fa95b89a5126e10` |

For T46 and T47, `UnorderedPairDef` limits each member to an endpoint. In T46 both alternatives are the same. In T47 either choice lies in Z, even if x = y. Thus the extra membership test in `SetIntersectionDef` preserves exactly the original members. Each proof takes the singleton or pair itself as the witness for `MemberAgreementDef` and applies `SetExtensionality`. No new constructor, existence premise or distinctness condition is needed.

For T45 and T55, x belongs to the right side by the pair law. Equality puts x in the intersection, whose X component gives x ∈ X. This is a mathematical argument only. T55 asks for the first endpoint alone. The earlier T12, T13 and T124 concern different items. No earlier MML theorem was used or run as a target.

## Isolated comparisons

Each fresh package contained the matching Cargo template, an empty `src/lib.rs` and one new `.miz` entry. Its only package dependency was the unpacked `../../../../base/foundation`. The following command ran once per row in `runs/<item>/<attempt>/mml`.

```sh
/usr/bin/timeout --signal=TERM --kill-after=1s 59s <fixed-comparator>/cargo-mizar mizar verify --locked --offline --message-format json
```

Each process inherited affinity to CPU 6, 55 CPU seconds, 2,147,483,648 bytes of address space and zero core size. The wall deadline was 59 seconds with one second of kill grace. Each invocation had private home, Cargo home, target and temporary directories, offline Cargo, one build job, single-thread settings and no visible GPUs. The stable toolchain bin directory preceded `/usr/bin:/bin`. The prior receipts recorded CPU 4 and used the host home. Input and tool hashes matched before and after every invocation.

| Item / attempt | Exit | Wall ms | Entry SHA-256 | Stdout |
| --- | ---: | ---: | --- | --- |
| T45 / 01 | 1 | 147 | `89a30d49673d6d74b700baab6e32d12605dd9b8eb8a251c8a9f433e632556e78` | A |
| T45 / 02 | 1 | 145 | `00cda3ecc47841fc2cfad554345659e7805fd0bdca1aa447305c37da9f5819fe` | A |
| T46 / 01 | 0 | 218 | `a07b5b137f6c618f02f6a953b638bb99ffc87b65fbefd2da2323d96d0bc2ee1b` | B |
| T47 / 01 | 0 | 218 | `76ada1c6e20a1837c038948cf579a2e7a08ce7ee195ce684763730c6e1d03307` | B |
| T55 / 01 | 1 | 166 | `f6a423a244632a71b8a330c5f73e1e733ce18b77a7d674bfcab119d9111cd028` | C |
| T55 / 02 | 1 | 146 | `2edbb3ba301d5015c995e71a71cd20654f77d5a66fbef01f6a73bda6008d67e2` | C |

Six invocations, two successes and four failures. T45's correction parenthesized the two local membership claims. T55's correction replaced the membership-agreement step with an explicit implication and the intersection test at the first endpoint. Each branch stopped when its diagnostic recurred. The diagnostic does not identify a failing substep. Neither successful input was rerun.

| Stream | SHA-256 |
| --- | --- |
| A | `6aae41623362c2da287c232943cf7e7148fb996ed07bb7583288ab489bcf8afd` |
| B | `afc48738041d7bd38fbf66dbd3df24abc25ff6da99d6cf67048abfedf5dc97d7` |
| C | `bcb7f2c28978c54d491d79efd1d195d733dddfaa549d277a50fedaa3ff37f081` |
| All stderr, empty | `e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855` |

Raw stdout A, B and C in order, each with one LF.

```jsonl
{"command":"verify","error":"mml src/singleton_intersection_member.miz: singleton_intersection_member: subset.source.unsupported_or_inconsistent","kind":"command_finished","schema_version":1,"success":false}
{"command":"verify","error":null,"kind":"command_finished","schema_version":1,"success":true}
{"command":"verify","error":"mml src/pair_intersection_member.miz: pair_intersection_member: subset.source.unsupported_or_inconsistent","kind":"command_finished","schema_version":1,"success":false}
```

## Dependency and host identities

The tar commit header gives Base `b5dee0fafb3221b764b87b51ffab189a02089a6b`. Reconstructing the Git tree from the archive gave `f963de44cdb4fcb04ee10a0bb9c1b4e038c60844`. All 53 files and both template files matched the before and after maps in both transferred receipts. The comparator matches the executable those receipts associate with processor `b909a5faba5cb31877c17e0d6f6359db3972eb55`. No rebuild or pin change was made.

| Transferred input or Base module | SHA-256 |
| --- | --- |
| base.tar | `62ff635031474eed55063983ef5ccc81f429cdab9f7b31c16f255d6042fca722` |
| 02/receipt.json | `f5340028f9f89eb30018ce31e974a813e7223449ea001b95f43ce16dd21b08ac` |
| 03/receipt.json | `440bb89b2a6fd8afb315b84fb6fcc457c8e7c5bac8d058eaf491d122c4b53c5c` |
| template/Cargo.toml | `76bde9395cf6382c926096f60e67dcfb98be5f2302eee4de175aab8fef737ddd` |
| template/Cargo.lock | `8c364e27a6850850d477ab4608f2898ef7c2cba9c4b2c0869457c91fddd401cb` |
| relations.miz | `2ccec4aa046dedb0b3b47b67d0a38837c4a8694687466b7fef136a72fc0031ae` |
| membership_agreement.miz | `5d7e34c1f0430c7a1e6bc6565604c81e05b3328688aaecc215cf75bbc4fa75ae` |
| extensionality.miz | `8aecc64ad63e858b226307e08339589f08cf88bb82f0d12ef3d57d867e3f85b5` |
| sets.miz (identity check only) | `2fab45bc2403c6dfc48da6c52bfb7ce47aa1d36813732239a7ac009f2b101d22` |

| Tool | Host SHA-256 | Prior receipts SHA-256 |
| --- | --- | --- |
| cargo-mizar | `d4f752059d3ae98b2dff32e336921e0898db7e2ed8a49cb0fcd8860c8b4df03d` | Same |
| rustup (inventory only) | `b1c8cb14e30889e7e2999e6b69e62d9e9b9ffc0f4df8180564d306d9680e6c55` | Same |
| cargo | `a670e02cfa39ac2e53f77a2d911ca1fc9e2c479b0603ec956625be1daf24e3af` | `f5feea24962b670205ff7e8d9d465e4a2444f8e5b741beb063d3060d09c40f7f` |
| rustc | `b53b780f77f952062f8ca8a3b70aef2390b1e45ad91939be94afdc9543026853` | `4b5fa0c9e8728ad557ac46724cfeee63b8e5849dd3c3e93f9f21ff32967730df` |
| Python 3.12 (prior 3.14) | `665275d9e92ca17f6d04903b20c235ff1071d121c0a920ce1e08b6f234c7091a` | `52e0a13e60a981d8c4b6478be2ba5176f69da07948a056bf49cf6f077e30cb41` |
| timeout | `12690a043dfd555a6c14ccc1564f5649c18f1762c0d6ff66729948130898ec52` | `5f38b5ed469e7b3c11ab75230de360651268d983260b5c9cea36f81a5a8ed842` |

The local handoff archive `raw.tar.gz` contains all six staged packages, receipts, exit records, raw streams and scratch scripts. SHA-256 `ad9f2d62400bd25df70c14250e1f6f7e57e03b7bc670001fd2b30d75d13a83a9`.
