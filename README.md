# mizar-evo-mml

A natively written mathematics library for mizar-evo, built with the Mizar Mathematical Library (MML) as its specification and coverage reference. Licensed under the MIT License.

## Design principles

- The directory structure does NOT mirror MML's file layout. Content is organized by mathematical subject, following the structure of the Iwanami Dictionary of Mathematics.
- Each item carries a link to its source theorem in MML; that link is the traceability mechanism. Structural correspondence with MML is not maintained.
- MML serves as the specification and coverage reference — what a mature library contains, and in what dependency order. The corpus itself is written natively in mizar-evo's idiom rather than translated from MML's text.
- Definitions are rebuilt on mizar-evo's own mechanisms — templates, algorithmic definitions, and its inheritance structure — not transliterated from Mizar's idioms.

## License policy

- This repository is MIT-licensed: the corpus is written natively (re-formalization — theorem facts restated, definitions and proofs made originally), so it is original work.
- Material migrated from MML is derivative work under GPL and is NOT part of the MIT corpus. A migrated sample kept for measurement or reference must live in a clearly marked area with its GPL labeling intact.
