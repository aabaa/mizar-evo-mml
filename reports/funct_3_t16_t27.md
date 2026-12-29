# FUNCT_3 T16 and T27 · Unions of selected subsets

Both originals passed together in the second isolated comparison. For any
function f and arbitrary sets A and B, the two inclusions are

* [T16](../mathematics/set_theory/functions/family_pullbacks.miz#L35-L45)
  ⋃{X ⊆ dom f ∣ f[X] ∈ B} ⊆ f⁻¹[⋃B].
* [T27](../mathematics/set_theory/functions/family_pullbacks.miz#L123-L133)
  ⋃{Y ⊆ rng f ∣ f⁻¹[Y] ∈ A} ⊆ f[⋃A].

Take f sending both a and b to a, with a ≠ b. For A = B = {{a}},
T16 gives equality. T27 has empty left side because the fiber at a is
{a,b}, while the right side contains a. For A = B = {{a,b}}, T27 gives
equality and T16 is strict because no image contains b. The original
[T17](../doc/design/first100/items-26-53.tsv#L24) and
[T28](../doc/design/first100/items-26-53.tsv#L37) use T16 and T27
respectively for one direction of their equalities under extra hypotheses.

## Correspondence

[Definition 1](../doc/design/first100/items-26-53.tsv#L13) sends X to
f[X] on subsets of dom f. [Definition 2](../doc/design/first100/items-26-53.tsv#L29)
sends Y to f⁻¹[Y] on subsets of rng f. Both originals take an **inverse
image of a family** under one of these maps. To test a union inclusion
it suffices and is necessary to test every selected subset and every
point in it. The headers quantify the subset and its exact value together.
The biconditional tests every object for membership in that value.

T16 uses an edge from x ∈ X, guaranteed by X ⊆ dom f. Its target lies in
Y = f[X] ∈ B. Taking Z = Y witnesses the right side. T27 uses an edge
to y ∈ Y, guaranteed by Y ⊆ rng f. Its source lies in X = f⁻¹[Y] ∈ A.
Take Z = X. Both retain pair shape and right uniqueness. Only
`base.relations` is imported. The singleton guards hold for every object.
No power set or function space is postulated or constructed.

The screen indexed 446 distinct prior headers and 503 records. The audit
recovered all 12 records initially indexed only by digest from Base
`245d9ba` and found no additional headers or reports. Base family distribution
takes unions over forward images of family members.
[FUNCT_2 T102–103](funct_2_t102_t103.md) compare forward families under
inclusion. Here the supplied family selects inputs by exact value.
Neither proof uses products, overrides, singleton domains, two-point
images or projection laws. All prior HOLD, STOP and NO-RETEST decisions
stand, including the exclusions from outside the fixed 100.

## Evidence

The two [article rows](../doc/design/first100/articles.tsv#L27-L28)
matched ranks 26 and 27 and the published first 100 before extraction.
The [locked archive](../provenance/mml-source.lock.json), mizshare,
sources and abstracts matched their hashes. Only FUNCT_3 supplied goals.
MML 5.106.1517, *Basic Functions and Operations on Functions*,
Czesław Byliński, © Association of Mizar Users. Line 34 reserves A and B
as sets. Statement hashes include the theorem line and final LF.

| Original | Statement / item / abstract lines | Statement SHA-256 |
| --- | --- | --- |
| [T16](../doc/design/first100/items-26-53.tsv#L23) | 371–372 / 371–389 / 108–109 | `23b45453c0f07395e08da931fb2ad0c146963f5dbc529a32c001211f22cae11f` |
| [T27](../doc/design/first100/items-26-53.tsv#L36) | 667–668 / 667–687 / 159–160 | `f398e0cec5844f37e359c8291a6ccd1c56c2b6a46608b5ae43905c8a820b0dec` |

A separate parser checked the frozen headers against set operations on
all 64 partial maps and 256 families on three points. Both sides matched
in all 16,384 cases per law. These are finite controls.

| Law | Strict inclusions | Failures without carrier bound | Failures with reversed right-side edges |
| --- | ---: | ---: | ---: |
| T16 | 5,088 | 7,904 | 8,160 |
| T27 | 5,382 | 12,800 | 3,588 |

MML parent `8d7fcd51897a1632667905b9c36b72fe31aa19bc`, prebuilt processor
`b909a5faba5cb31877c17e0d6f6359db3972eb55`, six Base files from
`0d82903a376c94240a7d4e94b98809c341434107`. Locked offline metadata
resolved only local MML and Base. Each command used a fresh one-source
package, home, Cargo home, target and temporary directory on CPU 6 with
one job, 55 CPU seconds, 59 wall seconds and 2 GiB address space.
Fixed hashes matched before and after each command.

| Joint verify | Exit / wall time | Native SHA-256 |
| --- | --- | --- |
| 01 | 1 / 0.23 s | `aff2dcb760afc98f123108ec759f2c9cfd22f22036a4bb3853bed671f555df89` |
| 02 | 0 / 0.25 s | `256465466c08e03fe37736f59b3b77846b76ea1ea2ac6584b2be526bff1e1b4c` |

Run 01 returned `subset.source.unsupported_or_inconsistent` without a
step location. The [checker](https://github.com/aabaa/mizar-evo/blob/b909a5faba5cb31877c17e0d6f6359db3972eb55/crates/mizar-checker/src/source_sequent.rs#L3607-L3620)
compares ordinary assumptions structurally. Run 02 named the two selection
conditions privately to avoid rebinding their quantifiers in assumptions.
Both public headers stayed byte-identical.
`cargo-mizar mizar verify --locked --offline --message-format json`
returned success with null error for the library file.
Both stderr streams were empty. Original inputs, controls and results
are in `/tmp/family26.XZpKNUqx/comparison.tar.gz`. No build, solver,
full run, pin change, admission or coverage credit.
