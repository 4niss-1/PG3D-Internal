# Installation

PG3D-Internal is distributed as a **Windows x64 DLL**. On Windows, use an injector that supports **LoadLibraryA injection into 64-bit processes**. Lancet is not required when using another compatible injector.

The current [v0.1.0 release](https://github.com/4niss-1/PG3D-Internal/releases/tag/v0.1.0) is a pre-release. Review the release notes and check compatibility with the current game version.

## Windows: download and inject

1. Open the [GitHub Releases page](https://github.com/4niss-1/PG3D-Internal/releases).
2. Download **`pg3d_internal.dll`** from the release you want to use. This is the only required download.
3. Start Pixel Gun 3D.
4. Open your injector and select the running **64-bit** `Pixel Gun 3D.exe` process.
5. Set the injection method to **LoadLibraryA**, select `pg3d_internal.dll`, and inject it.

No source checkout, Rust installation, Lancet binary, or repository helper script is needed for this method.

The DLL uses the standard Windows loader entry point. Use an injector that performs LoadLibraryA-based DLL loading; an injector that only supports manual mapping is not compatible with this documented method. Make sure the injector targets the 64-bit game process.

### Optional checksum verification

Each release also provides `SHA256SUMS.txt`. Download it only when you want to verify the DLL's integrity.

**PowerShell:**

~~~powershell
$expected = (Get-Content .\SHA256SUMS.txt -Raw) -replace '\s.*$', ''
$actual = (Get-FileHash .\pg3d_internal.dll -Algorithm SHA256).Hash.ToLowerInvariant()
if ($actual -ne $expected) { throw "SHA-256 mismatch" }
"SHA-256 verified."
~~~

**Linux:**

~~~sh
sha256sum -c SHA256SUMS.txt
~~~

## Linux / Steam Proton

The DLL is still a Windows x64 DLL; do not use a Linux `.so` build. The injector must explicitly support injecting Windows DLLs into Proton/Wine processes and target the 64-bit game process.

[Lancet](https://github.com/theremila/Lancet) provides the supported Proton/Wine workflow used by this repository's `inject.sh` helper. Its Linux executable is separate from the Windows executable and is not included in PG3D-Internal releases.

### Build Lancet for Linux / Proton

This is only necessary when choosing the repository's helper workflow. Install stable Rust and [cargo-xwin](https://github.com/rust-cross/cargo-xwin), then:

~~~sh
git clone https://github.com/theremila/Lancet.git
cd Lancet
rustup target add x86_64-pc-windows-msvc i686-pc-windows-msvc
cargo install cargo-xwin
./build.sh
~~~

The Linux injector is produced at `target/release/lancet`. Copy it into the PG3D-Internal repository root and name it `lancet`.

## Optional repository helper scripts

The helper scripts are conveniences for using Lancet. They are not required when using another compatible injector.

Clone the source tag matching the release whose helper scripts you want to use. For example:

~~~sh
git clone --branch v0.1.0 --depth 1 https://github.com/4niss-1/PG3D-Internal.git
cd PG3D-Internal
~~~

Place the downloaded `pg3d_internal.dll` in the repository root. The helpers prefer this root-level DLL and fall back to the local Cargo build output if no root-level DLL exists.

**Native Windows:** build the x64 Lancet executable using its [upstream instructions](https://github.com/theremila/Lancet), place `lancet.exe` in the repository root, start the game, and run:

~~~powershell
.\inject.ps1
~~~

If PowerShell blocks the local script, allow script execution for this PowerShell session only:

~~~powershell
Set-ExecutionPolicy -Scope Process -ExecutionPolicy Bypass
.\inject.ps1
~~~

**Linux / Proton:** place the Linux Lancet executable in the repository root as `lancet`, make it executable, start the game through Steam, then run:

~~~sh
chmod +x ./lancet
./inject.sh
~~~

Both helpers expect the process name `Pixel Gun 3D.exe`. The PowerShell helper also accepts `-ProcessName` when the executable name differs.

## Optional: build PG3D-Internal from source

The output is a Windows x64 DLL on both host operating systems.

### Native Windows x64

Install stable Rust using [rustup](https://rustup.rs/) and [Visual Studio Build Tools](https://visualstudio.microsoft.com/visual-cpp-build-tools/) with the **Desktop development with C++** workload, including the MSVC toolchain and Windows SDK.

From the repository root, run in a Developer PowerShell or a shell where the MSVC build tools are available:

~~~powershell
rustup target add x86_64-pc-windows-msvc
cargo build --locked --release --target x86_64-pc-windows-msvc
~~~

### Linux cross-build for Windows x64

Install stable Rust and [cargo-xwin](https://github.com/rust-cross/cargo-xwin):

~~~sh
rustup target add x86_64-pc-windows-msvc
cargo install cargo-xwin
cargo xwin build --locked --release --target x86_64-pc-windows-msvc
~~~

Both commands produce:

~~~text
target/x86_64-pc-windows-msvc/release/pg3d_internal.dll
~~~

If a root-level `pg3d_internal.dll` is already present, the optional helper scripts continue to prefer it over the newly built DLL. Replace or remove the older root-level copy when you want the helpers to use the local build.

## In-game controls and settings

| Key | Action |
| --- | --- |
| `DELETE` | Toggle the menu |
| `END` | Request DLL unload |

No configuration file is required for first use; built-in defaults are loaded. When the process has an `APPDATA` environment variable, settings are saved under `%APPDATA%\\opezdolsense\\settings.json`. If `APPDATA` is unavailable, the DLL uses `settings.json` in the process working directory.

## Troubleshooting

| Symptom | Check |
| --- | --- |
| Injector cannot find the game | Start Pixel Gun 3D first and select the running 64-bit `Pixel Gun 3D.exe` process. |
| Injector reports a loading error | Confirm that it uses **LoadLibraryA**, targets a 64-bit process, and that the DLL path is accessible. |
| Manual-map-only injector | Use an injector with LoadLibraryA support instead. |
| DLL loads but the menu does not appear | Check the game revision and release notes. A successful build or test suite does not guarantee live compatibility. |
| Optional helper reports `Lancet not found` | Place the correct host executable in the repository root: `lancet.exe` on Windows or `lancet` on Linux. |
| Optional helper reports `DLL not found` | Place the release DLL in the repository root or build it from source. |

## Important notes

- The supported artifact is a Windows x64 DLL. Do not substitute a Linux shared object.
- Lancet is an optional external injector for the helper workflow; see its [upstream repository](https://github.com/theremila/Lancet) for its documentation and license.
- PG3D-Internal is unofficial. Review the game's terms and rules before using modifications, especially in online play. Runtime behavior may change after game updates.
