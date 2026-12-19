# mizar-evo-mml

A natively written mathematics library for mizar-evo, built with the Mizar Mathematical Library (MML) as its specification and coverage reference. Licensed under the MIT License.

## Design principles

- The directory structure does NOT mirror MML's file layout. Content is organized by mathematical subject, following the structure of the Iwanami Dictionary of Mathematics.
- Each item carries a link to its source theorem in MML; that link is the traceability mechanism. Structural correspondence with MML is not maintained.
- MML supplies the mathematical reference and the published order for coverage. Write new definitions and proofs in mizar-evo. Develop them in mathematical dependency order.
- Definitions are rebuilt on mizar-evo's own mechanisms — templates, algorithmic definitions, and its inheritance structure — not transliterated from Mizar's idioms.


## Library construction and dependency discipline

- Build reusable definitions and their basic lemmas first. The G2 baseline retains every article in the fixed first 100. Track substantive items, justified specializations and reviewed omissions individually.
- Use one canonical definition for each mathematical concept where appropriate. Prefer genuinely reusable abstractions (templates, structures, inheritance and verified algorithms) over repeated specialized definitions or proofs. Do not force abstraction where it makes the mathematical interface or dependencies worse.
- Organize by mathematical subject, but distinguish the subject taxonomy from the module dependency DAG. Keep modules coherent and reasonably small. Put cross-theory results in modules that depend on the relevant theories, not in a foundational module merely because one of its objects occurs in the statement.
- Keep imports and re-exports as narrow as practical. Avoid a mandatory all-library prelude, broad facade imports in foundational modules, and unnecessary transitive dependencies. Keep implementation-only lemmas private; separate optional clusters, registrations, reductions, overloads and notation when the language's visibility rules permit. Preserve mathematical meaning and downstream visibility when optimizing imports.
- The small, stable, independently obtainable shared foundation and executable standard library belong to [mizar-evo-base](https://github.com/aabaa/mizar-evo-base), as approved in [Phase 4 Batch 19A Q6-3](https://github.com/aabaa/mizar-evo/blob/34ce7334ca03d3fa4f9d90aced431e5952d76b77/doc/design/spec_phase4_19a_decisions.md#q6--delivery-and-quality). Base Foundation owns shared elementary mathematics; Base Stdlib uses the same mathematical definitions. MML owns advanced mathematical theories and must not create a competing definition or introduce a Base-to-MML dependency. Exact module placement follows actual dependencies and consumer needs. Use the [reviewed 2026 Base pin](doc/design/first100.md#x-order-receipt) for the subset predicate. Check each extension separately.
- Keep the ordered first-100 original-MML article coverage inventory in MML. Reconcile existing foundational drafts and reference mappings against Base before transferring ownership; preserve provenance, proof status and historical records. Count Base-covered items only once with actual verification evidence. No source move, proof acceptance, or coverage credit is implied by this documentation change.
- Keep global theorem discovery separate from import visibility and proof execution. Use the processor's dependency analysis, policy checking and import optimization as they become available; do not invent replacement semantics or treat a tool that is only specified as implemented. Use the existing module graph and verification results for reviews until those facilities are ready.
- Preserve source provenance for reference-derived concepts and results (MML version and stable article/item identifier or link). For new supporting material without a corresponding MML item, record that it is original rather than inventing a correspondence. Preserve the license policy below: native re-formalization is not textual translation, and derivative samples must not enter the MIT corpus.
- Distinguish drafted definitions/statements from mechanically accepted ones. Verify against the actual mizar-evo revision; record unsupported features and blockers without weakening the mathematical statement, inventing syntax, introducing unproved assumptions or counting a parser-only check as a proof. Do not make an unrelated processor capability gap a blanket stop for independent library design.

## First 100 articles

The [native library study](doc/design/first100.md) explains scope, prerequisites, candidate Base ownership and evidence needed for G2. The [source inventory](doc/design/first100/README.md) records the published order and item locations. The [X-ORDER handoff](doc/design/first100.md#x-order-receipt) fixes scope and counting rules for the pilot. The [inclusion pilot](reports/inclusion.md) covers parts of TARSKI, XBOOLE_0 and XBOOLE_1. The [TARSKI follow-up](reports/tarski-r7/README.md) records the full attempt, six items checked together and the remaining blockers. No full article has been credited.

先頭100記事の[調査と設計方針（英語正本）](doc/design/first100.md)と[原典の順序・項目表](doc/design/first100/README.md)を参照。[包含関係の先行移植](reports/inclusion.md)では3記事の一部を検査し、XBOOLE_1:1 の厳格検証が通りました。記事単位の完了は0件です。

## Review and improvement workflow

Development proceeds on mathematical concepts and their real prerequisites. At the owner's request, review the current repository and register actionable improvements in GitHub Issues rather than maintaining a duplicate review backlog or rewriting active work. Check existing open issues before adding another.

Reviews focus on mathematical correctness and statement fidelity, canonical definitions and abstraction, dependency direction and import closure, exported interface and automatic-reasoning footprint, proof duplication and provenance/license separation, and actual verification status. Use concrete file/item references and distinguish observed defects from design suggestions or unverified risks. For each actionable finding, state the problem, a minimal proposed correction and a checkable completion condition; link related issues when necessary. Processor limitations are reported separately to the processor's existing TODO workflow, rather than being hidden by library workarounds. Avoid mandatory recurring audits, arbitrary quotas and unnecessary administrative gates.

### Research evidence

For significant results such as a statement mismatch, an import failure or a change in verification cost, reuse the existing issue or PR. Add only missing details from the [research agenda](https://github.com/aabaa/mizar-evo-research/blob/main/research-agenda.md). Identify the article or item, whether it is native or migrated, the tested revisions, input, command, conditions, results and limitations. Cross-link the MML report with the corresponding processor report and any subsequent fix. When before/after runs are available, use the same input and record both full commit SHAs and any differences in conditions. Use stable source references that respect the license policy below. No separate research backlog or retrospective rewrite is needed.

## License policy

- This repository is MIT-licensed: the corpus is written natively (re-formalization — theorem facts restated, definitions and proofs made originally), so it is original work.
- Material migrated from MML is derivative work under GPL and is NOT part of the MIT corpus. A migrated sample kept for measurement or reference must live in a clearly marked area with its GPL labeling intact. See [NOTICE](NOTICE) for the historical Boolean sets pilot and its retained attribution.
