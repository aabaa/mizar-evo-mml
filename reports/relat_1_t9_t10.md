# Finite graph projections · RELAT_1 T9 and T10

28 December 2026 JST · Base #30 / MML #33 comparison · MML parent `c9f367d74deadde007e6aa39a5691eeeab58b0e9`

**Comparison.** [SingleEdgeDomain](../mathematics/set_theory/relations/single_edge_domain.miz) passed for the domain part of T9. T9 range and both parts of T10 stopped. Neither original conjunction is complete.

**Formal acceptance.** None claimed. The comparator reported package results only, with no individual certificates or obligation counts. General domain construction and Base declaration admission remain open. The [official pin and coverage rules](../doc/design/first100.md#x-order-receipt) are unchanged. No article, G2 or qualification credit.

## Exact correspondence

Write P(s,t) for `unordered_pair(s,t)`, S(s) for P(s,s) and ⟨s,t⟩ for `ordered_pair(s,t)`. All endpoints and tested coordinates are arbitrary objects. The constructors return sets, so edges can themselves be elements. For each graph the domain claim requires `domain_law(R,C)` and, for every set D, `domain_law(R,D)` ⇒ D = C. The range claim requires the displayed equality.

| [Item](../doc/design/first100/items-01-25.tsv#L817-L818) | Graph R | Domain witness C and uniqueness | Range equality |
| --- | --- | --- | --- |
| T9 | S(⟨x,y⟩) | S(x) · passed | graph_range(R) = S(y) · open |
| T10 | P(⟨a,b⟩,⟨x,y⟩) | P(a,x) · open | graph_range(R) = P(b,y) · open |

`DomainLawDef` tests u ∈ C iff some v has ⟨u,v⟩ ∈ R. In T9, membership of that edge means u = x and v = y. Thus y supplies a partner for x, and every first coordinate equals x. The native proof takes P(x,x) explicitly, unfolds the pair definitions and the law, then applies `DomainUniqueness` to any D satisfying the law. The witness is unconditional. This gives mathematical correspondence for the first projection without importing a `dom` functor.

For the open parts, the following reasoning is mathematical only. In T9 the same edge supplies x for y, and its second coordinate must be y. In T10, unordered pair membership and ordered pair injectivity give exactly (u = a ∧ v = b) ∨ (u = x ∧ v = y). Projecting onto u gives a or x with partners b or y, respectively. Projecting onto v gives b or y with partners a or x. The former determines the unique domain by the law above. The latter characterizes every member of `graph_range(R)` by `GraphRangeDef`, so extensionality gives the displayed range. Shared starts, shared ends, loops and identical edges all satisfy these tests. No distinctness or functionality premise occurs.

## Fixed inputs

The [locked archive](../provenance/mml-source.lock.json) for Mizar 8.1.15 / MML 5.106.1517 matched all 55,941,120 bytes by SHA-256 `2ca6aa03a8a19aa1d96e4d80c15e32b59bd789c9aff7b0ca9168834c468e8637`. The [rank 13 member](../doc/design/first100/articles.tsv#L14) was read from `mizshare.tar.gz` in `~/dot-mml-source-locked.YY27LnXZ/archive.tar`. Line 30 reserves the endpoints as objects. The span hashes include final LF.

| Original | Bytes | SHA-256 |
| --- | ---: | --- |
| `./mml/relat_1.miz` | 68,025 | `bb589ca43c0846d48e7184960168b4fad73863f3eed2c599eaca682144a4c951` |
| T9 · 240–278 | 1,102 | `bccf31688f33b913c09fe779ce898d4063fddcbee21db2a87224106380bbbbf4` |
| T10 · 280–317 | 1,066 | `437c4493cd99ecf070f062a513a800d5801380cbdce63803d967b381725d2359` |

The `base.tar` header identified Base `b5dee0fafb3221b764b87b51ffab189a02089a6b`. Its reconstructed Git tree was `f963de44cdb4fcb04ee10a0bb9c1b4e038c60844`. All 53 Base files, the template and the executable matched the before and after maps in both [fixed receipts](zfmisc_1_t45_t46_t47_t55.md#dependency-and-host-identities). Those receipts identify processor `b909a5faba5cb31877c17e0d6f6359db3972eb55`. The executable was hashed in place. The local processor checkout lacked that revision, so no independent source-to-binary check was made. Cargo, rustc, Python and timeout have the host hashes listed in the linked report and differ from the receipt host.

| Input | SHA-256 |
| --- | --- |
| cargo-mizar | `d4f752059d3ae98b2dff32e336921e0898db7e2ed8a49cb0fcd8860c8b4df03d` |
| base.tar | `62ff635031474eed55063983ef5ccc81f429cdab9f7b31c16f255d6042fca722` |
| 02/receipt.json | `f5340028f9f89eb30018ce31e974a813e7223449ea001b95f43ce16dd21b08ac` |
| 03/receipt.json | `440bb89b2a6fd8afb315b84fb6fcc457c8e7c5bac8d058eaf491d122c4b53c5c` |
| template/Cargo.toml | `76bde9395cf6382c926096f60e67dcfb98be5f2302eee4de175aab8fef737ddd` |
| template/Cargo.lock | `8c364e27a6850850d477ab4608f2898ef7c2cba9c4b2c0869457c91fddd401cb` |
| relations.miz | `2ccec4aa046dedb0b3b47b67d0a38837c4a8694687466b7fef136a72fc0031ae` |
| relation_projections.miz | `e87540fde5bfe2147e06c21d50ee74b9849e8d7015ce6f4c831c3ff7169000e7` |
| product_membership.miz | `31aef4ee96a405cee2be10d99914c330079deac2b609c5165b224af2be04f9f4` |
| membership_agreement.miz | `5d7e34c1f0430c7a1e6bc6565604c81e05b3328688aaecc215cf75bbc4fa75ae` |
| extensionality.miz | `8aecc64ad63e858b226307e08339589f08cf88bb82f0d12ef3d57d867e3f85b5` |
| ordered_pair_injectivity.miz | `ebc372ef465cbadce795c7270b739b3c8f7b6c18ac62708889241a8c670767dc` |

The domain entries import only `relations` and `relation_projections`. The latter also imports product membership, membership agreement and extensionality. The range attempts use `MemberAgreementDef` and `SetExtensionality`. Both T9 range attempts and the first T10 range attempt also cite `OrderedPairInjectivity`. No previous MML source or independent owner run was used as a target.

## Isolated comparisons

Each row ran once in a fresh `runs/<part>/<attempt>/mml` with the template, an empty `src/lib.rs`, one new theorem and the sole path dependency `../../../../base/foundation`. Each had private home, Cargo home, target and temporary directories, offline Cargo, one build job, single-thread settings and no visible GPUs. The processes inherited affinity to CPU 8. Wall timeout was 59 seconds with a one-second kill grace.

```sh
/usr/bin/taskset -c 8 /usr/bin/prlimit --core=0:0 --cpu=55:55 --as=2147483648:2147483648 -- \
  /usr/bin/timeout --signal=TERM --kill-after=1s 59s \
  <fixed-comparator>/cargo-mizar \
  mizar verify --locked --offline --message-format json
```

| Part / attempt | Exit | Wall ms | Entry SHA-256 | Stdout SHA-256 |
| --- | ---: | ---: | --- | --- |
| T9-range/01 | 1 | 259.308 | `2dae052e8458af63a5b4a41576917f208a1b1f4445321cfa531575bd06c9ab93` | `759f44f0881875baa6d91ded95da51911057385b23e45117b591da4e58ac9311` |
| T9-range/02 | 1 | 260.399 | `be468469ab991ff9a5e50443a4ec9d6a7ba88e21b25e65c685759e4d99138749` | `759f44f0881875baa6d91ded95da51911057385b23e45117b591da4e58ac9311` |
| T9-domain/01 | 1 | 549.680 | `13fd4f657196fabb1db92a9cae2a228a668b4dcb9cd36817cbd6f65515a6011e` | `453178ba4f7bf91ed749dc748278e144e5b95591bb2a08bdb92166c905acb133` |
| T9-domain/02 | 0 | 567.937 | `7775b3c8d0974bf9ae01e9d83a949764cc38c2c4b5cdc352b42d7cc1153de290` | `afc48738041d7bd38fbf66dbd3df24abc25ff6da99d6cf67048abfedf5dc97d7` |
| T10-domain/01 | 1 | 549.455 | `a8538dd0a5f46252fa8496211c26b9930fa00a653e949e545ad1e660f89dbb74` | `167681a5cb9dbfef5f591d758e02c336856d37c721c8a05d28ce3ee19a36841f` |
| T10-domain/02 | 1 | 574.000 | `fcf28164fc6f752604956928af08f05f2ff116a5aaff8619e79106e96317ee7f` | `167681a5cb9dbfef5f591d758e02c336856d37c721c8a05d28ce3ee19a36841f` |
| T10-range/01 | 1 | 302.308 | `eaa2c092caf2931d5bf924f7153355f8f6d49c4199320340a42616ec43dc1383` | `025b66b6b789dc13a5f874e7cce7e39391378b47660ac11d7a20220d455ba6c9` |
| T10-range/02 | 1 | 242.676 | `48199640b7709892eedf4935f4e88e8b30ed91ebaad1d80cdd8bb27a29565de1` | `025b66b6b789dc13a5f874e7cce7e39391378b47660ac11d7a20220d455ba6c9` |

Eight invocations produced one success and seven failures. Each stdout contained one JSON completion record. All stderr streams were empty (SHA-256 `e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855`). The theorem statements stayed byte-identical across corrections.

- **T9 domain** initially returned `subset.source.unsupported_or_inconsistent`. Replacing the local direct law with an existential and explicit `take unordered_pair(x,x)` passed.
- **T9 range** went from a general edge equivalence to a pointwise proof with an explicit first coordinate.
- **T10 domain** went from direct unfolding to a pointwise first-coordinate bound and separate partner witnesses.
- **T10 range** changed from two injectivity instances to unfolding the pair definitions and isolating the endpoint alternatives.

Each of the last three branches returned `kernel.theorem.unproved` twice and stopped at recurrence. The diagnostics identify no failing substep. No successful or stopped input was rerun.

The local handoff `raw.tar.gz` (SHA-256 `bba45bb697a9ba50f9044672f9a91111a0febdba2f5777035f88cf3f5d833737`) contains all eight packages, raw streams, commands, environments, exits, receipts and the input audit. It also records the initial local receipt lookup error, corrected before any comparator call. Only the passing source enters the library.
