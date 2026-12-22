param(
    [string]$ProcessName = "Pixel Gun 3D.exe"
)

$ErrorActionPreference = "Stop"

$RepoRoot = $PSScriptRoot
$Injector = Join-Path $RepoRoot "lancet.exe"
$PrebuiltDll = Join-Path $RepoRoot "pg3d_internal.dll"
$BuildDll = Join-Path $RepoRoot "target\x86_64-pc-windows-msvc\release\pg3d_internal.dll"

if (Test-Path -LiteralPath $PrebuiltDll -PathType Leaf) {
    $Dll = $PrebuiltDll
} else {
    $Dll = $BuildDll
}

if (-not (Test-Path -LiteralPath $Injector -PathType Leaf)) {
    [Console]::Error.WriteLine("Lancet not found: $Injector")
    [Console]::Error.WriteLine("Lancet is a separate dependency and is not included with PG3D-Internal.")
    exit 1
}

if (-not (Test-Path -LiteralPath $Dll -PathType Leaf)) {
    [Console]::Error.WriteLine("PG3D-Internal DLL not found: $Dll")
    [Console]::Error.WriteLine("Place a release DLL at $PrebuiltDll or build it with:")
    [Console]::Error.WriteLine("cargo build --release --target x86_64-pc-windows-msvc")
    exit 1
}

& $Injector -p $ProcessName -d $Dll -m lla
exit $LASTEXITCODE
