# fs-core-engine

The FreeSynergy display engines: the parent of the engine host, the ONE engine contract and the conformance rows. Engines depend on this repo only; the compositor is the caller.

State of this tree (version 0.1.0): the draw contract and its test kit exist.

1. `fs-core-engine-contract`: the draw contract: the scene of a window (bound, displayed values only), its trusted layer and the engine draw port `EngineDraw`.
2. `fs-core-engine-kit`: fakes of the contract for tests and the conformance rows (dev-dependency only).

Nothing here is published yet (`publish = false`). Licensed under MIT OR Apache-2.0. Written with AI help (Claude Sonnet 5.5).
