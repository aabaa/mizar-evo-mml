# Inclusion comparability · XBOOLE_1 T104

[ComparableTrichotomy](../mathematics/set_theory/inclusion/comparable_trichotomy.miz)
passed the local development verifier on the first attempt. For arbitrary
sets A and B, including empty sets, it proves

**(A ⊊ B ∨ A = B ∨ B ⊊ A) ⇔ A and B are comparable by inclusion.**

Here ⊊ uses [ProperSubsetDef](../mathematics/set_theory/inclusion/proper.miz),
which requires forward inclusion and excludes reverse inclusion.
**Formal credit for the original T104 remains conditional** on the separate
XBOOLE_0 D8 equivalence with forward inclusion and inequality. This check
neither proves nor assumes that equivalence.

## Proof

- **Forward.** Either strict alternative supplies the corresponding inclusion.
  When A = B, choose A as an upper bound equal to B. Reflexivity follows
  from [SubsetDef](https://github.com/aabaa/mizar-evo-base/blob/2bca74b41cd0e6f9017772feb1d6c5017af3c67e/foundation/src/subset.miz).
  Thus A ⊆ B in the equality case too. Each alternative gives
  [InclusionComparableDef](../mathematics/set_theory/inclusion/inclusion_comparable.miz).
- **Reverse.** Comparability gives A ⊆ B or B ⊆ A. If only A ⊆ B holds,
  the first strict alternative follows. If only B ⊆ A holds, the last
  follows. For mutual inclusion the local implication `Identify` specializes
  [SubsetAntisymmetry](https://github.com/aabaa/mizar-evo-base/blob/2bca74b41cd0e6f9017772feb1d6c5017af3c67e/foundation/src/subset_antisymmetry.miz)
  to A and B. Base derives it from membership agreement and extensionality.

The two implications yield the biconditional without a D10 registration,
an extra definition or a hypothesis on either set.

## Locked source correspondence

I hashed the two raw `mizshare.tar.gz:./mml/` members against the
[source lock](../provenance/mml-source.lock.json) for Mizar 8.1.15 and MML
5.106.1517. The lock identifies the complete members. Its pilot item lists
remain unchanged. Archive and license checks belong to the prior custody
record. This comparison used the fixed bytes and the
[item index](../doc/design/first100/items-01-25.tsv).

| Input | SHA-256 |
| --- | --- |
| mml-source.lock.json | `7b6c61806f0ac9f8acd02a322a61c9372e70d32a549942c614909b6f4c2587cc` |
| xboole_0.miz | `039b9d989864a387dd34584be4558458b66b6ef8d99c72c4d78df9fb2f617fbd` |
| xboole_1.miz | `6561c5eb6f3b401ff4520cb68d934981d1cc53ff97fb17930c56d2be08378fc6` |

Lines are one-based and inclusive. Byte offsets are zero-based and
half-open within each raw member, including the last line feed.

| Item | Lines | Bytes | Correspondence |
| --- | --- | --- | --- |
| XBOOLE_0 D9 | 164–167 | `[3975, 4057)` | Unlabelled ninth definition with two properties |
| D9 predicate | 164–165 | `[3975, 4030)` | `are_c=-comparable` means inclusion in either direction |
| D9 reflexivity | 166 | `[4030, 4045)` | `InclusionComparableRefl` uses self-inclusion |
| D9 symmetry | 167 | `[4045, 4057)` | `InclusionComparableSym` exchanges the disjuncts |
| XBOOLE_1 T56 | 816–818 | `[18760, 18809)` | A ⊊ B and B ⊊ C imply A ⊊ C |
| XBOOLE_1 T58 | 823–831 | `[18844, 19003)` | A ⊊ B and B ⊆ C imply A ⊊ C |
| XBOOLE_1 T59 | 833–834 | `[19004, 19053)` | A ⊆ B and B ⊊ C imply A ⊊ C |
| XBOOLE_1 T104 | 1287–1288 | `[28730, 28793)` | Three alternatives in the order above, then the equivalence with D9 |

T104 has no explicit proof block. Its complete span has SHA-256
`8e3ba4cfc3327c5173aaf58a954aed9ac923a84b719b0c3aa73d3af898e88c6e`.
The native proof is independent. The D9 laws are explicit theorems and
supply no automatic registrations.

## Earlier evidence

**Raw inclusion packages 01 and 02.** I checked the archived manifests,
command records, streams and exact native inputs against the parent tree.
Both recorded exit 0, JSON success and empty verifier stderr with Base
`966bd357269e7e20ad62211fa444f634ef034749`. Package 02 contained
`proper.miz`, `subset_trans.miz` and
[strict_chains.miz](../mathematics/set_theory/inclusion/strict_chains.miz)
(the latter SHA-256 `6b2106d50978ca0bc7732c7b0ecf4d1348c28ad1e3439e82b6057f8796b117b8`).
The original T59 and T56 cite Lm3. The native `ProperSubsetDownward`
uses imported transitivity to exclude the reverse endpoint inclusion.
`ProperSubsetChain` weakens the first strict step and applies that result.
These are earlier results. Neither package was rerun.

**T58 remains on hold.** The original statement occupies lines 823–824,
`[18844, 18885)`. Its proof occupies lines 825–831, `[18885, 19003)`,
and cites XBOOLE_0 def 10. The [historical pilot](inclusion.md) reports
reference checking only for [proper_trans.miz](../mathematics/set_theory/inclusion/proper_trans.miz).
This file was excluded. No T58 attempt or credit.

**D9 public record.** The current module matches commit
`23743e20eb8ccfb6f7611db30680f2fb733b8f78` and its merge byte for byte.
[Merged PR #9](https://github.com/aabaa/mizar-evo-mml/pull/9) reports
isolated CLI package success with exit 0 on processor
`09c54809c52571c1300f9ac5ce12dcfe92014306`, Base
`28693cac0365e472edeb4df3bbafebd4080bfffb` and CLI SHA-256
`a80c0d08b51bb761b3c8a9603c64ae4423fd2fdcba6e0763fc9c379f5973cef2`.
The earlier `d9-only-evidence.tar.gz` (expected SHA-256
`83a350a5fd3b0c1e553a91e4ca0b8f563c1f25c4b88523ac9d4ce7093ac32b1f`)
was unavailable for raw audit. The new run imports D9 as a dependency.

## New development comparison · 26 December 2026 UTC

The isolated `mml` 0.1.0 package used the parent
`f0e940b9d4b82f44d2150223268cd3098a7fa552`, an empty Rust library,
Rust edition 2024, Mizar edition 2026 and toolchain `=0.1.0`.
Its sole dependency was the local `base` package at `=0.1.0` from
`2bca74b41cd0e6f9017772feb1d6c5017af3c67e`. Only the three modules
below were staged under `src/set_theory/inclusion/`.

| Input | SHA-256 |
| --- | --- |
| comparable_trichotomy.miz | `7a6d6fff1ee247a2c32e426aef0b509f9728aca0c59bbe63e98dd24317441eb1` |
| proper.miz | `91818eba3b7689bc71d40d108e7dbd7aeed59bfcafc76908ddaad09247f0c6c2` |
| inclusion_comparable.miz | `3dbc8418bf44243fd0fb6ca8050fa89e186f5dba4a627147a0cac1ff027720ca` |
| Cargo.toml | `76bde9395cf6382c926096f60e67dcfb98be5f2302eee4de175aab8fef737ddd` |
| Cargo.lock | `8c364e27a6850850d477ab4608f2898ef7c2cba9c4b2c0869457c91fddd401cb` |
| Prebuilt cargo-mizar | `d4f752059d3ae98b2dff32e336921e0898db7e2ed8a49cb0fcd8860c8b4df03d` |

The [processor](https://github.com/aabaa/mizar-evo/commit/b909a5faba5cb31877c17e0d6f6359db3972eb55)
ran offline with one job, CPU 8, a separate target directory, 55 CPU
seconds, a 59-second timeout with one second of kill grace and a 2 GiB
address-space limit.

| Command | UTC | Exit | Output |
| --- | --- | --- | --- |
| `cargo generate-lockfile --offline` | 04:33:00.571157–04:33:00.594923 | 0 | Empty stdout, one dependency locked |
| `cargo-mizar mizar verify --locked --offline --message-format json` | 04:33:01.576391–04:33:01.924757 | 0 | One JSON success record, null error, empty stderr |

The local evidence retains the package, full arguments, raw streams,
UTC times and before/after hashes. Verification left all inputs unchanged.
The verifier reports aggregate package success only. Individual Kernel
certificates, official pin validation, whole-article verification and
independent review are outside this result. No changes to the checker,
trust boundary, axioms, pins or outstanding holds.
