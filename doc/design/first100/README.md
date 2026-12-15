# First 100 source inventory

[Design and decisions](../first100.md) · [Published order and hashes](articles.tsv) · [Subject proposals](subjects.tsv) · [Dependencies](dependencies.tsv) · [External foundations](foundations.tsv)

## Distribution identity

The [first attempt](https://github.com/aabaa/mizar-evo-mml/issues/3#issuecomment-7648159601) lacked the archive after DNS and access failures. On 2026-12-12 the orchestrator supplied the exact local tar. Its bytes and all six member hashes match the [unchanged source lock](../../../provenance/mml-source.lock.json). This checks identity against the lock without asserting upstream authentication. No installer or verifier ran.

Mizar 8.1.15 / MML 5.106.1517, release date 2026-11-07 per lock. SHA-256 covers raw bytes, including LF in both order digests. Inner paths below are in `mizshare.tar.gz` unless specified.

| Input | Bytes | SHA-256 |
| --- | ---: | --- |
| `mizar-8.1.15_5.106.1517-i386-linux.tar` | 55,941,120 | `2ca6aa03a8a19aa1d96e4d80c15e32b59bd789c9aff7b0ca9168834c468e8637` |
| `mizbin.tar.gz` | 18,487,741 | `1d9d2e6541f1dd069dadea7e6526dcdfca194902e9698ce915c597d97e8c0cd4` |
| `mizdoc.tar.gz` | 1,775,272 | `2371387a6f7778f6bf1548a42c0e40b6b658dd5cf6571ef234ba921e95256bf5` |
| `mizshare.tar.gz` | 35,658,369 | `53873cb4336200642f1927f8c2bb4a5307ad015ea95e1940f89af639ef272622` |
| `./mml.lar` | 13,066 | `f5d01b16fd7224400e0bd70198d609d45674d6c4763bd9b99adcd6191b0c6b99` |
| Lines 1–100 | 820 | `a1421960e8f582aa96f185d31f031adace82bc292eff0029b1a93c975ea93d43` |
| `./mml/margrel1.miz` (101, boundary only) | 31,883 | `2bba2aec3574013c9f7bdd753c4653b73c6c46cfdb045f1c9d48f773a48eac94` |
| `./mml.vct` | 185,695 | `3b9c677ea36b04cdef2d99c73b361d8cefd5ef72666b7ada9038f6d3cf1405c0` |

The outer tar also contains `README` and `install.sh`. The three nested lists have 45, 57 and 11,690 entries respectively. There is one order file with **1,522 unique lowercase ASCII identifiers** and a corresponding regular source for every ID. The other three of 1,525 sources are HIDDEN, TARSKI_0 and TARSKI_A. The `./mml.ini` count of 1,517 differs by five. The catalogue in `mizdoc.tar.gz:./mml.txt` §III lists five requirements files present at ranks 3, 11, 30, 60 and 63. Retain BOOLE, SUBSET, NUMERALS, ARITHM and REAL in place, including their live test statements.

### Recheck from the repository root

Set `ARCHIVE` to the local tar. Use Bash, GNU tar, Python 3.11+ and core utilities in isolated scratch space. Stop on any mismatch. The first pass enumerated names and types with Python tarfile, rejected duplicate normalized paths, hashed regular members and checked the lock. This independent read checks the order, boundary, sources, abstracts and license texts. Compare printed digests to the table. Keep the temporary directory outside the checkout.

```bash
set -euo pipefail
root=$PWD
a=$(realpath "$ARCHIVE")
index=$root/doc/design/first100
lock=$root/provenance/mml-source.lock.json
echo "7b6c61806f0ac9f8acd02a322a61c9372e70d32a549942c614909b6f4c2587cc  $lock" | sha256sum -c
test "$(wc -c < "$a")" -eq 55941120
echo "2ca6aa03a8a19aa1d96e4d80c15e32b59bd789c9aff7b0ca9168834c468e8637  $a" | sha256sum -c
cd "$(mktemp -d)"
tar -tvf "$a"
for p in mizbin mizdoc mizshare
do
  tar -xOf "$a" "$p.tar.gz" > "$p.tar.gz"
  sha256sum "$p.tar.gz"
  tar -tzf "$p.tar.gz" > "$p.list"
done
grep -iE '(^|/)mml\.lar$' *.list
tar -xzOf mizshare.tar.gz ./mml.lar > lar
sha256sum lar
head -100 lar > prefix
sha256sum prefix
sed -n '99,101p' lar
tail -n +2 "$index/articles.tsv" | cut -f2 | cmp - prefix
awk -F '\t' 'FNR > 1 {print $3; print "./abstr/" $2 ".abs"}' \
  "$index/articles.tsv" "$index/foundations.tsv" > members
tar -xzf mizshare.tar.gz --no-same-owner --no-same-permissions \
  -T members ./mml/margrel1.miz ./mml.vct
sha256sum mml/margrel1.miz mml.vct
awk -F '\t' 'FNR > 1 {print $6 "  " $3; print $7 "  ./abstr/" $2 ".abs"}' \
  "$index/articles.tsv" "$index/foundations.tsv" | sha256sum -c
tar -xzf mizdoc.tar.gz ./COPYING.GPL ./COPYING.interpretation
python3 - "$lock" <<'PY'
import hashlib, json, pathlib, re, sys
lock = pathlib.Path(sys.argv[1])
src = json.loads(lock.read_bytes())
data = pathlib.Path('lar').read_bytes()
assert re.fullmatch(rb'([a-z0-9_]+\n){1522}', data)
assert len(set(data.splitlines())) == 1522
assert data.splitlines()[99:101] == [b'seq_2', b'margrel1']
for row in src['sources'] + src['license_documents']:
    part, path = row['archive_member'].split(':')
    assert part == ('mizdoc.tar.gz' if 'path' in row else 'mizshare.tar.gz')
    b = pathlib.Path(path).read_bytes()
    assert hashlib.sha256(b).hexdigest() == row['sha256']
    if 'path' in row:
        assert b == (lock.parents[1] / row['path']).read_bytes()
PY
```

### Index generator provenance

The original study retained its Python scripts outside this repository in `2026-12-12-mizar-mml-r2/analysis/`. They have no recorded Git revision. The entry point `build.py` has SHA-256 `9070eb343aa4410c6819e2a9a9839682f8d51740761bd1ad8fce042255cf40d4`. The first pipeline below identifies the generator and its four local imports together. Expect `31501e09f6a5f650b9a1a6197d92fd231d7e662ef75acc627593965a2b9f0026`.

To reproduce the **original** tables, use an isolated copy of that study's `analysis/` with Python 3.14.4, assertions enabled, and an empty sibling `repo/`. Retain the checked `lar`, `hash.json`, `raw/mml.lar`, `raw/mml/`, `raw/abstr/` and `raw/prel/` inputs. The archive check above alone omits the export XML and member hash database. Run from the copied `analysis/` directory.

```bash
set -euo pipefail
sha256sum build.py ledger.py checkseg.py seg.py explore.py | sha256sum
nice -n 15 python3 build.py
nice -n 15 python3 subjects.py
nice -n 15 python3 cross.py
```

`build.py` writes the eight source TSVs under `../repo/doc/design/first100/` and local timings. `subjects.py` uses `sample.py` and the hand-written `subjects` input to format the original proposals. `cross.py` checks the result. Compare with [the indexed revision](https://github.com/aabaa/mizar-evo-mml/tree/cb2acd1c73f12855a136fdf623827096799a84f4/doc/design/first100). Keep subsequent editorial changes to [subjects.tsv](subjects.tsv) separate from generator output. The repository alone does not contain these scripts or the original study inputs.

## Reading the item records

[1–25](items-01-25.tsv) · [26–53](items-26-53.tsv) · [54–77](items-54-77.tsv) · [78–100](items-78-100.tsv) · [Outside the order](items-foundations.tsv)

The 100 sources contain 4,287,777 bytes in 174,403 lines. **11,630 index rows** comprise 729 numbered definitions, 7,692 theorems, 268 schemes, 299 unnumbered declarations, 1,620 clusters, 5 standalone sethood registrations, 19 identifications, 70 reductions, 47 aliases, 348 reservations and 533 local/support entries. The 343 redefinitions overlap the declaration counts. Keep the 24 canceled definition and 441 canceled theorem slots out of live totals. XPRIMES0 alone has 1,697 live theorems and 303 gaps through T2000. RECDEF_1 has 18 schemes and no numbered theorem.

| Column | Reconstruction and limits |
| --- | --- |
| `article`, `key`, `kind` | Join by article to both digests and subject proposal. D/T/S use the article's own first label in `./abstr/<id>.abs`. Advance numbering over `::$CD` and `::$CT` runs. A and L are local locators by abstract and source line respectively, never official numbers. |
| `miz`, `abs` | Inclusive one-based lines. Strip comments for matching, preserve labels and cancellation metadata separately. Split at outer statement terminators, respecting proof and case nesting, scheme bodies and the `[;]` operator. Align public heads in order, comparing statements without layout, proof labels or justifications. Attach property and correctness clauses to the preceding declaration. Read the enclosing block and preceding reservations for full scope. |
| `markers`, `checks` | Abstract lines for let (l), assume (a), given (g), implies (i), st (s), provided (p), if (f), otherwise (o), when (w) and such that (t). Include inherited block introductions. These are locations for reviewing hypotheses and branches, including nested conditions. Checks are named source obligations. Neither field decides proof status. |
| `outer_types`, `head`, `constructors` | Match live D/T slots in `./prel/<initial>/<id>.the` and S in `.sch` by kind and ordinal, checking canceled D/T entries against Verum. Index leading universal types or direct scheme ArgTypes, defined constructor and distinct formula constructors, respectively. Here the defined head can belong to an earlier article under redefinition. Resolve each kind's one-based references in that file's Signature order using each article's `.dco` ConstrCounts. `14.K1` means rank 14, local functor 1. M/R/V mark mode, predicate and attribute. obj/set abbreviate HIDDEN M1/M2. Plus/minus records signed attributes. These inferred projections omit arguments, nested scopes and scheme variables. Check the actual formulas. |
| `citations`, `local` | Distinct article-qualified D/T/S references, expanding comma continuations, and same-article candidates by earlier labels in by/from lists. `2.D3` is XBOOLE_0:def 3. Check targets against live slots. Label reuse, shadowing, unnamed steps and implicit facts need semantic review. A dash means no recorded value. |

Cluster, identification, reduction and standalone sethood totals also match per-article `.dcl`, `.did`, `.drd` and `.dpr` entry counts. These are structural cross-checks. Determining all effective premises, full hypothesis equivalence and accepted native closure still requires elaboration, proof traces and review.

## Dependency findings

In [dependencies.tsv](dependencies.tsv) the ten environment columns preserve each source directive's list with lowercase IDs. There are 1,634 distinct non-vocabulary article pairs before adding HIDDEN. `closure` takes their transitive union including requirements and implicit HIDDEN, excluding self. The graph is acyclic. FUNCT_3 (26) requests NUMERALS (30). A requirement activates a table (`.dre`), so this forward edge does not establish a proof dependency on T1 of article 30. The 24 vocabulary names outside the prefix occur in `mml.vct`. Do not import their entire articles on that basis.

Explicit item references span 1,021 article pairs. In [articles.tsv](articles.tsv), distinct_targets counts different foreign items cited anywhere in that article. cited_articles counts their source articles. TARSKI cites TARSKI_0 T1–T5 and S1. ZFMISC_1 D1 and T112 cite TARSKI_A T1. HIDDEN supplies primitive object, set, equality and membership. SEQ_2 names 16 articles in explicit references but has 84 in the conservative closure. Its D6 specializes COMSEQ_2's convergence predicate and D7 requires convergence at abstract line 95. Preserve the positive tolerance and the order of eventual quantifiers. Review implicit definitions, registrations, reductions and actual proofs even for articles with no explicit foreign citation.

### Membership identities

In the locked release, [HIDDEN A47](items-foundations.tsv) (source lines 44–45 including its binders) declares primitive membership with an object on the left and a set on the right. Its constructor is `hidden.R2`. [TARSKI A60](items-01-25.tsv) (100–113) refines membership for two sets and proves asymmetry using D2 and TARSKI_0:5. Its constructor `1.R2` refers back to HIDDEN in `prel/t/tarski.dco`. Both unnumbered rows have `-` in the `head` column. Recover their identities from the declarations and constructor files.

[PBOOLE D1](items-26-53.tsv) (125–129) defines a distinct pointwise predicate `40.R1`. Its exported formula in `prel/p/pboole.the` uses `hidden.R2` for the index condition and `1.R2` for the component comparison. The D1 row contains all three constructor references. Preserve the argument order (I, X, Y), (i, I) and (X.i, Y.i) respectively. The nonempty index assumption belongs to A76 (137–154), where XBOOLE_0:def 1 supplies an index for the asymmetry proof. D1 itself includes the vacuous empty case.

For [native correspondence](../first100.md#which-predicate-does-in-denote) target the [pinned](../first100.md#x-order-receipt) `core.in`, its coherent set restriction and a separate family root for `hidden.R2`, `1.R2` and `40.R1` respectively. The source keys locate evidence. Check each occurrence, its guards and its proof independently of these identifiers.

The exact token `1.T1` (TARSKI:1) occurs in the `citations` column of 148 rows across 32 articles in the four numbered item files. Count each row once. This locates explicit references for static typing and proof review. It neither measures all implicit uses nor establishes native coverage.

## Recalibration sample

Proposed reproducible selection. Sum D, T, S, unnumbered declarations, clusters, sethood, identifications, reductions and distinct foreign citation targets per article. Sort by score then published rank. In consecutive groups of 33/34/33 take the lowest and highest fractions of D/T/S rows whose formula constructors intersect the following candidate shared heads, breaking ties by earliest rank.

`1.D3,D5 2.D1–4 6.D12–13 9.D1–2 10.D1 13.D1 14.D1–2 17.D11–13 20.D2 23.D1 37.D1 57.D4 70.D2 89.D1–4 98.D1–3`

| Score band | Article | Source bytes | Matching rows / D+T+S | Index wall / CPU ms |
| --- | --- | ---: | ---: | ---: |
| 3–88 | XFAMILY | 3,000 | 0/3 | 1.03 / 1.03 |
| 3–88 | BOOLE | 3,379 | 8/8 | 1.04 / 1.04 |
| 90–168 | XREAL_0 | 26,993 | 0/2 | 6.08 / 6.08 |
| 90–168 | WELLORD1 | 48,996 | 63/63 | 13.20 / 13.20 |
| 169–1,697 | XCMPLX_1 | 29,465 | 0/235 | 15.99 / 15.99 |
| 169–1,697 | PARTFUN1 | 44,778 | 93/93 | 13.67 / 13.67 |

Single low-priority Python 3.14.4 pass over already extracted inputs, timing source and abstract checks, indexing and XML comparisons per article. Excludes startup, archive reading, shared dictionaries and table output. Constructor contact is a sampling proxy only. Even 0/3 for XFAMILY hides six unnumbered redefinitions and use of universal setness.

After X-ORDER and M1b, measure one dependency-ready whole article, then the other five without replacing failures. Record source/native size, shared and unique prerequisites, actual Base reuse, proof lengths, generalizations, author/review/repair time, cold/warm/edit verification and imports, CPU, peak RSS, tokens where available and open items. Count shared work once, then apply within-band mean unique cost to remaining articles. Keep incomplete times as lower bounds and report outliers separately. No throughput or cost reduction follows from indexing.
