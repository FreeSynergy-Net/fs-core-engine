# Changelog

Version = tag; all crates of the workspace carry the same version.

## Unreleased

- Renamed after the tree rule (the root crate is named like its repo): the contract crate `fs-core-engine-contract` is now `fs-core-engine` (named like the repo, as `fs-core-os`; library `fs_core_engine`, directory `crates/fs-core-engine`); the test kit stays `fs-core-engine-kit` beside it. Real engines are their own repos `fs-engine-<name>` that implement it. No alias, no re-export of the old name. Behaviour unchanged. Written with AI help (Claude Sonnet 5.5).

## 0.1.0

- **Changed (requirement): `fs-core-engine` requires `fs-core-code` 0.4.0.** One code version in the graph of the compositor and the registry crates (two crates named `fs-core-code` in one graph broke `SceneCode: ErrorCode`). Until the index carries 0.4.0 the CI resolves it through `.fs/ci-patch.toml` (the registry repo at a pushed sha); `Cargo.lock` is removed and is made from the index once 0.4.0 is on it. Written with AI help (Claude Sonnet 5.5).
- **Added (new repo fs-core-engine, skeleton).** Empty workspace, rules files, licenses. Written with AI help (Claude Sonnet 5.5).
- **Added (new crate fs-core-engine): the ONE engine draw contract.** The scene of one window (`Scene`, `Node`, bound displayed values only), its `TrustedLayer`, the engine draw port `EngineDraw` (`capabilities`, `draw`, `deliver_client`, `deliver_trusted`, and the new `forget(target)`), `route_input` and the refusal codes under the key prefix `core-engine-error-`. History: moved and renamed from the crate `fs-core-compositor-scene` of the repo fs-core-compositor, branch main, head 9a73a6f2 (git history cannot cross repos; the old crate is removed there). Depends on `fs-core-code` only (the `Coded`, `ErrorCode`, `Param`, `message_key` of the new core; no `fs-kernel-*` anywhere, row `no_old_family`).
- **Added (EngineDraw): `forget(target: DrawTarget)`.** The engine drops the queues and the state of that target; afterwards `deliver_client` and `deliver_trusted` answer empty. Forgetting an unknown target is a no-op; forgetting one target never touches another. Rows in the kit.
- **Added (conformance row E1, depth).** An unnamed block as a child of a named root, or inside a list slot, is refused as `block-unsupported`; the reference engine walks the whole tree, and a root-only engine fails E1 by name.
- **Added (window block names): `STATUS_LINE`, `MENU_BAR`, `MENU_ENTRY`.** One spelling of the three block names of the program window for the compositor and the engines; no closed list, the contract checks none of them. Written with AI help (Claude Sonnet 5.5).
- **Added (key name spelling, documented and pinned by rows).** `KeyName` is a kebab name; the one owner of the key spelling (modifier order, key word) is `is_spelled` of `fs-core-door-keys` (the doc points at it, no second statement of the rule); typed text is `TextInput`, never a key. Written with AI help (Claude Sonnet 5.5).
- **Changed (breaking, same wave for every consumer): `Gesture::Key(KeyName)` becomes `Gesture::Key { key, repeat }`.** `repeat` is true for the automatic repeats of a held key, so a host acts on the first press only for a destroying shortcut (a held key must not fire it again and again). `route_input` passes the marker unchanged (row). Written with AI help (Claude Sonnet 5.5).
- **Added (new crate fs-core-engine-kit): the fakes of the contract, dev-only.** `FakeEngineDraw` (with `forget`), `FakeEngineHost`, `FakeStamp`, `HostConnection`, with their scan and mutant rows and a graph row (the kit depends on the contract only; it is never a normal dependency of a product crate). Written with AI help (Claude Sonnet 5.5).
- **Changed (AI help, Claude Sonnet 5.5): the two crates can be published.** `fs-core-engine` and `fs-core-engine-kit` say `publish = ["freesynergy"]` (the kit is a dev dependency of the engines, so it must be on the index too; it is never a normal dependency).

