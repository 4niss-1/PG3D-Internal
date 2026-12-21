<div align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="assets/banner-dark.png">
    <source media="(prefers-color-scheme: light)" srcset="assets/banner-light.png">
    <img alt="PG3D-Internal" src="assets/banner-dark.png" height="72">
  </picture>

  <p><strong>An unofficial, hobby-maintained modding project for Pixel Gun 3D PC Edition.</strong></p>
  <p>Written in Rust · Windows x64 DLL · Native Windows and Linux / Proton workflows</p>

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

## Platform support

PG3D-Internal is a **64-bit Windows DLL**. It can be built and injected in either of these environments:

| Environment | Build workflow | Injector |
| --- | --- | --- |
| Native Windows x64 | MSVC Rust target with Cargo | `lancet.exe` |
| Linux running the Windows game through Proton / Wine | `cargo-xwin` cross-compilation | `lancet` |

The DLL is the same Windows x64 artifact in both environments. Use the platform-specific Lancet executable to inject it into the matching game process.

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

The project targets **Windows x64** with the `x86_64-pc-windows-msvc` Rust target.

### Native Windows build

Install [Rust via rustup](https://rustup.rs/) and [Visual Studio Build Tools](https://visualstudio.microsoft.com/visual-cpp-build-tools/) with the **Desktop development with C++** workload, including the MSVC toolchain and Windows SDK.

Open a Developer PowerShell or a regular PowerShell with the MSVC build tools available, then run from the repository root:

```powershell
rustup target add x86_64-pc-windows-msvc
cargo build --release --target x86_64-pc-windows-msvc
```

The release DLL is written to:

```text
target\x86_64-pc-windows-msvc\release\pg3d_internal.dll
```

### Linux cross-build for Windows

On Linux, install Rust, the Windows MSVC target, and [cargo-xwin](https://github.com/rust-cross/cargo-xwin):

```sh
rustup target add x86_64-pc-windows-msvc
cargo install cargo-xwin
cargo xwin build --release --target x86_64-pc-windows-msvc
```

This produces the same Windows x64 DLL at the target path shown above.

## Running on native Windows

PG3D-Internal uses [Lancet](https://github.com/theremila/Lancet) as its external DLL injector. The injector is a separate project and is not bundled here.

Build the native Windows x64 Lancet executable. With Rust and the MSVC build tools installed, clone Lancet beside this repository and compile its CLI:

```powershell
git clone https://github.com/theremila/Lancet.git ..\Lancet
Push-Location ..\Lancet
cargo build --release -p lancet --target x86_64-pc-windows-msvc
Pop-Location
Copy-Item ..\Lancet\target\x86_64-pc-windows-msvc\release\lancet.exe .\lancet.exe
```

Start Pixel Gun 3D from Steam, open PowerShell in the PG3D-Internal repository, and run:

```powershell
.\inject.ps1
```

The helper expects `lancet.exe` in the repository root and the release DLL at the build path above. It targets `Pixel Gun 3D.exe` by default. To specify another process name:

```powershell
.\inject.ps1 -ProcessName "Pixel Gun 3D.exe"
```

You can also invoke Lancet directly:

```powershell
.\lancet.exe -p "Pixel Gun 3D.exe" -d ".\target\x86_64-pc-windows-msvc\release\pg3d_internal.dll" -m lla
```

If PowerShell blocks local scripts under the current execution policy, allow script execution for that PowerShell session only:

```powershell
Set-ExecutionPolicy -Scope Process -ExecutionPolicy Bypass
.\inject.ps1
```

If the injector cannot access the game process, make sure the injector shell and game are running at compatible privilege levels. Use the x64 `lancet.exe` with this x64 DLL.

## Running on Linux / Proton

The repository's `inject.sh` script uses the Linux build of [Lancet](https://github.com/theremila/Lancet), which locates Proton/Wine processes and their prefixes. Place a compatible Lancet executable named `lancet` in the repository root, make it executable, start Pixel Gun 3D through Steam/Proton, and run:

```sh
chmod +x ./lancet
./inject.sh
```

The script expects the game process name `Pixel Gun 3D.exe` and the release DLL at the build path above. The Linux injector is separate from the Windows `lancet.exe` binary; use the appropriate build for the host environment.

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
- **[Lancet](https://github.com/theremila/Lancet)** — External DLL injection tool used for native Windows and Linux/Proton workflows.
- **[PG3D-SDK](https://github.com/theremila/PG3D-SDK)** — External game metadata and reference project used during SDK analysis and compatibility work.
- **[Rust](https://www.rust-lang.org/)** and the maintainers of the libraries listed in `Cargo.toml` — language, tooling, and dependencies used by the project.

Pixel Gun 3D, its name, game code, and assets belong to their respective developers and rights holders. PG3D-Internal is an independent, unofficial project and is not affiliated with, endorsed by, or sponsored by them.

## License

This repository is distributed under the [MIT License](LICENSE). Preserve the original copyright and license notices when redistributing the project or substantial portions of it. Third-party components and adapted code may carry additional notices; see [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md).
