# mizar-evo-mml

MML port for mizar-evo — selective migration of the Mizar Mathematical Library (GPL-3.0-or-later).

## Design principles

- The directory structure does NOT mirror MML's file layout. Content is organized by mathematical subject, following the structure of the Iwanami Dictionary of Mathematics.
- Each ported item carries a link to its source theorem in MML; that link is the traceability mechanism. Structural correspondence with MML is not maintained.

## Boolean sets pilot

The [pilot contract](doc/design/task_contracts/en/MML-PORT-PILOT.md) fixes subset A,
selective migration and GPL-3.0-or-later under owner decision
G-MML-PORT-PILOT-20261202. The [mathematical interface](mathematics/set_theory/boolean_sets/README.md)
owns the exact statements; [NOTICE](NOTICE) owns attribution and distribution policy.
No ported theorem is accepted until the contract's independent checking gate passes.

The Boolean sets pilot is governed by its [contract](doc/design/task_contracts/en/MML-PORT-PILOT.md), [source records](provenance/README.md), and [open correspondence obligations](doc/design/correspondence.md). No verified mathematical library is published yet.
