# Installation

PG3D-Internal is distributed as a **Windows x64 DLL**. This remains true when the game is running on Linux through Steam/Proton: use the Windows DLL with Lancet's Linux host executable.

The current `v0.1.0` release is a pre-release. Review its [release notes](https://github.com/4niss-1/PG3D-Internal/releases/tag/v0.1.0) and check the game's current compatibility before using it.

## 1. Get the repository

Use the source tag that matches the release DLL. For the current pre-release:

~~~sh
git clone --branch v0.1.0 --depth 1 https://github.com/4niss-1/PG3D-Internal.git
cd PG3D-Internal
~~~

For a later version, replace `v0.1.0` with that release's tag. Keeping the source tag and DLL version aligned ensures the helper scripts match the release.

## 2. Get the PG3D-Internal DLL

Choose **one** of these options.

### Option A — Download the prebuilt DLL

1. Open the [Releases page](https://github.com/4niss-1/PG3D-Internal/releases) and select the release you want.
2. Download both `pg3d_internal.dll` and `SHA256SUMS.txt` from the same release.
3. Put both files in the top-level `PG3D-Internal` directory, beside `inject.ps1` and `inject.sh`.
4. Verify the checksum before injection.

**Linux:**

~~~sh
sha256sum -c SHA256SUMS.txt
~~~

**Windows PowerShell:**

~~~powershell
$expected = (Get-Content .\SHA256SUMS.txt -Raw) -replace '\s.*$', ''
$actual = (Get-FileHash .\pg3d_internal.dll -Algorithm SHA256).Hash.ToLowerInvariant()
if ($actual -ne $expected) { throw "SHA-256 mismatch" }
"SHA-256 verified."
~~~

Do not use the DLL if the checksum does not match.

### Option B — Build from source

The output is still a Windows x64 DLL on both host operating systems.

#### Native Windows build

Install stable Rust with [rustup](https://rustup.rs/) and [Visual Studio Build Tools](https://visualstudio.microsoft.com/visual-cpp-build-tools/) with the **Desktop development with C++** workload, including the MSVC toolchain and Windows SDK.

Open a Developer PowerShell (or a shell where the MSVC build tools are available) in the repository root:

~~~powershell
rustup target add x86_64-pc-windows-msvc
cargo build --locked --release --target x86_64-pc-windows-msvc
~~~

#### Linux cross-build for Windows

Install stable Rust with [rustup](https://rustup.rs/) and [cargo-xwin](https://github.com/rust-cross/cargo-xwin). Then, from the repository root:

~~~sh
rustup target add x86_64-pc-windows-msvc
cargo install cargo-xwin
cargo xwin build --locked --release --target x86_64-pc-windows-msvc
~~~

Both commands produce:

~~~text
target/x86_64-pc-windows-msvc/release/pg3d_internal.dll
~~~

The injection helpers first look for `pg3d_internal.dll` in the repository root. If it is absent, they use the build output above. If you previously downloaded a DLL into the root and then built a newer one, replace the root-level copy with the new build or remove the old copy; otherwise the helpers will continue to prefer the root-level file.

## 3. Get the external injector

PG3D-Internal uses [Lancet](https://github.com/theremila/Lancet). Lancet is maintained separately and is **not included** in this repository or its releases. Build the host executable that matches the operating system running Steam.

### Native Windows

Install Rust and the MSVC build tools as described above. From the PG3D-Internal repository root, clone and build Lancet:

~~~powershell
git clone https://github.com/theremila/Lancet.git ..\Lancet
Push-Location ..\Lancet
rustup target add x86_64-pc-windows-msvc
cargo build --locked --release -p lancet --target x86_64-pc-windows-msvc
Pop-Location
Copy-Item ..\Lancet\target\x86_64-pc-windows-msvc\release\lancet.exe .\lancet.exe
~~~

The helper expects `lancet.exe` in the PG3D-Internal repository root.

### Linux / Steam Proton

Install stable Rust and [cargo-xwin](https://github.com/rust-cross/cargo-xwin). From the PG3D-Internal repository root:

~~~sh
git clone https://github.com/theremila/Lancet.git ../Lancet
(
    cd ../Lancet
    rustup target add x86_64-pc-windows-msvc i686-pc-windows-msvc
    cargo install cargo-xwin
    ./build.sh
)
cp ../Lancet/target/release/lancet ./lancet
chmod +x ./lancet
~~~

Lancet's upstream `build.sh` creates the Linux executable and the Windows helper binaries used for Proton/Wine injection. The helper expects the Linux executable to be named `lancet` in the PG3D-Internal repository root.

## 4. Start the game and inject

Start Pixel Gun 3D from Steam first, then run the helper from the PG3D-Internal repository root.

**Native Windows (PowerShell):**

~~~powershell
.\inject.ps1
~~~

If PowerShell blocks the local script under the current execution policy, allow scripts for that PowerShell session only:

~~~powershell
Set-ExecutionPolicy -Scope Process -ExecutionPolicy Bypass
.\inject.ps1
~~~

The default process name is `Pixel Gun 3D.exe`. The script also accepts `-ProcessName` when the executable name differs.

**Linux / Proton:**

~~~sh
./inject.sh
~~~

The Linux helper expects the Proton/Wine process name `Pixel Gun 3D.exe`. Use the Linux `lancet` binary; a Windows `lancet.exe` will not run as the host injector on Linux.

## 5. In-game controls and settings

| Key | Action |
| --- | --- |
| `DELETE` | Toggle the menu |
| `END` | Request DLL unload |

No configuration file is required for first use; built-in defaults are loaded. When the process has an `APPDATA` environment variable, settings are saved under `%APPDATA%\\opezdolsense\\settings.json`. If `APPDATA` is unavailable, the DLL uses `settings.json` in the process working directory.

## Troubleshooting

| Symptom | Check |
| --- | --- |
| `Lancet not found` | Put the correct host executable in the repository root. Use `lancet.exe` on Windows and `lancet` on Linux. |
| `DLL not found` | Download the release DLL into the repository root or build it using Option B. |
| The wrong build is loaded | A root-level `pg3d_internal.dll` takes priority over the Cargo output. Replace or remove stale root-level copies. |
| The game process is not found | Start the game through Steam and confirm that it is running before starting the helper. |
| Injection is denied | Check whether the injector and game are running with compatible permissions. Avoid elevating either process unless required by your environment. |
| The menu does not appear or a feature fails | Check the game revision and release notes. A successful build or test suite does not guarantee live compatibility. |

## Important notes

- Use the Windows x64 DLL with the Windows x64 game process. Do not substitute a Linux shared object.
- Lancet is an independent dependency; see its [upstream repository](https://github.com/theremila/Lancet) for its own documentation and license.
- PG3D-Internal is unofficial. Review the game's terms and rules before using modifications, especially in online play. Use at your own risk; runtime behavior may change after game updates.
