<div align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="assets/banner-dark.png">
    <source media="(prefers-color-scheme: light)" srcset="assets/banner-light.png">
    <img alt="opezdolsense" src="assets/banner-dark.png" height="72">
  </picture>

  <p>Internal mod for Pixel Gun 3D PC Edition written in Rust with an in-game ImGui menu.</p>

  <p>
    <img alt="Rust" src="https://img.shields.io/badge/Rust-2024-1f2328?style=flat&labelColor=0d1117">
    <a href="LICENSE"><img alt="MIT License" src="https://img.shields.io/badge/License-MIT-1f2328?style=flat&labelColor=0d1117"></a>
  </p>

  <img alt="opezdolsense preview" src="assets/preview.png" width="800">
</div>

## Discontinued

This project is no longer maintained and will not receive updates for future game versions.
The repository stays public (unarchived) so you can still fork, star, or use it as a reference alongside [the refreshed PG3D-SDK metadata branch](https://github.com/4niss-1/PG3D-SDK/tree/game-revision-update).

## Features

- **Aim**: Legit and Ragebot modes, Silent Aim, Auto Fire, Auto Scope, projectile prediction, hitbox selection, visibility and team checks, Auto-Wall, minimum damage and lethal-hit follow-up targeting for Multi Shot. Global settings with per-weapon-category overrides.
- **Anti-Aim**: Pitch and yaw presets with configurable spin speed.
- **Weapon**: Multi Shot (configurable native attack emissions), Wallbang with full wall damage for attack rays, No Spread, No Recoil, Instant Charge, Infinite Reserve Ammo, Criticals, Anti-Barrier.
- **Player**: Air Strafe, Double Jump, Infinite Jump, Anti-Headshot and status immunities.
- **Visuals**: FOV adjustment and third-person camera with configurable distance.
- **ESP**: Players, teammates, pets, turrets, raid towers, campaign/raid mobs and pickups. Each category has independent colors, boxes, names, health bars where available, distances, tracers and range limits.
- **Automation**: Auto Respawn and Auto Play with mode selection, named maps for classic modes, and Random Mode + Map for Tournament. Match results and reward dialogs are handled before searching for another match.
- **Misc**: Configurable hit sounds with volume and preview, scope sensitivity reduction override, watermark, saved configurations and DLL unload.
- **Cosmetics**: Native PNG skin library, local registry import, per-skin processing controls (second-layer merging, eyeliner cleanup, limb source selection, arm-width correction and arm-top flipping), batch option application, skin ordering, PNG export, classic 3D preview, and merge-aware local registry application. No cloud or game-server APIs are used.

## Cosmetics workflow

The Cosmetics tab keeps its library and per-skin processing preferences in the active Wine/Proton prefix. It can import PNG files or read existing local skins from the game's registry, adjust and preview each skin, reorder entries, and export the processed PNG. Applying the collection first shows a merge summary and preserves existing local registry entries. Registry import is read-only; applying writes only the game's local skin/name registry values. No network or cloud-save functionality is included.

The atlas-processing options are adapted from [mof-22/PG3D_skin_importer](https://github.com/mof-22/PG3D_skin_importer); see [third-party notices](THIRD_PARTY_NOTICES.md).

## Controls

| Key | Action |
| --- | --- |
| `DELETE` | Toggle menu |
| `END` | Unload DLL |

## Build

Requires `rustup`, `x86_64-pc-windows-msvc`, and [`cargo-xwin`](https://github.com/rust-cross/cargo-xwin) on Linux.

```sh
rustup target add x86_64-pc-windows-msvc
cargo install cargo-xwin
cargo xwin build --release --target x86_64-pc-windows-msvc
```

Output: `target/x86_64-pc-windows-msvc/release/pg3d_internal.dll`.

## Usage (Linux / Proton)

Put the [`lancet`](https://github.com/theremila/Lancet) binary in the project root, start the game, and run:

```sh
./inject.sh
```

## Development

```sh
./scripts/test.sh aim
./scripts/check.sh
python3 scripts/sdk_reference.py
```

Tests are grouped under `tests/<subsystem>`. Generated SDK headers cover the full
Cpp2IL dump in [the refreshed PG3D-SDK branch](https://github.com/4niss-1/PG3D-SDK/tree/game-revision-update).
Clone the refreshed branch beside this project with `git clone --branch game-revision-update https://github.com/4niss-1/PG3D-SDK.git ../PG3D-SDK`, or set `PG3D_SDK_REPO` to its location.
The full check requires a matching local dump; see [SDK setup](docs/porting.md#local-dump-setup).
See [architecture](docs/architecture.md) for module and test ownership.

## License

[MIT License](LICENSE)
