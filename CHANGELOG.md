# Changelog

This changelog records the changes made by the `4niss-1/PG3D-Internal` continuation relative to the original [`theremila/PG3D-Internal`](https://github.com/theremila/PG3D-Internal) foundation. It distinguishes new work in this continuation from systems inherited from the original project.

Baseline: original upstream `main` at [`9320bc35`](https://github.com/theremila/PG3D-Internal/commit/9320bc35ac578e1e91eb2390fb750b9fb2f462d7).

## v0.2.0 (unreleased) — Weighted Silent Aim Hitbox Selection

### Aim

- Added per-profile weighted hitbox selection for Silent Aim and Ragebot, with independent Head, Chest, Stomach, and Legs weights.
- Applied enabled-hitbox, sample, visibility, FOV, and positive-weight filtering before weighted selection.
- Preserved legacy configuration compatibility with default weights of Head 2, Chest 80, Stomach 10, and Legs 8.
- Captured the selected target once per synchronous multi-shot emission burst so repeated bullets use a stable selection and the configured follow-up target.

Runtime behavior still requires compilation and live-game validation against the supported game revision.

## v0.1.0 — Initial community pre-release

### Continuation and attribution

- Continued development from the original PG3D-Internal repository, preserving its history, MIT licensing, and original author attribution.
- This is an evolution of the existing codebase, not a ground-up rewrite. The original gameplay and rendering systems remain the foundation.

### New Cosmetics workflow

- Added an integrated Cosmetics tab to the existing ImGui menu.
- Added a local PNG skin library with importing, ordering, processing options, batch option application, and PNG export.
- Added import of existing locally registered skins, with read-only registry inspection.
- Added texture-based duplicate detection and safer skin ID allocation.
- Added a rotatable 3D skin preview and improved skin-atlas processing, including confidence-based arm-width detection.
- Added merge-aware registry application that preserves existing local entries and reports the changes before applying them.
- Kept the workflow local: it operates on local files and the local game registry rather than cloud services or game-server APIs.
- The skin-atlas processing work is adapted from and credited to [mof-22/PG3D_skin_importer](https://github.com/mof-22/PG3D_skin_importer); see `THIRD_PARTY_NOTICES.md`.

### Platform and build improvements

- Added a documented native Windows x64 MSVC build path alongside the existing Linux cross-build workflow.
- Added a PowerShell helper for the native Windows workflow.
- Expanded setup and porting documentation for native Windows and Linux/Proton use.
- Kept Lancet as an optional external injector for the repository helper workflow. On Windows, users can use any compatible 64-bit injector that supports LoadLibraryA; no injector executable is included in this project's releases.

### SDK maintenance and diagnostics

- Refreshed the pinned game metadata revision and selected SDK contracts against the matching game dump.
- Updated selected player, input, camera, firing, raycast, projectile, and Unity visual-rendering bindings where the target metadata supported the change.
- Added runtime diagnostics for player-model bindings, visual SDK resolution, and the aim data/render pipeline.
- Added a Unity compatibility audit and corrected a false-positive finding about the available mesh-baking overloads.
- These updates are targeted maintenance; they do not imply that every game binding or feature has been verified in a live game session.

### Tests, tooling, and documentation

- Expanded SDK fixture coverage, including projectile and multi-shot contract tests.
- Added tests for the Cosmetics skin library and preview-related behavior.
- Improved SDK compatibility tooling and generated-reference checks.
- Reworked the validation script so independent stages report separately and SDK migration findings remain advisory rather than being confused with build/test failures.
- Added third-party notices and expanded the README, architecture, and porting documentation.
- Refreshed the light and dark banner assets.

### Inherited foundation

The following systems predate this continuation and remain part of the inherited codebase. They are retained and maintained rather than claimed as newly introduced here:

- **Aim:** Legit and Ragebot modes, Silent Aim, Auto Fire, Auto Scope, projectile prediction, hitbox selection, visibility and team checks, Auto-Wall, minimum-damage settings, and weapon-category profiles.
- **Anti-Aim:** Configurable pitch and yaw behavior.
- **Weapon:** Multi Shot, Wallbang, No Spread, No Recoil, Instant Charge, Infinite Reserve Ammo, Criticals, and Anti-Barrier.
- **Player:** Air Strafe, Double Jump, Infinite Jump, Anti-Headshot, and status-immunity options.
- **Visuals and ESP/World:** Field-of-view and third-person options, player/team overlays, world categories, and related visual controls.
- **Automation:** Auto Respawn, Auto Play, matchmaking, and match-result/reward flow handling.
- **Miscellaneous:** Hit sounds, scope-sensitivity options, watermark, saved configurations, and DLL unload support.

### Compatibility and distribution notes

- The project targets a **Windows x64 DLL**, usable in native Windows and supported Linux/Proton workflows with an appropriate external injector.
- Releases provide the DLL and a SHA-256 checksum as separate downloads. No ZIP archive, configuration bundle, or Lancet executable is included.
- A successful compile, passing automated tests, or matching managed SDK declarations is not proof of complete runtime compatibility. Live testing against the intended game revision is still required.
