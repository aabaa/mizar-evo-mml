# Destination prerequisites for the Boolean sets pilot

The frozen mathematical scope needs existing-spec implementation work in
`mizar-evo`, separately dispatched by its owner. This repository does not own
that work. References below are to destination revision
`b1375e1c8f873dc9f1961b7a48af72ff94c80832`.

1. **Normal membership proof checking.** `crates/mizar-driver/src/registry.rs:49`
   exposes `StageConfig::source_theorem`. Its checking adapter invokes scope
   resolution and the source equality checker at
   `crates/mizar-driver/src/frontend_adapter/checking.rs:134`.
   `crates/mizar-resolve/src/names.rs:7623` accepts builtin equality and returns
   `InvalidShape` for other builtin predicates, including membership;
   `crates/mizar-checker/src/type_checker.rs:10525` likewise admits only the
   equality atomic shape. The specified subset definition needs membership,
   guarded quantification, implication and local predicate unfolding.
2. **Checked library definitions and dependencies.**
   `crates/mizar-resolve/src/symbols.rs:7229` refuses native theorem payloads
   with imports or exports. Establish certified subject-library publication
   and consumption before claiming reusable imported results. The public
   executable also refuses filesystem builds at
   `crates/mizar-lsp/src/main.rs:32`; a supported normal library API may serve
   instead, once it checks the required mathematical language.
3. **Set construction obligations.** Existing specifications require functor
   existence/uniqueness (`doc/spec/en/10.functors.md`) and valid comprehension
   bounds (`doc/spec/en/13.term_expression.md`). Establish the needed foundation
   interface before providing empty-set/union/intersection definitions.

The fixed membership corpus adapter is insufficient: fixture identities are
restricted at `crates/mizar-test/src/runner/proof_verification.rs:410`, and
`crates/mizar-checker/src/source_set_term.rs:1359` rejects pre-conclusion proof
statements other than `let`. It cannot replace normal checking of this pilot.

After prerequisite 1, the first port gate remains subset transitivity plus
its missing-premise mutation. Service refusal does not establish invalid-proof
rejection. Do not write the remaining proof cases before that gate passes.

The [universe correspondence obligation](../../mathematics/set_theory/boolean_sets/README.md#open-obligations)
is separate: the specified set-only interface uses object membership quantifiers
already allowed by `09.predicates.md` and `14.formulas.md`. No language-intent
change has been authorized or inferred. Any needed intent change must return
to the owner; TARSKI_0:1 cannot be silently imported.
