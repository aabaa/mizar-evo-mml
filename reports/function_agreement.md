# FUNCT_1 and FUNCT_2 · Agreement on shared inputs

29 December 2026 JST · MML parent #620 `5541ea5d482e0a6d01d9151ef0014573ef7ec047`

**Comparison only.** Three originals passed. Two stopped on repeated diagnostics. The library contains only the three passing inputs. Package success gives no independent certificate, ordinary acceptance, item or article credit. [Formal pin and accounting](../doc/design/first100.md#x-order-receipt) unchanged.

## A small example

Let F send 0 to a and 1 to b, and G send 1 to b and 2 to c, with a, b and c distinct. Use each map's domain and range as its carriers. They differ as graphs but agree at 1, so **T95** identifies their restrictions to {1}. **T120** types their intersection as a map from {1} to {b}. Now regard both as partial maps from {0,1,2} to {a,b,c}. By **T88** every total extension of F extends the intersection. There are three extensions of F and nine of the intersection. Just one extends both F and G. The local `demo.py` enumerates all 27 total maps.

## Exact statements and proofs

Use [ordered-pair membership](funct_1_image_laws.md#shared-correspondence) F(x,y). A defined row has an outgoing edge, and a function has only pairs as members and at most one output per row. [Agreement](../doc/design/first100/items-01-25.tsv#L1662) on the domain intersection means the two defined rows have a common value, equivalently any two outputs there coincide. FUNCT_1 138–140 defines evaluation on these rows. None of the proofs evaluates an undefined input.

* [FUNCT_1 T95](../doc/design/first100/items-01-25.tsv#L1188) · [RestrictionAgreement](../mathematics/set_theory/functions/restriction_agreement.miz#L49-L63). For functions F,G and D contained in **both** domains, F restricted to D equals G restricted to D iff F(x) = G(x) for every set x in D. By [RELAT_1 D11](../doc/design/first100/items-01-25.tsv#L884), outside D both restrictions have no edges. Inside D, equal rows share the output supplied by F. Conversely every edge in either row has the common output by functionality, giving both inclusions. The input retains the set binder on the value test and uses it on the restricted rows as well, under the [TG interpretation](../doc/design/first100.md) of TARSKI 26–27. The two domain guards quantify over objects.
* [FUNCT_2 T88](../doc/design/first100/items-01-25.tsv#L1968) · [TotalExtensionAntitonicity](../mathematics/set_theory/functions/total_extension_antitonicity.miz#L26-L47). For partial maps F,G from X to Y, G ⊆ F implies TotFuncs F ⊆ TotFuncs G. Expand [PARTFUN1 D5](../doc/design/first100/items-01-25.tsv#L1681) at an arbitrary candidate H. Members are sets since each equals a partial map. H must be a functional subgraph of X × Y, total on X and compatible with F. Every G-edge belongs to F, so the very same H agrees with G. The proof supplies H as its own witness and retains all three conditions. Totality here requires domain X even when Y is empty (PARTFUN1 861–863).
* [FUNCT_2 T120](../doc/design/first100/items-01-25.tsv#L2018) · [CompatibleIntersection](../mathematics/set_theory/functions/compatible_intersection.miz#L35-L64). For compatible Functions F of A,B and G of C,D, F ∩ G is a Function of A ∩ C, B ∩ D. Pair shape and right uniqueness descend from F. Edges satisfy both coordinate bounds. Given b in both targets and u in both sources, each map is defined at u. Compatibility supplies one edge in both. Testing every such b expresses [quasi-totality](../doc/design/first100/items-01-25.tsv#L1849) without assuming either target inhabited. If the target intersection is empty, the coordinate bounds force the graph empty, even for a nonempty source intersection.

The [type definitions](funct_2_t32_t34.md#statement-correspondence) use RELSET_1 38, PARTFUN1 149 and FUNCT_2 39–41,89. T120 expands product inclusion into pair shape and bounds on every edge. T88 uses the product directly. Only fixed Base definitions from `relations` and, for T88, `subset` are imported. Private predicates abbreviate the formulas. Witness guards y ∈ {y,y} follow from `UnorderedPairDef`. No sibling theorem or open claim is a premise.

## Equivalence screen

Before comparison the local survey extended 222 headers to 235 and indexed 77 reports, including previous failures. The first screen covered T7, T95 and T111. The second included all seven earlier attempts in this group before adding T88 and T120.

* T95 permits disagreement outside D, including at other common inputs. Stopped PARTFUN1 T79 assumes compatibility on the full overlap and transports it through a third function. Row restriction uniqueness already assumes the edge tests. Subgraph recovery assumes inclusion. Neither gives this two-way comparison with evaluated values. [FUNCT_2 T32](funct_2_t32_t34.md) asks for totality of a single cut.
* T88 uses inclusion to transfer agreement. For total H one can first prove agreement equivalent to containment in H and then use subset transitivity. The original compares two classes of completions and assumes no containment in H. Stopped PARTFUN1 T67 starts with two agreements with H and concludes compatibility of the partial maps. Two disjoint pieces of the identity satisfy those premises without either containing the other. **FUNCT_1 T112 was withheld before invocation** because disjoint subgraphs of H give the domain-disjoint case of T67, and conflicting outputs in T67 would give two disjoint singleton subgraphs at the same input.
* T120 types the intersection on both new carriers. The prior range-intersection law on converses gives a domain calculation. It supplies neither the product bound nor right uniqueness. Stopped PARTFUN1 T1 concerns functionality of a union. T95 presupposes coverage of a chosen D. T120 allows an empty first target and a shared source where F is undefined.
* The [T113 / EQREL_1 T46 exclusion](funct_1_image_laws.md#t113--withheld-after-comparison) tests closure of a single row under a target condition. Two different constant maps satisfy that test while disagreeing everywhere on a common nonempty domain. The prior image and path tests T63/64/87/90, identity and inverse laws T22/28/41/26/31/39, composite restrictions T99/100, coverage stops T29/101, RELSET_1 T16/23 and EQREL_1 T30 do not compare these restrictions, extension classes or typed intersections. All prior holds and stops stand.

## Locked sources and outcomes

Czesław Byliński, *Functions and Their Basic Properties* and *Functions from a Set to a Set*, © Association of Mizar Users. [Locked distribution](funct_1_image_laws.md#locked-source), ranks [14](../doc/design/first100/articles.tsv#L15) and [23](../doc/design/first100/articles.tsv#L24). Statements matched their numbered abstracts modulo markers, layout and terminators. Lines are inclusive. Full-item byte intervals include the final LF.

| Original | Statement / full item / abstract | Item bytes | Original statement SHA-256 |
| --- | --- | --- | --- |
| [FUNCT_1 T7](../doc/design/first100/items-01-25.tsv#L1074) | 378–379 / 378–396 / 108–109 | [9467,9860) | `7649f7b3be5e08ae1fab5d2c1e235e0d99cc353a1f4281105d2a2f7ef628930e` |
| FUNCT_1 T95 | 2544–2546 / 2544–2579 / 554–556 | [58856,59642) | `285bc7f9ab14c4cf62d1646e5e92bc7ba891a676c8b3d8e229917a59b8128f2a` |
| [FUNCT_2 T111](../doc/design/first100/items-01-25.tsv#L2008) | 2316–2318 / 2316–2354 / 783–785 | [57664,58645) | `5031ca66c6ea3fc30a1d8a31671718b63e2ee7bcac27009b51e3a123e04888a8` |
| FUNCT_2 T88 | 1497–1498 / 1497–1509 / 549–550 | [35841,36205) | `2ad0f7d94561501dbb96fb0a6e54aa401ff696af6314e22a25cc7544c4f626e4` |
| FUNCT_2 T120 | 2461–2464 / 2461–2522 / 831–834 | [61037,62776) | `6ad5445bbf452c1ee1d5167c02f1b46e047d30e28065953d0c0f173c503f31b0` |

[Isolated runner](funct_1_image_laws.md#isolated-comparison-evidence) on CPU 6, comparator `b909a5faba5cb31877c17e0d6f6359db3972eb55`, binary SHA-256 `d4f752059d3ae98b2dff32e336921e0898db7e2ed8a49cb0fcd8860c8b4df03d`. Six Base files matched `5686bd5733c05520f8a81a61c43126ba437923dc`. Each fresh package ran `cargo-mizar mizar verify --locked --offline --message-format json` sequentially with one job, debug and incremental off, isolated target, 55 CPU seconds, 59 wall seconds and 2 GiB address space. Identities matched before and after.

| Item | Exits | Wall seconds | Passing input SHA-256 |
| --- | --- | --- | --- |
| T7 | 1, 1 | 0.23, 0.24 | STOP |
| T95 | 1, 1, 0 | 0.24, 0.25, 0.28 | `a0d7bd9985ab0d1a21c301caffb3104ace888784c13f8c5fc38d17dcc6853070` |
| T111 | 1, 1 | 0.25, 0.26 | STOP |
| T88 | 1, 0 | 0.21, 0.22 | `c3df89c71ac949e1bfdd5ec2242416ee79f1fc405063b6306cdf03251f4ee761` |
| T120 | 1, 0 | 0.25, 0.28 | `873b8fbefe92fb40004483402d25a1f0326640647f0390eee947c1baa2b23e2b` |

T7 asks whether equal domains and a common singleton range force equality. T111 characterizes constant functions between inhabited carriers by a singleton range in the target. Both returned `kernel.theorem.unproved` twice despite separating the equality steps. Both stopped there. T95 went from `subset.source.unsupported_or_inconsistent` to `kernel.theorem.unproved` after naming the agreement predicate. Specializing the row equality separately passed. T88 and T120 first returned the source diagnostic. Introducing the explicit extension and shared-output witnesses passed. No diagnostic located a failing step.

The local header checks compared the guarded formulas with small graph operations, including empty carriers and nonfunctions. These are bounded translation checks. All 11 inputs were distinct, all five headers stayed fixed, all stderr streams were empty and every stdout contained one JSON result. The three library files match the passing inputs byte for byte.

Independent read-only review checked the locked spans, graph translations, proofs, exclusions, identities and 11 raw results. The local handoff `/tmp/ev-agreement.gfr5yD5q/raw.tar.gz` (SHA-256 `578264218461a3f785421c692133c9f89dffc91ef0ff8f6ff7dcde31e7be3e72`) contains `raw/all-spans.tsv`, `raw/results.tsv`, both screens, `raw/independent-review.txt`, all packages and streams, and `manifest.sha256`. Original excerpts and notices remain under `reference-GPL` outside the library.
