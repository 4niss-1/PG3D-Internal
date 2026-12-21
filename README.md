<div align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="assets/banner-dark.png">
    <source media="(prefers-color-scheme: light)" srcset="assets/banner-light.png">
    <img alt="PG3D-Internal" src="assets/banner-dark.png" height="72">
  </picture>

  <p><strong>An unofficial, hobby-maintained modding project for Pixel Gun 3D PC Edition.</strong></p>
  <p>Written in Rust · Windows x64 DLL · D3D11 · Linux / Proton workflow</p>

  <p>
    <img alt="Rust 2024" src="https://img.shields.io/badge/Rust-2024-1f2328?style=flat&labelColor=0d1117">
    <img alt="Hobby maintained" src="https://img.shields.io/badge/Maintenance-hobby%20project-1f2328?style=flat&labelColor=0d1117">
    <a href="LICENSE"><img alt="MIT License" src="https://img.shields.io/badge/License-MIT-1f2328?style=flat&labelColor=0d1117"></a>
  </p>

  <img alt="PG3D-Internal preview" src="assets/preview.png" width="800">
</div>

## About

PG3D-Internal is an unofficial internal modding project for **Pixel Gun 3D PC Edition**. It is written in Rust and loads as a Windows x64 DLL, with an in-game ImGui interface. The project includes game/IL2CPP bindings, gameplay and visual modules, world observations, automation, and a local cosmetics workflow.

This repository is a continuation of the original project started by [theremila](https://github.com/theremila). The original work and attribution are retained; ongoing changes and maintenance are carried out here.

## Project status

**This project is not discontinued.** It is maintained as a personal hobby in my spare time.

That means development happens when time allows. There is no promised release schedule, response time, or guarantee that every feature will be updated immediately after a game patch. Compatibility work is ongoing, and changes to the game can temporarily break bindings or individual features.

The feature list below describes functionality retained in the codebase. It does **not** mean every item has been verified against the latest game version. Builds, automated tests, SDK metadata matches, and live in-game behavior are separate checks.

## Features

- **Aim** — Legit and Ragebot modes, Silent Aim, Auto Fire, Auto Scope, projectile prediction, hitbox selection, visibility and team checks, Auto-Wall, minimum-damage settings, and per-weapon-category profiles.
- **Anti-Aim** — Pitch and yaw presets with configurable spin speed.
- **Weapon** — Multi Shot, Wallbang, No Spread, No Recoil, Instant Charge, Infinite Reserve Ammo, Criticals, and Anti-Barrier.
- **Player** — Air Strafe, Double Jump, Infinite Jump, Anti-Headshot, and status immunities.
- **Visuals** — Field-of-view adjustment and a third-person camera with configurable distance.
- **ESP / World** — Player and teammate overlays, pets, turrets, raid towers, campaign and raid mobs, and pickups. Categories support independent colors and available box, name, health, distance, tracer, and range options.
- **Automation** — Auto Respawn and Auto Play, including mode/map selection and result/reward flow handling.
- **Miscellaneous** — Configurable hit sounds, scope-sensitivity override, watermark, saved configurations, and clean DLL unload.
- **Cosmetics** — Local PNG skin library, registry import, per-skin processing options, batch option application, ordering, PNG export, 3D preview, and merge-aware local registry application.

### Cosmetics workflow

The Cosmetics tab works with local files and the active game's local registry. It can import PNG skins or read existing local entries, process and preview them, reorder the collection, and export processed PNGs. Applying a collection displays a merge summary and preserves existing local registry entries.

Registry import is read-only. Applying a collection writes the selected local skin/name registry values. The workflow does not use cloud services or game-server APIs.

The skin-atlas processing work is adapted from and credited to [mof-22/PG3D_skin_importer](https://github.com/mof-22/PG3D_skin_importer). See [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md) for the applicable notice.

## Controls

| Key | Action |
| --- | --- |
| `DELETE` | Toggle the menu |
| `END` | Request DLL unload |

## Build

The project targets **Windows x64** and uses the MSVC target. On Linux, the supported cross-compilation workflow uses `cargo-xwin`.

### Requirements

- Rust toolchain via [rustup](https://rustup.rs/)
- The `x86_64-pc-windows-msvc` Rust target
- [cargo-xwin](https://github.com/rust-cross/cargo-xwin)

### Build commands

```sh
rustup target add x86_64-pc-windows-msvc
cargo install cargo-xwin
cargo xwin build --release --target x86_64-pc-windows-msvc
```

The release DLL is written to:

```text
target/x86_64-pc-windows-msvc/release/pg3d_internal.dll
```

## Running on Linux / Proton

The repository's `inject.sh` script uses [Lancet](https://github.com/theremila/Lancet). Place a compatible Lancet executable named `lancet` in the repository root, make it executable, start Pixel Gun 3D through Steam/Proton, and run:

```sh
chmod +x ./lancet
./inject.sh
```

The script expects the game process name `Pixel Gun 3D.exe` and the release DLL at the build path above. The injector is a separate tool and is not included in this repository.

## Development and validation

Run an individual test group while working on a subsystem:

```sh
./scripts/test.sh aim
./scripts/test.sh automation
./scripts/test.sh visuals
```

Run the full portable test suite:

```sh
./scripts/test.sh
```

Run the repository validation, including SDK compatibility checks, generated references, Clippy, and a Windows release build:

```sh
cargo fmt --all -- --check
./scripts/check.sh
```

The full validation expects the matching [PG3D-SDK](https://github.com/theremila/PG3D-SDK) checkout beside this repository:

```sh
git clone --branch game-revision-update https://github.com/theremila/PG3D-SDK.git ../PG3D-SDK
```

For a non-default location, set `PG3D_SDK_REPO` to the SDK checkout path. Reference generation and verification can be run with:

```sh
python3 scripts/sdk_reference.py
```

See [docs/architecture.md](docs/architecture.md) for the module layout and test ownership, and [docs/porting.md](docs/porting.md) for SDK versioning, binding evidence, and the game-update porting workflow.

**A successful compile is not proof of runtime compatibility.** Game bindings and hooks must be checked in the actual game after updates. Automated tests and SDK declaration matches cannot establish that every feature behaves correctly in a live match.

## Credits and acknowledgements

- **[theremila](https://github.com/theremila)** — Original PG3D-Internal project, foundational codebase, and early feature work. This repository continues that work and retains the original MIT license notice.
- **[mof-22](https://github.com/mof-22/PG3D_skin_importer)** — Original skin-importer project whose image-processing logic informed the Cosmetics implementation. See [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md).
- **[Lancet](https://github.com/theremila/Lancet)** — External DLL injection tool used by the Linux/Proton launch script.
- **[PG3D-SDK](https://github.com/theremila/PG3D-SDK)** — External game metadata and reference project used during SDK analysis and compatibility work.
- **[Rust](https://www.rust-lang.org/)** and the maintainers of the libraries listed in `Cargo.toml` — language, tooling, and dependencies used by the project.

Pixel Gun 3D, its name, game code, and assets belong to their respective developers and rights holders. PG3D-Internal is an independent, unofficial project and is not affiliated with, endorsed by, or sponsored by them.

## License

This repository is distributed under the [MIT License](LICENSE). Preserve the original copyright and license notices when redistributing the project or substantial portions of it. Third-party components and adapted code may carry additional notices; see [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md).
