# mizar-evo-mml

MML port for mizar-evo — selective migration of the Mizar Mathematical Library (GPL-3.0).

## Design principles

- The directory structure does NOT mirror MML's file layout. Content is organized by mathematical subject, following the structure of the Iwanami Dictionary of Mathematics.
- Each ported item carries a link to its source theorem in MML; that link is the traceability mechanism. Structural correspondence with MML is not maintained.
- MML serves as the specification and coverage reference — what a mature library contains, and in what dependency order. The corpus itself is written natively in mizar-evo's idiom rather than translated from MML's text.

## License policy

- Items migrated from MML are derivative work and stay GPL-3.0, labeled as such.
- Content that must be MIT-licensed is created by re-formalization only: the theorem's facts are restated and the definitions and proofs are made originally. Migrated content is never relabeled.
