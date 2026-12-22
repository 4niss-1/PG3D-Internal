<div align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="assets/banner-dark.png">
    <source media="(prefers-color-scheme: light)" srcset="assets/banner-light.png">
    <img alt="PG3D-Internal" src="assets/banner-dark.png" height="72">
  </picture>

  <p><strong>An unofficial, hobby-maintained modding project for Pixel Gun 3D PC Edition.</strong></p>
  <p>Rust · Windows x64 DLL · Native Windows and Linux / Proton workflows</p>

  <p>
    <img alt="Rust 2024" src="https://img.shields.io/badge/Rust-2024-1f2328?style=flat&labelColor=0d1117">
    <img alt="Hobby maintained" src="https://img.shields.io/badge/Maintenance-hobby%20project-1f2328?style=flat&labelColor=0d1117">
    <a href="LICENSE"><img alt="MIT License" src="https://img.shields.io/badge/License-MIT-1f2328?style=flat&labelColor=0d1117"></a>
  </p>

  <img alt="PG3D-Internal preview" src="assets/preview.png" width="800">
</div>

## About

PG3D-Internal is an unofficial internal modding project for **Pixel Gun 3D PC Edition**. It is written in Rust and loaded as a Windows x64 DLL, with an in-game ImGui interface. The project includes game/IL2CPP bindings, gameplay and visual modules, world observations, automation, and a local cosmetics workflow.

This repository continues the original project started by [theremila](https://github.com/theremila). The original work and attribution are retained; ongoing changes and maintenance happen here.

## Project status

This is a personal, community-maintained continuation of [theremila/PG3D-Internal](https://github.com/theremila/PG3D-Internal). Development is consolidated on `main`; there is no fixed release schedule or guaranteed response time.

The current [v0.1.0 release](https://github.com/4niss-1/PG3D-Internal/releases/tag/v0.1.0) is a **pre-release**. Compatibility with the game revision recorded in `scripts/sdk_tools/revision.json` still requires live testing. A successful build, passing automated tests, or matching SDK declarations alone do not establish that every feature works in-game. Game updates may temporarily break individual features while their bindings are reviewed.

## Features

- **Aim** — Legit and Ragebot modes, Silent Aim, Auto Fire, Auto Scope, projectile prediction, hitbox selection, visibility and team checks, Auto-Wall, minimum-damage settings, and per-weapon-category profiles.
- **Anti-Aim** — Pitch and yaw presets with configurable spin speed.
- **Weapon** — Multi Shot, Wallbang, No Spread, No Recoil, Instant Charge, Infinite Reserve Ammo, Criticals, and Anti-Barrier.
- **Player** — Air Strafe, Double Jump, Infinite Jump, Anti-Headshot, and status immunities.
- **Visuals** — Field-of-view adjustment and a configurable third-person camera.
- **ESP / World** — Player and teammate overlays, pets, turrets, raid towers, campaign and raid mobs, and pickups, with configurable colors and available box, name, health, distance, tracer, and range options.
- **Automation** — Auto Respawn and Auto Play, including mode/map selection and result/reward flow handling.
- **Miscellaneous** — Hit sounds, scope-sensitivity override, watermark, saved configurations, and clean DLL unload.
- **Cosmetics** — Local PNG skin library, registry import, per-skin processing options, batch option application, ordering, PNG export, 3D preview, and merge-aware local registry application.

### Cosmetics workflow

The Cosmetics tab works with local files and the active game's local registry. It can import PNG skins or read existing local entries, process and preview them, reorder the collection, and export processed PNGs. Applying a collection shows a merge summary and preserves existing local registry entries.

Registry import is read-only. Applying a collection writes the selected local skin/name registry values. This workflow does not use cloud services or game-server APIs.

The skin-atlas processing work is adapted from and credited to [mof-22/PG3D_skin_importer](https://github.com/mof-22/PG3D_skin_importer). See [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md).

## Get started

The project always produces a **Windows x64 DLL**. On Linux, the game still runs as a Windows process under Proton; use the Linux build of the external injector, not a Linux `.so`.

### Use a prebuilt DLL

1. Open the [GitHub Releases page](https://github.com/4niss-1/PG3D-Internal/releases) and choose the release you intend to use. The current `v0.1.0` is marked as a pre-release.
2. Clone the matching source tag so the helper scripts match the DLL version:

   ~~~sh
   git clone --branch v0.1.0 --depth 1 https://github.com/4niss-1/PG3D-Internal.git
   cd PG3D-Internal
   ~~~

3. Download `pg3d_internal.dll` and `SHA256SUMS.txt` from that same release and place both files in the repository root, beside `inject.ps1` and `inject.sh`.
4. Verify the checksum before using the DLL:

   **Linux**
   ~~~sh
   sha256sum -c SHA256SUMS.txt
   ~~~

   **Windows PowerShell**
   ~~~powershell
   $expected = (Get-Content .\SHA256SUMS.txt -Raw) -replace '\s.*$', ''
   $actual = (Get-FileHash .\pg3d_internal.dll -Algorithm SHA256).Hash.ToLowerInvariant()
   if ($actual -ne $expected) { throw "SHA-256 mismatch" }
   "SHA-256 verified."
   ~~~

5. Build or obtain the correct host version of [Lancet](https://github.com/theremila/Lancet), then follow the [installation guide](docs/installation.md) to inject the DLL.

Both helper scripts prefer a DLL in the repository root and fall back to the local Cargo build output. Lancet is a separate dependency: it is not bundled with this project or its releases.

### Build the DLL yourself

Builds are available directly on Windows or by cross-compiling from Linux:

**Native Windows x64**
~~~powershell
rustup target add x86_64-pc-windows-msvc
cargo build --locked --release --target x86_64-pc-windows-msvc
~~~

**Linux cross-build for Windows x64**
~~~sh
rustup target add x86_64-pc-windows-msvc
cargo install cargo-xwin
cargo xwin build --locked --release --target x86_64-pc-windows-msvc
~~~

The DLL is written to `target/x86_64-pc-windows-msvc/release/pg3d_internal.dll`. See the [installation guide](docs/installation.md) for prerequisites, injector setup, and how the helper scripts choose between downloaded and locally built DLLs.

## Controls

| Key | Action |
| --- | --- |
| `DELETE` | Toggle the menu |
| `END` | Request DLL unload |

## Development and validation

Run an individual portable test group while working on a subsystem:

~~~sh
./scripts/test.sh aim
./scripts/test.sh automation
./scripts/test.sh visuals
~~~

Run the full portable test suite:

~~~sh
./scripts/test.sh
~~~

Run repository validation, including SDK compatibility checks, generated references, Clippy, and a Windows release build:

~~~sh
cargo fmt --all -- --check
./scripts/check.sh
~~~

The full metadata audit and generated-reference check use the matching [PG3D-SDK `game-revision-update` snapshot](https://github.com/theremila/PG3D-SDK/tree/game-revision-update). Clone it beside this repository:

~~~sh
git clone --branch game-revision-update https://github.com/theremila/PG3D-SDK.git ../PG3D-SDK
~~~

Alternatively, set `PG3D_SDK_REPO` to that checkout. Without it, the metadata stages are reported as warnings; portable tests and the DLL build do not need the separate SDK checkout. See [SDK setup](docs/porting.md#local-dump-setup) and [architecture](docs/architecture.md) for details.

A successful compile is not proof of runtime compatibility. Game bindings and hooks must be checked in the actual game after updates. Automated tests and SDK declaration matches cannot establish that every feature behaves correctly in a live match.

## Preparing a release

Releases are manual; ordinary commits do not publish binaries. To prepare a future release:

1. Add the new version section at the **top** of `CHANGELOG.md`, immediately after its introduction and baseline. The manual workflow uses the first `##` section in that file as the release notes.
2. Commit and push the changelog update to `main`.
3. Create an annotated version tag on that commit and push the tag. For example:

   ~~~sh
   git switch main
   git pull --ff-only origin main
   git tag -a v0.2.0 -m "PG3D-Internal v0.2.0"
   git push origin v0.2.0
   ~~~

4. In GitHub, open **Actions → Manual Windows x64 release**, run the workflow on `main`, and enter the exact tag. The workflow validates the tag, runs portable tests, builds and validates the Windows x64 DLL, generates its SHA-256 checksum, and creates a draft release.
5. Review the draft notes and both assets. Publish it manually and mark it as a pre-release when appropriate.

The tag must point to a commit reachable from `main`. The workflow builds the exact tagged source; it does not silently build the latest branch head.

## Documentation

- [Installation guide](docs/installation.md) — Prebuilt DLL, native builds, Lancet setup, injection, and troubleshooting.
- [Architecture](docs/architecture.md) — Module ownership, threading, resource lifetime, tests, and SDK references.
- [SDK porting guide](docs/porting.md) — Metadata setup, binding evidence, and game-version updates.
- [Auto Play UI flow](docs/ui-flow.md) — Game menu and reward-flow notes.
- [Unity compatibility audit](docs/unity-compatibility-audit-2026-12-21.md) — Metadata-only API comparison and its limits.
- [Changelog](CHANGELOG.md) — Changes made by this continuation.
- [Third-party notices](THIRD_PARTY_NOTICES.md) — Attribution and included/adapted third-party code.

## Credits and acknowledgements

- **[theremila](https://github.com/theremila)** — Original PG3D-Internal project, foundational codebase, and early feature work. This repository continues that work and retains the original MIT license notice.
- **[mof-22](https://github.com/mof-22/PG3D_skin_importer)** — Original skin-importer project whose image-processing logic informed the Cosmetics implementation. See [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md).
- **[Lancet](https://github.com/theremila/Lancet)** — External DLL injection tool used for native Windows and Linux/Proton workflows.
- **[PG3D-SDK](https://github.com/theremila/PG3D-SDK)** — External game metadata and reference project used during SDK analysis and compatibility work.
- **[Rust](https://www.rust-lang.org/)** and the maintainers of the libraries listed in `Cargo.toml` — Language, tooling, and project dependencies.

Pixel Gun 3D, its name, game code, and assets belong to their respective developers and rights holders. PG3D-Internal is an independent, unofficial project and is not affiliated with, endorsed by, or sponsored by them.

## License

This repository is distributed under the [MIT License](LICENSE). Preserve the original copyright and license notices when redistributing the project or substantial portions of it. Third-party components and adapted code may carry additional notices; see [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md).
