# Singleton intersection in ZFMISC_1

[SingletonIntersectionRestriction](../mathematics/set_theory/inclusion/singleton_intersection.miz)
proves **T124** for sets A, B, C and an object p. If A ⊆ B, B ∩ C = {p}
and p ∈ A, then A ∩ C = {p}.

Every member of A ∩ C lies in B ∩ C. Conversely, every member of {p}
belongs to C by the given equality and to A because it equals p.
Base `UnorderedPairDef` gives exactly this membership test for
`unordered_pair(p,p)`. The proof uses `SetIntersectionDef`, `SubsetDef`,
`MemberAgreementDef` and `SetExtensionality` from Base relations, subset,
membership_agreement and extensionality. It introduces no constructor.

## Source and results · 26 December 2026 UTC

The [article index](../doc/design/first100/articles.tsv) identifies MML
5.106.1517 article 9. The 57,358 bytes of `mizshare.tar.gz:./mml/zfmisc_1.miz`
match SHA-256 `e43fd7c6d607240fd9abd952e2c64b9fec268c8fe7d3bcff7618e4ae7e1009c9`.
We checked the following [ledger](../doc/design/first100/items-01-25.tsv)
ranges against those bytes. T124 cites TARSKI D1, XBOOLE_0 D4, XBOOLE_1
T26 and local L53 (Lm3, 53–66). The native proof uses membership directly.

| Item | Statement lines | Full lines | Isolated package result |
| --- | --- | --- | --- |
| T124 | 2170–2172 | 2170–2184 | `t124` passed on the first attempt, exit 0 and JSON success |
| T53 | 759–760 | 759–766 | `t53-54` and `t53-54-1` both exited 1 |
| T54 | 768–769 | 768–780 | Same two joint attempts as T53 |

Both joint attempts returned `subset.source.unsupported_or_inconsistent`.
The single correction renamed the set variable and a local label and
grouped the negated membership explicitly. Neither attempt identified a
failing theorem. Both proofs were excluded.

The [source lock](../provenance/mml-source.lock.json) has SHA-256
`7b6c61806f0ac9f8acd02a322a61c9372e70d32a549942c614909b6f4c2587cc`.
The archive and TARSKI hashes come from prior records. The GPL article,
extracts and run receipts remain outside the repository.

- MML parent `f0e940b9d4b82f44d2150223268cd3098a7fa552`
- Base #10 `2bca74b41cd0e6f9017772feb1d6c5017af3c67e`
- Processor `b909a5faba5cb31877c17e0d6f6359db3972eb55`
- Comparator SHA-256 `d4f752059d3ae98b2dff32e336921e0898db7e2ed8a49cb0fcd8860c8b4df03d`
- T124 source SHA-256 `f57fc22f8fc8f919d50ad0d634c0c0ae6b1b343b3cc2b5ff0fe879d7db92a126`

Each package had one top-level entry under `src/` and ran
`cargo-mizar mizar verify --locked --offline --message-format json`.
These are aggregate development results. Independent audit, official
admission and individual Kernel certification remain open.
