# RELAT_1 composition laws

Order 323 on dev2 passed four separate local comparisons. **T27 is the
domain counterpart of T28. T29 is monotonicity in the second argument.**
T36 proves associativity for arbitrary Relations. T33 proves one
inclusion for intersection. The binary union equality T32 and the
difference inclusion T34 have missing set operations in this comparison.

## Original numbering and scope

The [inventory](../doc/design/first100/articles.tsv#L14) and supplied
article bytes agree for RELAT_1 and FUNCT_1. The [release lock](../provenance/mml-source.lock.json)
specifies Mizar 8.1.15, MML 5.106.1517 and archive SHA-256
`2ca6aa03a8a19aa1d96e4d80c15e32b59bd789c9aff7b0ca9168834c468e8637`.
This comparison checked the extracted sources against the frozen hashes.
Archive verification was supplied. RELAT_1 has 68,025 bytes and SHA-256
`bb589ca43c0846d48e7184960168b4fad73863f3eed2c599eaca682144a4c951`.
Numbering includes canceled slots. The source and abstract ranges below
are inclusive.

| Item | Source / abstract | Original statement | Local result |
| --- | --- | --- | --- |
| [T27](../doc/design/first100/items-01-25.tsv#L839) | 560–576 / 213–214 | `rng R ⊆ dom P implies dom(R*P) = dom R` | [Passed](../mathematics/set_theory/relations/composition_domain.miz#L3) |
| [T28](../doc/design/first100/items-01-25.tsv#L840) | 578–594 / 216–217 | `dom P ⊆ rng R implies rng(R*P) = rng P` | [Prior #31 only](composition.md) |
| [T29, Th23](../doc/design/first100/items-01-25.tsv#L841) | 596–605 / 219–220 | `P ⊆ R implies Q*P ⊆ Q*R` | [Passed](../mathematics/set_theory/relations/composition_monotonicity.miz#L3) |
| [T32](../doc/design/first100/items-01-25.tsv#L844) | 629–659 / 228–229 | `P*(R ∪ Q) = (P*R) ∪ (P*Q)` | Analyzed only |
| [T33](../doc/design/first100/items-01-25.tsv#L845) | 661–675 / 231–232 | `P*(R ∩ Q) ⊆ (P*R) ∩ (P*Q)` | [Passed](../mathematics/set_theory/relations/composition_intersection.miz#L3) |
| [T34](../doc/design/first100/items-01-25.tsv#L846) | 677–690 / 234–235 | `(P*R) ∖ (P*Q) ⊆ P*(R ∖ Q)` | Analyzed only |
| [T36, Th30](../doc/design/first100/items-01-25.tsv#L848) | 712–736 / 240–241 | `(P*R)*Q = P*(R*Q)` | [Passed](../mathematics/set_theory/relations/composition_associativity.miz#L4) |

[RELAT_1 D1, A41 and A44](../doc/design/first100/items-01-25.tsv#L798)
make each input in these theorems a Relation. Every member must be an
ordered pair of objects. There is no single-valuedness, totality,
nonemptiness or matching-domain requirement beyond the stated premises.
The fragments spell out these guards, then use the equivalent
`pair_graph` predicate. All coordinates range over objects, including
coincident coordinates. Local unordered-pair guards hold for every
choice of the indicated objects.

[RELAT_1 D8 and A204](../doc/design/first100/items-01-25.tsv#L835) give
the convention used here. For arbitrary sets A, B, the concrete witness is

    C(A,B) = path_cut(cartesian_product(firsts(A),graph_range(B)),A,B)
    (x,z) ∈ C(A,B)  ⇔  ∃ y ((x,y) ∈ A and (y,z) ∈ B).

D8 constructs a Relation and proves uniqueness among Relations. On
Relations `A*B` means C(A,B), traversing A first. The two projections
become dom and rng by [A105 and A112](../doc/design/first100/items-01-25.tsv#L813).
[FUNCT_1 D1 and A45](../doc/design/first100/items-01-25.tsv#L1057)
add single-valuedness for Functions. With f and g reserved as Functions
at lines 76–77, [FUNCT_1 A119 and A124](../doc/design/first100/items-01-25.tsv#L1077)
write `g*f` for C(f,g) and establish Function-like closure. None of the
four comparisons uses that reversal or the closure registration.

## How the proofs use the witnesses

* **T27.** The first product factor bounds the domain of the cut by
  dom R, giving the T25 direction directly. For x in dom R choose
  (x,y) in R. Coverage puts y in dom P, so some (y,z) in P extends
  that edge. The same y witnesses the path and z witnesses membership
  in the new domain. Extensionality gives equality. For R = {(a,b)}
  and P empty, the equality fails without coverage.
* **T29.** Keep the first edge in Q and transfer the second edge from P
  to R. Its endpoint now belongs to rng R. This proves the target
  product bound even when rng P and rng R differ. Decomposing each
  member of the source cut proves inclusion on all objects.
* **T33.** A single path into the intersection yields two paths with
  the same middle object. Each supplies its own target product bound.
  This uses Base intersection directly and is independent of T29.
* **T36.** An edge from a to b on either side supplies a chain
  a → x → y → b in P, R, Q. [Forward](../mathematics/set_theory/relations/composition_associativity.miz#L23)
  constructs the `R*Q` edge first. [Backward](../mathematics/set_theory/relations/composition_associativity.miz#L156)
  constructs the `P*R` edge first. In particular the outer product uses
  dom(`P*R`) on the left and rng(`R*Q`) on the right. Neither projection
  is replaced by a larger set. [Membership agreement](../mathematics/set_theory/relations/composition_associativity.miz#L289)
  on all objects gives set equality. No T27 or T28 coverage is needed.

## Distribution and missing operations

**T32** uses [XBOOLE_0 D3](../doc/design/first100/items-01-25.tsv#L20)
twice. The missing result is existence of actual binary unions of
arbitrary Relations, with membership equivalent to disjunction. The
input union must be a Relation ([A71](../doc/design/first100/items-01-25.tsv#L807)),
which follows by decomposing a member in either summand. Once these sets
exist, a witness for the left side has its second edge in R or Q, giving
the corresponding path on the right. Conversely either path keeps its
witness in the input union. Extensionality supplies equality and also
uniqueness of a union satisfying the membership law.

The original D3 cites TARSKI D2, D4 and T2. The fixed Base interface
describes binary union via pairing and general union, but its source
exports no such constructor. The unordered pair of two Relations has
the Relations themselves as members. The D8 filter only selects paths
inside a supplied grid. Neither supplies the required union. An
edge disjunction or a theorem conditional on supplied unions would
leave this existence obligation open.

**T34** uses [XBOOLE_0 D5](../doc/design/first100/items-01-25.tsv#L22).
It needs differences of Relations with membership in the first set and
absence from the second. The original construction uses bounded
separation S1 and extensionality. No difference constructor is exposed
here. Given these sets, a witness for `P*R` must avoid Q on the second
edge whenever the endpoint pair is absent from `P*Q`. This proves the
stated direction. Neither T32 nor T34 was submitted or counted.

For distinct a, b, c take P = {(a,b),(a,c)}, R = {(b,a)} and
Q = {(c,a)}. Both composites contain (a,a) while R ∩ Q is empty.
Also `P*(R ∖ Q)` contains (a,a) while (`P*R`) ∖ (`P*Q`) is empty. Thus both
inclusions can be strict even when R and Q are Functions. Single-valued
P would force the two intermediate objects to agree and give equality
in both cases. That extra hypothesis occurs in neither original item.

## Local comparison record

The [#31 report](composition.md) and saved order 319 author checksums,
manifest, successful receipt and final input were checked without a
replay. Its 352-line, 13,198-byte entry has SHA-256
`bf2e47a5cb5a00cab7c6d05a26e7d2e68220daa5639a5cb09df74c7733edefe6`.
Each new entry uses its exact lines 1–245 and one new fragment starting
at line 246. The prefix consists of Base #21 bounded_composition.miz
1–27, MML #25 converse.miz 5–25, composition.miz 1–75 and
composition_uniqueness.miz 1–122. T28 is absent from every new input.

| Item | Entry lines / bytes | UTC start–end | Exit |
| --- | --- | --- | ---: |
| T27 | 352 / 13,131 | 2026-12-26 23:58:20.931753–23:58:21.314413 | 0 |
| T29 | 349 / 12,861 | 2026-12-26 23:58:54.442095–23:58:54.825502 | 0 |
| T33 | 379 / 14,576 | 2026-12-26 23:59:38.324104–23:59:38.732820 | 0 |
| T36 | 600 / 25,980 | 2026-12-27 00:00:31.946818–00:00:32.537070 | 0 |

| Input | Revision or SHA-256 |
| --- | --- |
| Frozen MML | `6d00c7bc19892fb449888031d4f12c8abbd1de57` |
| Local parent | `6eb153d7a4634cfb6839ff511d8f524acf638c7e` |
| Frozen Base | `966bd357269e7e20ad62211fa444f634ef034749` |
| Supplied processor | `b909a5faba5cb31877c17e0d6f6359db3972eb55` |
| Measured cargo-mizar | `d4f752059d3ae98b2dff32e336921e0898db7e2ed8a49cb0fcd8860c8b4df03d` |
| T27 | `f699a918dc836ee41e7b834a0176a108922a50b06fedec2978116defe53d59dd` |
| T29 | `aa7036114b03ae5c8040a253085f6adeee58d73af7c74341aa01367777f5f95c` |
| T33 | `064926eef491d96a06e59d0adfc210200a663178d77db3a6906741f46448bf6e` |
| T36 | `c6dd321c701162d6aac1d0e83fb21c1571f793e0da3122255769f7d7525501b7` |

Each fresh package used the copied lock, private target and temporary
directories, CPU 4, one job and thread, CPU limit 55 seconds, address
space 2 GiB and zero core size. The executable path was absolute.

    /usr/bin/timeout --signal=TERM --kill-after=1s 59s cargo-mizar mizar verify --locked --offline --message-format json

All four first trials returned success true and error null, empty stderr
and 35 unchanged measured inputs apiece. No repairs, earlier standalone
runs, builds, installations or network retrievals occurred. The separate
`../evidence/author/` packet holds the manifest, line maps, packages,
raw streams, timings, receipts, checksums and parent patch.

A supplementary three-point check covered 512 Relations. T27 held on
185,193 pairs meeting coverage and T29 on 10,077,696 guarded triples.
Composition acts independently on each output column. Checking all
column choices covers 134,217,728 triples for T32–34 and T36. The
T33 and T34 inclusions were strict on 51,651,024 and 85,385,496 triples
respectively. These finite checks supply no formal credit.

These aggregate local results depend on the existing projection and
path cut descriptions and frozen Base constructors. No new set
description, general union, Replacement or separation principle was
introduced. All previous stops and HOLDs remain. Official pins, Kernel,
TCB, inference, axioms, inventory, dependencies, planning DAG,
qualification and item or article credit are unchanged. There is no
independent Kernel certificate, official import or registration.
