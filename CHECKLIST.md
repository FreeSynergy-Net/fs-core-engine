# Checklist

1. Card: `scene.capnp` for the types of `fs-core-engine-contract` (not written yet; compile with `capnp compile -o-`). It must exist before any engine runs in another process. When the layer is read from the wire, the reader must refuse a layer that has an AI mark, a safe zone or a prompt without a frame (today no constructor can build one), with a row.
2. Card: the `ConnectionAudience` of an engine host comes from the real stamp type of `fs-core-connector` when it exists; then `FakeStamp` and `FakeEngineHost` of the kit are replaced by the real stamp and the engine host crate of this repo. No client may hold `EngineDraw` itself, and `Compositor` comes only from a Verified stamp of the compositor identity.
3. Card: real input plumbing (pointer, keyboard, text input from the platform into `RawInput`, hit testing against real layout) behind `route_input`; the contract only fixes the routing rules.
4. Card: a compositor head needs a row: an AI-run window always carries the AI mark; frame and AI mark are optional in `TrustedLayer` only for the empty layer.
5. Card: `Cargo.lock` takes `fs-core-code` from a local patch until it is released; regenerate the lock from the index (lock-only head, lock-only row) before the landing CI.
