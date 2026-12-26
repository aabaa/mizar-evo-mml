# Singleton and pair inclusion · 26 December 2026

[Native proofs](../mathematics/set_theory/pairs/pair_inclusion.miz) for seven
[ZFMISC_1 items](../doc/design/first100/items-01-25.tsv). All endpoints are
arbitrary objects and X, Z are arbitrary sets (source lines 30–31). Endpoints
may coincide. The item numbers follow the abstract, so the local label
`Th31` at line 641 identifies T32.

| Item | Source lines | Native theorem | Statement |
| --- | --- | --- | --- |
| T32 | 641–651 | PairSubsetIff | {a,b} ⊆ Z ↔ (a ∈ Z ∧ b ∈ Z) |
| T31 | 638–639 | SingletonSubsetIff | {x} ⊆ X ↔ x ∈ X |
| T3 | 187–193 | SingletonSubsetSingleton | {x} ⊆ {y} → x = y |
| T7 | 219–226 | SingletonSubsetPair | {x} ⊆ {x,y} |
| T19 | 372–379 | SingletonSubsetPairCases | {z} ⊆ {x,y} → (z = x ∨ z = y) |
| T20 | 381–388 | PairSubsetSingletonFirst | {x,y} ⊆ {z} → x = z |
| T21 | 390–396 | PairSubsetSingletonEquality | {x,y} ⊆ {z} → {x,y} = {z} |

Base `UnorderedPairDef` gives TARSKI D2 (52–53). For every object t,
t ∈ `unordered_pair(a,a)` iff t = a ∨ t = a, equivalently t = a. This is
exactly D1 (33–34), which determines the singleton by extensionality.
`SubsetDef` quantifies over every object as in D3 (71–72). T32 gives T31
on the diagonal. T21 uses both memberships from T32 and Base
`UnorderedPairEquality` with the second pair (z,z).

## Source and scope

Mizar 8.1.15 / MML 5.106.1517 (2026-11-07). The coordinator's local
[archive](../provenance/mml-source.lock.json) matched the locked SHA-256.
[Rank 9](../doc/design/first100/articles.tsv), `mizshare.tar.gz:./mml/zfmisc_1.miz`,
57,358 bytes, SHA-256 `e43fd7c6d607240fd9abd952e2c64b9fec268c8fe7d3bcff7618e4ae7e1009c9`.
“Some Basic Properties of Sets” by Czesław Byliński, © 1990–2026 Association
of Mizar Users (lines 1–13). See [NOTICE](../NOTICE), the reference
[GPL-3.0-or-later](../licenses/COPYING.GPL) terms and
[binding interpretation](../licenses/COPYING.interpretation). The
[MIT](../LICENSE) proofs are original. No upstream proof text was imported.

T18 repeats T3. T4–T6 follow from Base pair equality. All four are excluded.
The fixed 100 articles and 11,630 rows are unchanged. No article completion,
constructor admission or change to held items is claimed.

## Local development check

MML parent `f0e940b9d4b82f44d2150223268cd3098a7fa552`, Base path dependency
`2bca74b41cd0e6f9017772feb1d6c5017af3c67e`, processor
`b909a5faba5cb31877c17e0d6f6359db3972eb55`.
The first single-file client exited 1 with `expected a top-level 2026 module`.
The driver's single-file path check explains the diagnostic. Moving only
the package input to `src/pair_inclusion.miz` preserved every source byte.
`cargo-mizar mizar verify --locked --offline --message-format json` then
returned exit 0 and aggregate success with empty stderr. This check gives
no individual certificates, qualification or official pin.
