# FUNCT_6 T32–T34 · Evaluating a family of functions

All three originals passed together in the second locked offline comparison.
Let F be a function whose values are functions. At a common input y,
write H for the tuple of their values, indexed by the domain of F.

* [T32](../mathematics/set_theory/functions/family_evaluation.miz#L43-L56)
  says that every component accepts each input of the tuple map.
* [T33](../mathematics/set_theory/functions/family_evaluation.miz#L113-L127)
  gives the converse given a member G of the range of F. Without that
  witness the empty family would satisfy the universal premise at every
  input, although its tuple map has empty domain.
* [T34](../mathematics/set_theory/functions/family_evaluation.miz#L205-L224)
  gives H(x) = G(y) when F(x) = G. Two different indices may select the
  same component.

## Graph correspondence

[Definition 6](../doc/design/first100/items-26-53.tsv#L2142) transposes
the uncurried family, restricts it to the product of the common domain
with dom F, then curries. By [FUNCT_5 D1–D4](../doc/design/first100/items-26-53.tsv#L1779-L1782),
the domain of the result is the first projection of that restriction.
The native headers expand this projection into two conditions.

1. Some R in the range of F has a value at y. An index i with F(i) = R
   supplies the pair (y,i) in the transposed domain and witnesses that
   the family of domains is inhabited.
2. For each edge (i,R) of F, R has a value at y. This is precisely the
   remaining membership test for the [meet of the indexed domains](../doc/design/first100/items-26-53.tsv#L2130-L2132).

Together these put (y,i) in the restricted domain. Conversely every
witness to the projection gives both conditions. T32 recovers an index
from range membership. T33 uses the designated G for the projection
and applies the universal premise separately at each indexed component.

At such a y, the restriction keeps the entire row. T34 tests the supplied
H on every pair (j,v) by asking whether some R has F(j) = R and R(y) = v.
Taking R = G at j = x yields a shared output. Right uniqueness makes this
equivalent to value equality. Pair shape and right uniqueness are explicit
for F, every range member and H. Only `base.relations` is imported.
No function space, tuple constructor or numeric representation is assumed.

The screen covered 450 distinct prior headers and 513 records. A family
meet alone has no indexed evaluation. [Union projections](function_family_union.md)
use existence in a compatible family where the present domain needs every
component. No prior equivalent was identified. All HOLD, STOP and
NO-RETEST decisions stand.

## Evidence

The [article rows](../doc/design/first100/articles.tsv#L51-L54) matched
FUNCT_5 at 50 and FUNCT_6 at 53 in the locked first 100 before extraction.
The [archive](../provenance/mml-source.lock.json), mizshare, both sources
and both abstracts matched their hashes. Goals come only from FUNCT_6,
*Cartesian Product of Functions*, Grzegorz Bancerek, © Association of
Mizar Users, MML 5.106.1517. Statement hashes include the theorem line
and final LF.

| Original | Statement / item / abstract lines | SHA-256 |
| --- | --- | --- |
| [T32](../doc/design/first100/items-26-53.tsv#L2145) | 863–865 / 863–879 / 191–193 | `25bf090f7390de910f2849c68a561f5a3b65a97f8d3e7ab6c5c5985452581b67` |
| [T33](../doc/design/first100/items-26-53.tsv#L2146) | 881–885 / 881–906 / 195–199 | `1e7b1c53fec72ba2aa4cd4defc5fdd93a94e397cade6037f32c36a7eeb43f777` |
| [T34](../doc/design/first100/items-26-53.tsv#L2147) | 908–911 / 908–924 / 201–204 | `31d6686c49913b487c782dc5892b1e109abe34ed0b8ae401b7bf3f14ff9fb784` |

A separate parser compared the frozen headers to direct transposition,
restriction and currying on all 100 partial families over two indices
with nine possible two-point partial maps. All 200 domain tests and
39,600 T34 guard checks agreed. The three implications had 156, 156
and 168 active cases respectively. Dropping the all-indices condition
admitted 72 extra inputs. Swapping the two arguments broke 60 value
checks. These are finite controls.

MML parent `e00a264411adaec901ed977795ec74de23685aa3`, six Base inputs
from `0d82903a376c94240a7d4e94b98809c341434107`, prebuilt processor
`b909a5faba5cb31877c17e0d6f6359db3972eb55`. Locked offline metadata
resolved only local MML and Base. Each command used a fresh one-source
package, home, Cargo home, target and temporary directory on CPU 6 with
one job, 55 CPU seconds, 59 wall seconds and 2 GiB address space.

| Joint verify | Exit / wall time | Native SHA-256 |
| --- | --- | --- |
| 01 | 1 / 0.31 s | `ca340e4f7ec57a27135a6f43a9f1e3ad9795ddf5c8cd7615dbb465e55f7b4edc` |
| 02 | 0 / 0.34 s | `3f858787fad122afd58d1effc41e1a0b380b1786d08622938d1850a55d2142a8` |

Run 01 returned `subset.source.unsupported_or_inconsistent` without a
step location. T32 lacked the [required explicit witness](https://github.com/aabaa/mizar-evo/blob/b909a5faba5cb31877c17e0d6f6359db3972eb55/crates/mizar-checker/src/source_sequent.rs#L3999-L4006).
Run 02 supplied G itself. All headers and both other proofs stayed
byte-identical. `cargo-mizar mizar verify --locked --offline --message-format json`
reported success with null error. Both stderr streams were empty.
Inputs and results are preserved in
`/tmp/funct50.f2cWCYr9/comparison.tar.gz`. No solver, build, full run,
pin change or coverage credit.
