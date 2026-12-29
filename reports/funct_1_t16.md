# FUNCT_1 T16 · Cancellation forces range coverage

[RangeFromCancellation](../mathematics/set_theory/functions/range_from_cancellation.miz#L82-L101)
passed one isolated package comparison on the frozen source.

## Original statement

Let Y be a set and F a function with rng F ⊆ Y. Suppose that for **all**
functions G and H with dom G = Y and dom H = Y, the equality G ∘ F = H ∘ F
implies G = H. Then Y = rng F.

[Locked MML 5.106.1517](../provenance/mml-source.lock.json),
[article 14](../doc/design/first100/articles.tsv#L15), *Functions and Their
Basic Properties*, Czesław Byliński, © Association of Mizar Users. The
archive, inner archive and source and abstract hashes matched. The
[unlabelled item](../doc/design/first100/items-01-25.tsv#L1085) agrees with
the numbered abstract. Hashes include the final LF.

| Text | Lines | SHA-256 |
| --- | --- | --- |
| Statement | 600–602 | `309197a5304c35aca123d9e2cc942facf5931fa00fc2a66cc0a99fc7c6715994` |
| Item, bytes [14484,15797) | 600–647 | `44d8d494dbde0d9eea06640588aff68d9b4c3d8a9ae367d24c4b8b4d1bcd9eda` |
| Abstract | 146–148 | `34ab47a5eb3c2201d2d81ba72c378b3515eae78f7296ac9c1994665870a38def` |
| Native statement | 82–101 | `67159f01ebd42125fa034bde0981429f1a23e4dc4df9f1f1686b9d7caffa478b` |

FUNCT_1 lines 30, 34–36, 54 and 76–77 give the types. Each graph consists
of pairs and has at most one output per input. Both domain tests are
equivalences over all objects, using the [coordinate projections](../doc/design/first100/items-01-25.tsv#L332-L333).
F has no prescribed domain. G and H have no prescribed codomain.
[Function notation](../doc/design/first100/items-01-25.tsv#L1077) reverses
[relation composition](../doc/design/first100/items-01-25.tsv#L835-L836),
so each path follows F first. [Relation equality](../doc/design/first100/items-01-25.tsv#L804)
compares all object pairs for both the composites and the postmaps.

## Proof and scope

Write R = rng F. [Build](../mathematics/set_theory/functions/range_from_cancellation.miz#L104-L276)
cuts two graphs out of Y × {Y,R}. Both return Y on R. Outside R the
first returns Y and the second returns R. The proof establishes pair
shape, right uniqueness and exact domain Y for each graph.
[Transfer](../mathematics/set_theory/functions/range_from_cancellation.miz#L279-L345)
reuses the intermediate point of each path since every F-output lies in R.
Applying this in both directions gives equal composites. By cancellation
the graphs coincide. For y ∈ Y the second graph therefore contains (y,Y),
so y ∈ R or Y = R. Either gives y ∈ R. The original inclusion supplies
[the reverse direction](../mathematics/set_theory/functions/range_from_cancellation.miz#L347-L513).

* If Y is empty, inclusion forces R empty and both graphs are empty.
* If R is empty and Y is inhabited, both composites are empty but the
  graphs disagree at every input. The cancellation premise fails.
* If Y = R, the two possible values coincide. No distinctness is assumed.

The [six-atom check](https://github.com/aabaa/mizar-evo/blob/b909a5faba5cb31877c17e0d6f6359db3972eb55/crates/mizar-kernel/src/checker.rs#L4963-L5000)
counts [quantified formulas as opaque](https://github.com/aabaa/mizar-evo/blob/b909a5faba5cb31877c17e0d6f6359db3972eb55/crates/mizar-kernel/src/checker.rs#L5458-L5497).
Line 156 uses the product equation, default membership, two pair memberships
and two coordinate memberships. Line 325 uses two edges, y ∈ Y, y ∈ R,
z = Y and z = d. At line 460 the two edges, y ∈ Y, y ∈ R and Y = R suffice
because Y = Y reduces to true.

The 318 prior headers, [ExtensionRecovery](funct_2_t89_t91.md) and both
#895 headers gave no renamed duplicate. RELAT_1 T153 descends a restriction
equality and T166 transfers it to images. Neither quantifies over postmaps.
[Base cancellation](https://github.com/aabaa/mizar-evo-base/blob/bbc22dba16e29bf830665d7febf0066c70301a39/foundation/surjection_fibers.md)
assumes coverage. [T27](funct_1_t27.md) cancels the other factor.
All HOLD, STOP and NO-RETEST decisions stand.

## Isolated comparison

MML owns T16. Only Base `relations` (pairs, product, range) and `subset`
(inclusion) are imported. The six Base files at `0d82903a376c94240a7d4e94b98809c341434107`
and [fixed comparator inputs](funct_2_t32_t34.md#isolated-comparison-evidence)
matched before and after. The private definitions supply no extra premises.

On MML `79875984fd0e4e51be3d9a6cf358ac2fe55ab345`, processor
`b909a5faba5cb31877c17e0d6f6359db3972eb55` ran
`mizar verify --locked --offline --message-format json` once on CPU 4,
one job, 55 CPU seconds, 59 wall seconds and 2 GiB address space.
Home, Cargo home, target and scratch were fresh. The only MML source was
the 18,070-byte frozen file, SHA-256
`0626bc89eddd1f2dd7771c1dd7cd5b65003d978457196db7e222514b5cd73f4d`.

Exit 0, JSON `success: true`, null error, empty stderr, 0.51 s wall,
39,828 KiB peak RSS. Local evidence in `/tmp/funct1-t16.DaCjNejp/raw.tar.gz`
includes the inputs, command, streams, resource log and audit.
No individual certificate, formal admission, pin change or article credit.
