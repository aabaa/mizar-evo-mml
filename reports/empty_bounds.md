# Empty-set bounds in the inclusion order

Four new XBOOLE_1 statements passed local package comparisons. All quantify
over arbitrary sets. The [item ledger](../doc/design/first100/items-01-25.tsv)
gives the original identifiers and line ranges for MML 5.106.1517.

| XBOOLE_1 | Lines | Native theorem | Conclusion or implication | Package |
| --- | --- | --- | --- | --- |
| T2 | 36–37 | [EmptyInclusion](../mathematics/set_theory/inclusion/empty_inclusion.miz) | ∅ ⊆ X | 02 |
| T3 | 39–44 | [SubsetOfEmpty](../mathematics/set_theory/inclusion/empty_bound.miz) | X ⊆ ∅ → X = ∅ | 03 |
| T61 | 843–850 | [EmptyProperInclusion](../mathematics/set_theory/inclusion/empty_strict_bounds.miz) | X ≠ ∅ → (∅ ⊆ X ∧ ∅ ≠ X) | 07 |
| T62 | 852–853 | [NoProperSubsetOfEmpty](../mathematics/set_theory/inclusion/empty_strict_bounds.miz) | ¬(X ⊆ ∅ ∧ X ≠ ∅) | 07 |

The [Boolean sets pilot](../mathematics/set_theory/boolean_sets/README.md)
mapped T2. Base's EmptySetExists supplies an existential lower bound with
no members. T2 concludes inclusion of the literal itself. The proof names
the literal, applies Base SubsetDef (TARSKI D3) and projects the bound.
For T3, SubsetDef excludes every object from X. Base EmptySetIdentification
then identifies X with the literal.

Package 07 imports both new modules unchanged. T61 uses T2 and symmetry
of equality. T62 uses T3 to exclude inequality. Both expand XBOOLE_0 D8
(158–163) directly as forward inclusion and inequality. This avoids any
reliance on the status of the reverse-inclusion equivalence discussed in
the [inclusion report](inclusion.md). No new predicate was introduced.

## Comparison record

Seven isolated packages ran. Three returned exit 0 and JSON success.
Four returned exit 1 and JSON failure. All stderr streams were empty.

| Package | Result |
| --- | --- |
| 01 | T2 via EmptySetExists and EmptySetIdentification returned `subset.source.unsupported_or_inconsistent`. |
| 02 | T2 passed with the direct literal bound, its only repair. |
| 03 | T3 passed. |
| 04 | XBOOLE_0 T7 (327–329) via negated universal absence returned `kernel.theorem.unproved`. |
| 05 | T7 by contraposition with explicit member introduction returned `subset.source.unsupported_or_inconsistent`. Work on T7 stopped. |
| 06 | XBOOLE_1 T65 (872–873) and T67 (878–880) together returned `kernel.theorem.unproved`. Work on D7 stopped. |
| 07 | T61 and T62 passed together with 02 and 03 as dependencies. |

The [products report](products.md) cites T7. The two new trials leave
its implication from X ≠ ∅ to existence of an object in X unverified.
Package 06 used XBOOLE_0 D7 (154–157) as `set_intersection(A,B) = {}`
with Base intersection bounds and T3. The diagnostic identifies neither
a specific theorem nor a proof step. No result follows here for T65 or
T67. T63 (858–859), T64 (861–870) and T66 (875–876) were left untested.
A test for a supplied intersection cannot settle these comparisons.
Independent general intersection existence remains open.

## Provenance and scope

The [release lock](../provenance/mml-source.lock.json) and
[article inventory](../doc/design/first100/articles.tsv) match the fixed
inputs. Both private article files matched their locked sizes and SHA-256
digests. The archive digest comes from the lock. The original native modules
contain no upstream proof text. See [NOTICE](../NOTICE) for attribution.

- MML parent `86942d9d126b8c9cc32989e9340ee096df589bf8`,
  tree `c90a328bf5766a937cacd21f71f94e6599975594`.
- Isolated Base dependency `b5dee0fafb3221b764b87b51ffab189a02089a6b`,
  tree `f963de44cdb4fcb04ee10a0bb9c1b4e038c60844`.
- Processor `b909a5faba5cb31877c17e0d6f6359db3972eb55`, prebuilt
  `cargo-mizar` SHA-256
  `d4f752059d3ae98b2dff32e336921e0898db7e2ed8a49cb0fcd8860c8b4df03d`.

Each run used `cargo-mizar mizar verify --locked --offline --message-format json`
with the unchanged template, CPU 4, one thread, GPUs disabled, fresh target
and temporary directories, 55 CPU seconds, 2 GiB address space and a 59 second
timeout with one second of kill grace. Local supporting tools matched the
Base comparison. Python, timeout, Cargo and rustc differ from the older
reference receipt.

These are aggregate development results. Independent review, formal pins,
declaration admission and individual Kernel certificates remain open.
No item or article coverage changes follow.
