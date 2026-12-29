# FUNCT_1 T23 · A function that fixes the outputs of another

For functions F and G, if **rng F = dom G** and **G ∘ F = F**, then
**G = id(dom G)**. [RangeStabilizer](../mathematics/set_theory/functions/range_stabilizer.miz#L36-L50)
passed one isolated comparison.

## Restriction and dependency

The useful intermediate result is [OnRange](../mathematics/set_theory/functions/range_stabilizer.miz#L52-L147).
If G ∘ F = F, restricting G to rng F gives precisely the identity there.
It needs no domain condition or uniqueness in G. Write F(x,y) for
⟨x,y⟩ ∈ F. Choose F(x,y) for an arbitrary y in the range.

* Given G(y,z), the path through y gives F(x,z). Uniqueness in F gives y = z.
* Conversely F(x,y) supplies a path F(x,t), G(t,y). Uniqueness in F gives
  t = y, so G(y,y). This supplies the edge for every z equal to y.

[The final step](../mathematics/set_theory/functions/range_stabilizer.miz#L149-L194)
uses the original domain equality to apply this row test on all of dom G.
For example, let F send both 0 and 2 to 1. A map G sending 1 to 1 and 2 to 0
leaves F unchanged but fails to be the identity on its own domain. The
restriction still works. If F is empty, the domain equality forces G empty.

[Comparison #54](funct_1_t16.md) supplies the exact domain guard when
rng F ⊆ dom G and **every** two functions on dom G with equal composites
after F coincide. Take Y = dom G in T16, reverse its equality, and use
T23 with G ∘ F = F. The single composite equation alone cannot supply
coverage, as the extra row above shows. The isolated proof assumes only
T23's own guards and imports no previous theorem.

[T28 and T41](funct_1_identity_composites.md) require injectivity of F.
T28 fixes F by acting before it. T41 returns each input to itself.
The two-to-one example is outside both hypotheses. [Base cancellation](https://github.com/aabaa/mizar-evo-base/blob/bbc22dba16e29bf830665d7febf0066c70301a39/foundation/surjection_fibers.md)
compares two supplied postmaps. Using it here would still require proving
the identity composite. The [T29 and T101 stops](funct_1_composite_restrictions.md#stopped-comparisons)
test projection coverage. A nonidentity permutation on the range can
preserve both projections while changing F. RELAT_1 T153 and T166 start
from equality of restrictions. The screen found no renamed match among
324 prior header texts. All HOLD, STOP and NO-RETEST decisions stand.

## Exact source

[Locked MML 5.106.1517](../provenance/mml-source.lock.json), [article 14](../doc/design/first100/articles.tsv#L15),
*Functions and Their Basic Properties*, Czesław Byliński, © Association
of Mizar Users. The distribution, inner archive, source and abstract
digests matched. [Th23](../doc/design/first100/items-01-25.tsv#L1093)
agrees with the numbered abstract. Hashes include the final LF.

| Text | Lines | SHA-256 |
| --- | --- | --- |
| Statement | 765–766 | `96633c7d2b7cd592979d0d5b652a3252b50c714f2570b5fcc04126594943f7d9` |
| Item, bytes [18168,18481) | 765–779 | `4039c2f39344d0fbfaf03226cfad156a08d1c7c1a60e10b3cb11b1cb8ccc832a` |
| Abstract | 173–174 | `910423e3c58a8847e44bc912a8867af581f17210d4a221992ed9b0ad29f92c6f` |
| Native statement | 36–50 | `1a13b79dc0ffcf498e1a2f9c0f242866b4b83c06118489774c9ccbf519603c7b` |

FUNCT_1 lines 30, 34–36, 54 and 76–77 require both graphs to consist of
pairs and be single-valued. All coordinates range over objects.
[Projections](../doc/design/first100/items-01-25.tsv#L332-L333) test incoming
and outgoing edges. [Function notation](../doc/design/first100/items-01-25.tsv#L1077)
puts F first in the [path](../doc/design/first100/items-01-25.tsv#L835-L836).
Both [graph equalities](../doc/design/first100/items-01-25.tsv#L804) test
every pair in both directions. The [identity](../doc/design/first100/items-01-25.tsv#L868)
test requires a defined input and equal coordinates. The [restriction](../doc/design/first100/items-01-25.tsv#L884)
keeps exactly the rows in the range. No off-domain evaluation occurs.

## Comparison evidence

MML owns T23. Only Base `relations` supplies ordered pairs, range and
the witness guard t ∈ {t,t}, which holds for every object. The
[six-atom check](https://github.com/aabaa/mizar-evo/blob/b909a5faba5cb31877c17e0d6f6359db3972eb55/crates/mizar-kernel/src/checker.rs#L5458-L5497)
treats quantified formulas as opaque. Line 101 uses two F-edges, a path
and an equality. Line 162 uses the four hypotheses and the restricted
row predicate. Line 175 unfolds only the matching predicate. Line 191
uses a G-edge, domain and range membership, and equality.

A separate three-point diagnostic tested 64 partial functions F against
all 512 relations G. All 2,150 pairs preserving F passed the restricted
row test. All 64 pairs satisfying T23's guards passed, including 30 with
noninjective F. Dropping the domain guard gave 380 failures with functional G.

MML `075df76e5f2dd58ea8ba8205545aa23e39fcdedb`, processor
`b909a5faba5cb31877c17e0d6f6359db3972eb55`, six Base files from
`0d82903a376c94240a7d4e94b98809c341434107`.
The [15 fixed hashes](funct_2_t32_t34.md#isolated-comparison-evidence)
matched before and after. The sole MML proof was frozen at 6,958 bytes,
SHA-256 `52590115bc8720b8060aa4b27b752a755f3057796dd1e43edb15bfe0d558161e`.

Each command used CPU 6, one job, 55 CPU seconds, 59 wall seconds and
2 GiB address space with separate fresh packages, homes, Cargo homes,
targets and temporary directories. Both exited 0 with empty stderr.

| Command | Wall time | Result |
| --- | ---: | --- |
| `cargo metadata --locked --offline --format-version 1` | 0.05 s | Only local MML and Base |
| `cargo-mizar mizar verify --locked --offline --message-format json` | 0.27 s | JSON success, null error, peak RSS 35,452 KiB |

Local evidence in `/tmp/fgraph908.s6cPEVVS/raw.tar.gz` preserves inputs,
commands, streams, resource logs and independent review. Package comparison
only. No individual certificate, admission, pin change or article credit.
