# Checklist

2. Card: `scene.capnp` for the types of `fs-core-engine-contract` (not written yet; compile with `capnp compile -o-`).
3. Card: the `ConnectionAudience` of an engine host comes from the real stamp type of `fs-core-connector` when it exists; then `FakeStamp` and `FakeEngineHost` of the kit are replaced by the real stamp and the host extension `fs-core-host-engine`.
4. Card: real input plumbing (pointer, keyboard, text input from the platform into `RawInput`, hit testing against real layout) behind `route_input`; the contract only fixes the routing rules.
5. Card (K2): a compositor head needs a row: an AI-run window always carries the AI mark; frame and AI mark are optional in `TrustedLayer` only for the empty layer.
