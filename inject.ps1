param(
    [string]$ProcessName = "Pixel Gun 3D.exe"
)

$ErrorActionPreference = "Stop"

$RepoRoot = $PSScriptRoot
$Injector = Join-Path $RepoRoot "lancet.exe"
$Dll = Join-Path $RepoRoot "target\x86_64-pc-windows-msvc\release\pg3d_internal.dll"

if (-not (Test-Path -LiteralPath $Injector -PathType Leaf)) {
    [Console]::Error.WriteLine("Lancet not found: $Injector")
    [Console]::Error.WriteLine("Build the Windows x64 Lancet CLI and place lancet.exe in the repository root.")
    exit 1
}

if (-not (Test-Path -LiteralPath $Dll -PathType Leaf)) {
    [Console]::Error.WriteLine("PG3D-Internal DLL not found: $Dll")
    [Console]::Error.WriteLine("Build it first with: cargo build --release --target x86_64-pc-windows-msvc")
    exit 1
}

& $Injector -p $ProcessName -d $Dll -m lla
exit $LASTEXITCODE
