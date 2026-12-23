# Porting the SDK

Start with the [refreshed PG3D-SDK reference index](https://github.com/4niss-1/PG3D-SDK/blob/game-revision-update/references/index.h). Each header retains managed declarations, owners, attributes, source lines and field offsets from the matching game revision. These are C++17 metadata descriptors, not native object layouts or callable wrappers. A declaration match does not prove equivalent gameplay behavior.

## Local dump setup

The dump, references and generation tools live in their own repository:

```sh
git clone --branch game-revision-update https://github.com/4niss-1/PG3D-SDK.git ../PG3D-SDK
git -C ../PG3D-SDK checkout e933d6e5491e6577578110c0263169e5ed443628
./scripts/check.sh
```

For a different location, set `PG3D_SDK_REPO` to that checkout (relative paths are
resolved against this project's root). Portable tests and the DLL build do not
need the metadata checkout. The full check validates application contracts against
its `dump/DiffableCs` and delegates reference verification to its generator.

The application's `scripts/sdk_tools/revision.json` records the same game binary and
metadata hashes as the `game-revision-update` snapshot. That establishes which dump
was used for the current binding pass; it does not prove that every old resolver still
has equivalent behavior. Migrate bindings deliberately, checking declaring type,
staticness, return type, parameter types and native behavior. Keep uncertain bindings
optional rather than substituting guessed offsets. The Cosmetics tab does not consume
these game declarations. Published declarations omit field initializer values;
original raw dumps remain local and untracked. See the metadata repository README for
its import and provenance details.

## Boundaries and ABI

- `il2cpp` owns metadata, reflection, invocation and GC handles. `sdk` owns game/Unity bindings. Hooks own scheduling and configuration. UI consumes owned snapshots and never dereferences managed objects.
- All managed invocations and scene-object reads happen on Unity's main thread. A successful `thread_attach` does not make Unity methods safe on a render thread.
- `Object`, `Class`, `Method`, and `Field` are borrowed pointers, not Rust references. Resolve immutable metadata once. Fetch scene instances afresh; retain a managed object across callbacks only with a GC handle and release it during teardown. Unity objects can be destroyed even while their managed wrapper survives.
- `api.invoke` passes reference arguments directly as object pointers. Value arguments are pointers to their exact managed payload; `ref`/`out` require the correct level of indirection. Static calls use a null receiver. `invoke_checked` reports exceptions, not completion of asynchronous UI/network work.
- Hook function signatures are the native ABI, not the C# signature. Check injected methods, hidden return buffers, value layouts, trailing MethodInfo and generic sharing against the actual binary. Never guess a bool, float, enum or struct argument from arity alone.
- Prefer parameter-checked `method_with_signature`. Existing name/arity-only bindings remain legacy and must be checked against the listed overloads. The current helper enumerates overloads and parent classes and matches parameter types. It does not validate return type or staticness; the verified contracts cover those declarations separately.
- `Option` means unavailable: skip the feature and report its status. Do not substitute guessed offsets or assume an optional invocation succeeded. Some older SDK modules still have fallback offsets; review those explicitly on every update.

## Updating the game version

1. Record hashes of `GameAssembly.dll` and `global-metadata.dat`; import the matching Cpp2IL declarations into the separate `PG3D-SDK` repository.
2. Run `python3 scripts/sdk_reference.py`. Open `PG3D-SDK/references/index.h` to locate the assembly and header. Inspect declaring types, static/instance modifiers, return types and all parameter types for each changed binding. The generated declaration source line and dump location let you navigate both ends.
3. For renamed symbols, use declaring-class shape, field types, call graph and distinctive constants to recover the behavior. Update the source resolver and repeat native analysis; an old RVA is evidence only and must never become a fallback address.
4. Resolve fields by metadata name and exact type. A first match by field type can be ambiguous. Confirm the owning instance and its lifecycle in the live game.
5. Run `bash scripts/check.sh` with the matching SDK checkout so both metadata stages can run. Without that checkout, those stages are warnings rather than evidence of compatibility. Test runtime behavior separately: compilation and pure tests cannot verify that a renamed game method still performs the intended action.
6. Verify ordinary modes and Battle Royale, scene unload, reconnect/kick, config reload, feature disable, and hook teardown. Never use raw pointers remembered from a previous scene.

## Refreshed SDK metadata snapshot (2026-12-21; reference only)

The separate [PG3D-SDK `game-revision-update` branch](https://github.com/4niss-1/PG3D-SDK/tree/game-revision-update)
contains a sanitized declaration snapshot generated from the installed game:

- `GameAssembly.dll`: `61a5daa379aaed302c2678c805e4f9e4c24c19b040d16166e2fff59999d0c46b`
- `global-metadata.dat`: `91a4353bd64d5d9df2501d13e7db8ccd41a39fee43b48bbfe163a2fe8d4ff3fe`
- Unity `6000.3.14f1`; IL2CPP metadata version `39`.
- Cpp2IL `2022.1.0-pre-release.21+58fc404ac503f4e512055cafc48c03088fc6e224`.
- 23,768 sanitized declaration files and 563,309 generated declarations.
- Generated `2026-12-21T18:08:02Z`; the published raw dump remains excluded.

This metadata refresh is a versioned reference baseline, not proof of runtime
compatibility. `scripts/sdk_tools/contracts.json` records the declarations currently
tracked by the application, including legacy entries that still need review. Each
resolver must be checked against the matching declaration and its native/live-game
behavior before the associated feature is called compatible. The local Cosmetics tab
uses file/image processing and local registry access, so it does not require these
IL2CPP bindings.

## Previous binding revision (2026-12-12)

Binding baseline binary: `3810927108fa5ea4904be67753d527723e32916c2060eaa94896c1f0816d1dd4`.
Binding baseline metadata: `75ec3914b63d42e7eadd304789e5e8985f53be06acd1caa2511afa82511ac729`.
The historical SDK contained 23,707 declaration files. Native addresses in
this section describe their explicitly named historical revisions and must not be
assumed valid for the refreshed metadata snapshot.

Fields were matched within their declaring types using layout, staticness and
type signatures. Renamed method contracts retain their exact current declarations
in `scripts/sdk_tools/contracts.json`. Ambiguous attack methods were identified
through the native dispatcher and its WeaponSounds flag branches; matching arity
alone was not used to select them.

| Binding | Current RVA | Native evidence |
| --- | --- | --- |
| FPS predicate | `0xA745B0` | Control mode at +0x38 equals FPS (1) |
| TPS predicate | `0xA78020` | Same mode equals TPS (2) |
| Scope sensitivity | `0x9728D0` | Base sensitivity multiplied by the scope factor |
| Scope factor | `0x972200` | Weapon override and scope-mode factors |
| Equipped weapon | `0x20B1250` | Selects ordinary or alternate weapon getter |
| Bullet layer mask | `0x208A870` | Native layer-name queries and 0x7FFFFFFB mask |
| Spawn protection | `0x209E890` | Player flag +0x8D1 and shared protection setting |
| Projectile force | `0x2246A80` | startForce +0x64 with weapon and force multipliers |
| Bullet emission | `0x20A4100` | Native bulletBreakout/bulletSuperBreakout queries |
| Ballistic emission | `0x20B79E0` | Calls BallisticBulletsController.CreateBullet |
| Railgun emission | `0x2060070` | Railgun branch of native attack dispatcher |
| Shocker emission | `0x20341B0` | Shocker branch (+0x58C) |
| Orbital emission | `0x209EE60` | Orbital branch (+0x20C) |
| Dash emission | `0x20B9D30` | Dash branch (+0x348) |
| Storm emission | `0x203A620` | Storm branch (+0x39C) |
| Flame emission | `0x205B6A0` | Flame branch (+0x414) |
| Wallbreak effect query | `0xA1D360` | Local effect-manager query with effect enum 33 |
| Ballistic FixedUpdate / StartBullet | `0x2284B10` / `0x2284EE0` | Current metadata entrypoints; value arguments remain indirect on Win64 |

Metadata compatibility and host tests do not establish live gameplay correctness.
Smoke-test Aim, thirdperson, respawn, match transitions and native shot credit
before publishing a runtime compatibility claim.

## Verified scope calculations

Static analysis of GameAssembly SHA-256 `cad26155732b1b4226462a0bb81ab2f73485e42cca0346d8a70369aac5c48644`:

- `BaseCamera::丛丟上东丕丁丄丑丐() -> float`, RVA `0x912A20`, returns base sensitivity times the scope factor. `丁丕丟万丞丑丏七丘() -> float`, RVA `0x9121F0`, returns the factor, including the active weapon override. The hook divides out that factor only for the local camera; it never changes weapon settings.
- `WeaponSounds.scopeMovementSpeed` drives scope drift; it is not walking speed.

## Automation lifecycle

Auto Play uses distinct mode selection, map selection, search, results exit, lobby opening and recovery steps. Map labels come from the selected mode’s native map-model list, using virtual dispatch for localized names. Uninitialized or pooled tabs do not discard the catalog; it refreshes while the configuration menu is open. Selection calls `GMHMapTab.OnClick`; there is no assumption that a map number is a scene ID or an array index. Tournament selects Random Mode + Map through its own selector, then uses the active GMHCustomViewTournament.U_ToBattle handler. Its custom view does not populate GMHMainView’s classic selected-mode model; readiness must use the active custom view rather than requiring that model. Names are localized and can change with game language; an unavailable saved name stops search rather than silently choosing another map. The old numeric `play_map` config is intentionally ignored; select a named map once after migration.

The initial action has no artificial wait. Failed operations and asynchronous requests have retry/watchdog intervals to avoid issuing matchmaking commands every frame. Failure callbacks are associated with the current connection and cleared before each fresh search; a visible shared reconnect panel alone never triggers cancellation. Native input callbacks can occur several times per rendered frame; the dispatcher processes each Unity frame once and suppresses recursive invocation.

After a respawn request, cursor restoration waits for a hidden respawn window and a live local-player update. It writes Unity lock/visibility after local-player Update and updates saved menu state. A later player update must still observe the lock before restoration is acknowledged. It never borrows a CursorLocker: native analysis shows SetState overwrites that locker's previous-state snapshot and Release restores it. Leaving a match cancels the pending restore. This prevents the old five-frame window from expiring before respawn actually completes; runtime validation of the game's cursor ownership remains necessary.

## Respawn input context

A null RespawnWindow singleton means hidden (`Some(false)`); missing bindings and
failed invocations remain unknown (`None`). Context 14 is Interface. The restore
path requeues the previous gameplay context and flushes action maps rather than
rewriting the enum field. The production SDK fixture covers null/hidden/error
states. Verify cursor ownership and mouse rotation during a real respawn.

## Auto Play: persistent menu objects are not connection state

Scene classification prioritizes a confirmed match over a still-active hub/lobby object. A visible connection panel without a matching failure callback is treated as Connecting, where no matchmaking command is issued. Opening the mod menu during either state does not select game modes or open the hub. This prevents the search watchdog from starting another connection over an already loaded match.

The NetworkStartTable controller is shared with the pre-match briefing. Leaving requires a visible finished root, a hidden `startInterfacePanel`, and an active standard/siege/dungeon end panel. A briefing or an unknown panel state never authorizes leaving. Auto Play transition events bypass per-frame diagnostic throttling so Mode/Map/Start are all recorded instead of losing the latter two inside the two-second throttle window.

## Additional action and world modules

`actions.rs` binds only the native zoom handler for Auto Scope. Quick Reload/Swap and their animation-state handles were removed. Hook unload still requests Auto Scope cleanup through the native-input main-thread callback; a worker waits for acknowledgement and defers ejection if the callback is unavailable.

`world.rs` binds PetEngine, TurretControllerScene, TurretController, BonusPickup and PickUpObject Update hooks. Observations store owned positions/velocities/health/path/name data, not dereferenceable managed pointers. A bounded 512-row registry expires unseen data after 300ms for rendering. No scene scan is added. Nonhuman targets use their aim collider center when exposed; unavailable current health is not rendered as a fabricated full bar. PickUpObject covers BR loot and inherited pickup objects.

`navigation.rs` uses actual category views and mode tabs. The relevant live menu exposed category mode IDs `[39]`, `[1,2,4,3,5,7,6]`, `[21]`, `[22]`, `[27]`, `[20]`, `[30]`, `[25]`; its selected model was null on the category screen. All eight category views referenced the models in that list. GMH IDs must not be confused with gameplay IDs: Deathmatch is menu 2/gameplay 0, Team Fight menu 1/gameplay 2, Tournament menu 39/gameplay Competition 35. A cached selected model without an active selector/custom view never authorizes Battle. Category selection uses the normal view callback so game locking and reward checks remain in its control. Tournament requires the loaded custom view to be exactly GMHCustomViewTournament before U_ToBattle; Classic requires an active enabled UIButton and calls its OnClick. Unsupported/unavailable mode paths stop instead of launching another mode.

Prediction now solves the earliest bounded ballistic intercept including gravity and a capped 350ms acceleration horizon, with later motion at the resulting velocity. A forward-integrated projectile regression checks the result. Unknown/unreachable solutions return the raw point instead of manufacturing a hit. Nominal weapon damage is not guaranteed actual server damage; defensive modifiers and wall attenuation still affect shot estimates.

## Match result processing

`HandleContinue_GoToLobbyButton` exits to the lobby directly; it does not wait for
reward processing. `ResultsSdk` observes rewardFullScreenButton, OkNoAdsButton,
the current RewardWindowBase and final Continue_GoToLobbyButton. It advances only
through visible enabled UI controls. Hidden reward UI plus enabled Continue is
the exit condition; missing observations never authorize exit. Validate both the
result sequence and credited XP/keys after game updates.

`TournamentResultsView._continueButton` is a UIButton component, distinct from
NetworkStartTableNGUIController.Continue_GoToLobbyButton. Clicking it advances
Tournament reward presentation; it must never be replaced with direct lobby exit.
Scope hook installation is logged separately from value compensation. An enabled
setting alone does not establish that its native hook was installed.

Tournament result handling prioritizes reward acceptance and advancement over its own Continue button. An active reward window keeps result processing active after end panels hide. Unknown reward-window visibility blocks navigation.

Progression screens are layered. `UniversalRewardView` is the foreground claim dialog; Progress Reward is its localized title `UniversalRewardView_Title_ProgressRoad`, not the underlying ProgressRoadView. The modal's own collectButton visibility gates `U_CollectButtonPressed()`. No component type or language-specific caption is required for this handler.

The room table after rewards is not a request to replay the current room. Only after observing results or the progression-reward flow in the current room, and with `finishedInterface == false` and `startInterfacePanel == true`, Auto Play waits for reward/progression overlays to close, then invokes the table's normal Quit/lobby handler `HandleContinue_GoToLobbyButton`. Only after the lobby appears does it prepare a new search.

The result-exit marker survives reward/progression screens, but is cleared on lobby, hub, or disabling Auto Play. A fresh match table or reconnect without observed results never authorizes Quit.

After a claim modal closes, active `ProgressRoadPointInfoView` advances through its normal `Hide()` callback. Once native animation is finished and `get_AnimatedProgress() >= get_TargetedViewProgress()`, `ProgressRoadView.U_Back()` completes the road. Unknown modal/progress state blocks underlying navigation.

Reloading at a progression reward page restores the pending result-exit marker from that observed reward flow. A bare fresh-match table still never authorizes Quit.

## Auto Play binary revision

Automation bindings were ported against GameAssembly SHA-256 `c0ff64bee5f9b12f5005e964b020f438c1dbf4266b0bdaf4a676c20ae1bd4eac` (2026-11-30). The preceding `cad26155…` dump contains obsolete obfuscated singleton, hub model, input and reward symbols. Do not reuse their names or RVAs for this revision. The mode-hub enum values and serialized UI field names were checked against the fresh dump; this does not establish runtime correctness. The following section records the subsequent player and weapon port.

## Player and weapon revision (2026-11-30)

The non-automation SDK now targets the same `c0ff64be…` binary as Auto Play. `scripts/sdk_tools/contracts.json` records exact declaring files and full managed declarations for the recovered view, animation, damage, renderer, projectile and scope methods. `scripts/check_sdk_compatibility.py` checks these contracts, obsolete obfuscated literals and installed binary hashes before the build. These checks detect stale bindings; they do not prove gameplay or animation behavior.

Native recovery evidence for this revision:

- `FirstPersonControlSharp.丏万丂丁丈东丙丞万` at `0xA61260` compares the camera-mode field at `+0x38` with FPS (`1`). `万专上丕业丅万丌丑` at `0xA5B050` compares the same field with TPS (`2`). The existing animation-only hook scope remains unchanged.
- `Player_move_c.丒丞丛丗丅丙丆丝丈` at `0x20331B0` dispatches between the normal equipped-weapon getter and the mech-weapon getter using native mech-state flags. `WeaponSounds.丄丏丄丕且不丅丄一` returns the renderer array used by thirdperson.
- `Player_move_c.丟丟丁专丄丁丕三丈` at `0x207A4E0` computes a mode-dependent physics mask. Native aiming/raycast routines at `0x1FF85A0`, `0x200DCC0` and `0x20491C0` call it. A missing mask causes our visibility trace to reject queries, which disables visibility-filtered targeting.
- Native incoming damage at `0x2061230` checks `与丟世丑专一丞丗上` (`0x2016380`) before continuing. This getter reads the player's protection flag and the shared protection setting. The separate temporary protection field remains metadata-resolved at `+0xC19`.
- `RocketSettings.世上丏丁专专丅万一` at `0x22068E0` calculates launch force from `startForce` (`+0x64`) with weapon overrides and modifiers. The other zero-argument float getter at `0x2206BD0` reads `lifeTime` (`+0x5C`); matching return type alone would select the wrong calculation.
- `BaseCamera.上丛丕且且丅丅世丕` at `0x9288C0` multiplies base sensitivity by the scope factor. `丙丄不丌丏丏丑三世` at `0x928ED0` calculates that factor, including weapon overrides.

SDK initialization logs whether view rotation, visibility mask, protection, firing input, animation, weapon rendering, network angles, damage and projectile bindings resolved. These are resolution checks, not claims that a match has been tested. `GameObject.GetComponent(System.Type)` now selects its exact overload for firing input.

Generated SDK references omit field initializer values: declarations and storage
offsets are sufficient for binding work, while opaque embedded constants may
contain material that should not be republished. Enum values remain available.

## Multi Shot

The old `isBurstShooting/countShootInBurst` override scheduled a burst rather than
a simultaneous pair. The subsequent `isShotGun/countShots` override affected only
ordinary bullet paths and excluded Prototype and other railguns. Both overrides
have been removed.

The current implementation hooks accepted native emissions, after input/cooldown
selection, and calls the original trampoline up to the configured count in the
same callback. The shared thread-local emission scope bounds repeats across nested
paths; native emissions do not call the detour again. Native weapon flags and
pellet counts are not changed. The installed hooks are logged, and Aim checks
enabled hook capabilities.

Bindings for binary revision `c0ff64be…`:

| Path | Player_move_c method | RVA |
| --- | --- | --- |
| Ordinary bullets | `与丁丄丝丂丒丐丘丘(WeaponSounds)` | `0x20121D0` |
| Alternate bullets | `下丂下丙下丏东丞上(WeaponSounds)` | `0x2001070` |
| Railgun / freezer | `丛丏丂丞丏丗丂丂丆(WeaponSounds)` | `0x205DC40` |
| Shocker | `丑不丂世七丟丁下世(WeaponSounds)` | `0x202AD10` |
| Charge orbital | `丙丘丕丝且丒丌且丐(WeaponSounds)` | `0x20583B0` |
| Dash | `丏丙丟丁丌丂万丅丗(WeaponSounds)` | `0x201AA60` |
| Snow storm | `一万七丟世丛丘丑丗(WeaponSounds)` | `0x1FC9370` |
| Flamethrower | `丂丙不丌丝丒不丞丒()` | `0x1FD7360` |

Rocket creation lives inside `丈业丈丏丐丈丑与丈.MoveNext`, RVA `0x20887E0`.
Every native loop iteration creates a distinct rocket through the pooled factory
at `0x2071990`, then assigns WeaponContainer/charge context, runs native setup and
registers the rocket for launch. Calling the factory alone twice would leave the
second object without those later steps; cloning a Rocket could also copy its
PhotonView identity.

The iterator hook preserves its first native prefire wait (state zero). During
emission it temporarily multiplies `countInSeriaBazooka` by the configured
Multi Shot count, zeros
`stepTimeInSeriaBazooka` and `bazookaDelay`, and calls MoveNext once. Native branches
at `0x2088A3D` and `0x20898FC` otherwise yield between constructions. A GC handle
protects the weapon until its parameters are restored. Native counts outside
1..=32 are left unchanged; multiplied series are bounded to 320 rockets. Existing
multi-rocket series are scaled and emitted together, rather than preserving their
original spacing.

Only local, live-player attacks are modified. Menu opening, unloading or a weapon
change can cancel a repeated synchronous emission. A pending initial rocket delay
continues under native coroutine ownership.

The former Two-Shot Kill setting is removed; old config values are ignored. The
legacy `double_tap` weapon setting maps to 2x Multi Shot when loading old configs.
Silent aim publishes a follow-up point on a different entity when the primary
hit is estimated to be lethal and Multi Shot is enabled. A thread-local second
emission flag selects that point during a repeated `dispatch_shots` call. Weapon
modifiers and silent camera alignment are reapplied before each emission. Rocket
volleys use their native iterator and do not enter that second-emission flag.
Damage estimates still depend on native modifiers and server behavior.

Host tests establish bounded dispatch, nested suppression, cancellation, unwind
cleanup, resource restoration and configuration compatibility. Runtime verification
must check actual hit credit and projectile launches; these tests do not establish
compatibility with every weapon or a newly added emission path.

## Wallbang

Local attack emissions temporarily enable bullet penetration, disable railgun and
slasher wall stops, and enable storm penetration. GC-retained scopes restore every
modified flag, including nested and Multi Shot calls.

The native effect query `丙一丒丄丂丈与东不.丑丛七与不丒丙丝丗`
(RVA `0x9F8F40`, effect `BreakOutAllWeapons = 33`) bypasses environment damage
attenuation in the shared hit processor (`0x2067B00`). The detour validates both
owner references and local ownership. Damageable piercing reduction is unchanged.
`Player_move_c.IsTargetBehindThickWall` is bypassed only for the local player.

Scoped physics filtering covers native attack rays and delayed BallisticBullet
callbacks. It preserves targets, breakables and shields, checks the Unity 6000
wrapper layouts and bounds, and excludes internal Aim/camera queries. Missing
bindings or failed classification preserve native hits. Aim uses full wall damage
for supported non-rocket paths, retaining barrier checks and the trace safety cap.

Rocket callbacks temporarily enable native `RocketSettings.throughWalls`, restoring
the exact retained settings component even after pool reset. This changes native
impact handling; universal physical traversal of solid-body rockets is **not yet
verified**, so Aim does not assume rocket penetration. No collider or Rigidbody
collision settings are changed. Live traversal and credited damage need a game test.
