# Complement of symmetric difference

29 December 2026 JST · MML parent `e1d267442cbd48201c9d88a8b402c5dd69c20dd3`

**One bounded comparison passed. Both single-citation negatives failed as expected.** No formal admission, certificate, item or article credit, new axiom or change to the library pins.

## How the two original laws enter the proof

For subsets A and B of E, the complement of A △ B consists of points belonging to both sets and points belonging to neither. Complements are relative to E throughout.

1. [XBOOLE_1 T102](../doc/design/first100/items-01-25.tsv#L165) splits X ∖ (Y △ Z) into X ∖ (Y ∪ Z) and (X ∩ Y) ∩ Z. The three sets are arbitrary. A point common to Y and Z outside X must stay out.
2. [XBOOLE_1 T53](../doc/design/first100/items-01-25.tsv#L113) rewrites X ∖ (Y ∪ Z) as (X ∖ Y) ∩ (X ∖ Z). The private predicate `outside_union` abbreviates membership in the shared term.
3. [SUBSET_1 T15](../doc/design/first100/items-01-25.tsv#L634) uses both laws with X = E, Y = A and Z = B. [The proof](../mathematics/set_theory/boolean_sets/complement_agreement.miz#L26-L52) simplifies (E ∩ A) ∩ B to A ∩ B using the subset and intersection definitions. This supplies the T28 step locally. The result is (A △ B)ᶜ = (A ∩ B) ∪ (Aᶜ ∩ Bᶜ).

The [reserve](../doc/design/first100/items-01-25.tsv#L613) supplies **both** A ⊆ E and B ⊆ E. [Element and Subset](../doc/design/first100/items-01-25.tsv#L600-L601) use the nonempty power set, which contains E itself by [ZFMISC_1 D1](../doc/design/first100/items-01-25.tsv#L412). E may be empty. Either bound suffices to simplify the triple intersection, but removing both permits E = ∅ and A = B = {p}, where the right side wrongly includes p.

[SUBSET_1 D4](../doc/design/first100/items-01-25.tsv#L617) gives relative complement. [XBOOLE_0 D3–D6](../doc/design/first100/items-01-25.tsv#L20-L23) give union, intersection, difference and symmetric difference. Set equality is agreement at every object by [extensionality](../doc/design/first100/items-01-25.tsv#L5). The comparison uses only Base `SubsetDef` and `SetIntersectionDef`. No supplied operation results or family existences are premises. The [construction and universe obligations](../mathematics/set_theory/boolean_sets/README.md#open-obligations) remain open.

## Selection and evidence

The pre-comparison screen extended the [T27 inventory](funct_1_t27.md) to 301 distinct headers and 239 reports and screening records, including failures. All holds, stops and no-retest decisions remain. The stopped T53/T54 pair tests belong to ZFMISC_1. In XYZ membership order T53 here selects 100, T102 selects 100 and 111, and [nested difference](xboole_1_access.md) also selects 101. [Parity and exclusive coverage](xboole_1_votes.md) regroup disagreements or test a whole region. Base bounded symmetric difference constructs the disagreement set. DeletionAgreement compares two deletions for equality. None supplies this decomposition.

[Locked MML 5.106.1517](../provenance/mml-source.lock.json), © Association of Mizar Users. XBOOLE_1 by Library Committee and SUBSET_1 by Zinaida Trybulec. Inclusive lines and SHA-256 of the statement including its theorem line and line endings follow.

| Original | Statement / item / abstract | SHA-256 |
| --- | --- | --- |
| XBOOLE_1 T53 | 757–758 / 757–775 / 186–187 | `1f1d94f180d19969dab7742adb33e6d79e52b0db6bc63ebbc17e6ac8360759be` |
| XBOOLE_1 T102 | 1276–1277 / 1276–1282 / 337–338 | `98b0d70bc196a401b2599238743bb13f3214f38ffa0c0f30fc3eb34360ace99a` |
| SUBSET_1 T15 | 476–477 / 476–485 / 189–190 | `9a97b7cf303d570c71bce42450deeedacffc658092ffcbc15bba828b2ed9e2e7` |

[Same binary and six Base files](function_agreement.md#locked-sources-and-outcomes), comparator `b909a5faba5cb31877c17e0d6f6359db3972eb55`, Base `5686bd5733c05520f8a81a61c43126ba437923dc`. Sequential `cargo-mizar mizar verify --locked --offline --message-format json`, fresh packages and targets on CPU 6, one job, 55 CPU seconds, 59 wall seconds and 2 GiB address space each.

| Input | Exit | Wall seconds | Native SHA-256 |
| --- | --- | --- | --- |
| Three laws together | 0 | 0.18 | `23204f559d2560acd40ef39da30f3273502eeaf6379a9db3c33a694c94524647` |
| Omit T53 citation in Neither | 1 | 0.18 | `b42016fb577cd6b93f7a6605c72a0c87b45d6bef4ceae6a7a078ff1908c7dbd6` |
| Omit T102 citation in Split | 1 | 0.17 | `8a14947bfcb942a22e3de268ef1bb84069d34a5b24840d759daaf81cfb81ba30` |

Each control changed just one justification to `thus thesis;` and preserved every header. Each returned `kernel.theorem.unproved` without a step location. This shows that this proof depends on each citation in the fixed comparator. Other proofs may exist.

An independent read-only review found no discrepancies in the originals, screen, dependencies or run evidence. A separate parser compared each side of the native headers with set operations on four points. All 4,096 triples per XBOOLE_1 law and all 625 admissible triples for T15 agreed, including the empty carrier. These finite checks are diagnostic only. Local evidence at `/tmp/sub-lattice.5zG9iNhK/raw.tar.gz` includes the three packages, streams, checksums, audit and separate GPL reference extracts.
