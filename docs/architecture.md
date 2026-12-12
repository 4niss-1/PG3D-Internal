# Architecture

`hook` composes the running system. Dependencies point downward:

```text
hook -> features -> ui -> game -> sdk -> il2cpp -> memory
                              -> core / unity
```

Layers may skip intermediate layers. `tests/architecture/suite.rs` checks upward
crate dependencies. `ui` receives unloading as a callback and releases the config
lock before calling it. Features consume snapshots and publish intent through
`game`, without importing hooks.

## Source ownership

| Directory | Responsibility |
| --- | --- |
| `src/core` | Pure policies, settings schemas and persistence |
| `src/unity` | ABI value types and math |
| `src/il2cpp` | Metadata lookup, exact overload resolution and invocation |
| `src/sdk` | Immutable bindings and game operations grouped by capability |
| `src/game` | Entity registries, snapshots and synchronized commands |
| `src/features` | Feature behavior and render consumers |
| `src/ui/menu` | One module per tab; automation has its own settings component |
| `src/hook/gameplay` | Hook installation, original callbacks and phase coordination |

Aim settings separate shared types, individual profiles and profile selection in
`config/aim`. Thirdperson separates scene discovery, visibility/restoration,
native animation context, visual pose, weapon rendering and camera orbit.

Unity calls, mesh baking and resource retirement run on the game thread. The
render thread consumes owned snapshots and publishes commands through locks.
`Scene` borrows identities for its current update; it does not root objects.
`ThirdPerson` owns retained visual resources and clears them on model replacement,
weapon changes and disable. `Drop` must not call Unity from an arbitrary thread.

Snapshots and thirdperson drawing run in the main camera's PreCull callback after
its final orbit transform. Native animation receives a scoped FPS/TPS override
only for the matching local control during the animation wrapper's LateUpdate.
The real camera mode and remote players are unchanged. Temporary view rotation
is restored before rendering; native solvers own their pitch limits and smoothing.

## Tests and tools

All tests live under `tests/<subsystem>/`. A `suite.rs` imports production modules
for portable behavior tests. `*_fixture.rs` runs an SDK adapter against a small
host fixture. Unit test bodies are kept outside `src`; explicit `#[cfg(test)]`
paths retain access to private module invariants without adding public test APIs.

- `tests/aim`, `automation`, `movement`, `visuals`, `math`, `world`: behavior and SDK fixtures.
- `tests/config`: serde compatibility and round trips in a standalone Cargo package.
- `tests/sdk`: native signature resolution fixtures.
- `tests/architecture`: dependency boundaries.
- `tests/tooling`: reference generator and compatibility checks.

Run `./scripts/test.sh` for all suites, or pass one subsystem such as `aim`,
`automation` or `tooling`. `fixtures` selects SDK fixtures; `combat` remains an
alias for `aim`. `./scripts/check.sh` additionally checks formatting, SDK binary
revision and declarations, generated references, Clippy and the Windows release
build. Portable tests require Rust and Python; the release build uses cargo-xwin.
The full check also requires the matching `PG3D-SDK` checkout; see
[SDK setup](porting.md#local-dump-setup) before running it on a fresh clone.

The host suites do not prove live hook ordering, rendering, object lifetimes or
server-side reward credit. Native behavior still requires a runtime smoke test.

## SDK references

Game metadata and its generator live in the separate
[PG3D-SDK](https://github.com/theremila/PG3D-SDK) repository. Its `dump/DiffableCs`
contains published declarations; `references/index.h` indexes the complete C++17
metadata references. Headers are not native wrappers or object layouts and are
never linked into this DLL. Field initializer values are omitted from both forms.

Clone it beside this project, or set `PG3D_SDK_REPO` to another checkout.
`python3 scripts/sdk_reference.py` delegates generation/checking to that repository.
Application binding contracts and expected binary hashes stay in `scripts/sdk_tools`;
compatibility checking rejects a metadata revision different from the application's.

See [porting.md](porting.md) for native evidence and version updates, and
[ui-flow.md](ui-flow.md) for Auto Play's game UI paths.
