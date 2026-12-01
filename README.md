# mizar-evo-mml

MML port for mizar-evo — selective migration of the Mizar Mathematical Library (GPL-3.0).

## Design principles

- The directory structure does NOT mirror MML's file layout. Content is organized by mathematical subject, following the structure of the Iwanami Dictionary of Mathematics.
- Each ported item carries a link to its source theorem in MML; that link is the traceability mechanism. Structural correspondence with MML is not maintained.

## License policy

- Items migrated from MML are derivative work and stay GPL-3.0, labeled as such.
- Content that must be MIT-licensed is created by re-formalization only: the theorem's facts are restated and the definitions and proofs are made originally. Migrated content is never relabeled.

## Boolean sets pilot

The [pilot contract](doc/design/task_contracts/en/MML-PORT-PILOT.md) fixes subset A,
selective migration and L1 GPL-3.0-or-later for this dispatch.
The [subject interface](mathematics/set_theory/boolean_sets/README.md) owns the
exact statements; [NOTICE](NOTICE) owns attribution and distribution obligations.
No ported theorem is accepted until the contract's independent checking gate passes.
The [destination prerequisites](doc/design/pilot_prerequisites.md) explain the
required checker and library support; [run evidence](reports/MML-PORT-PILOT.json)
records the bounded readiness check and unavailable proof measurements.
