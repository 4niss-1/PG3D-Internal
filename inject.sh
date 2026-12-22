#!/usr/bin/env bash
set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
INJECTOR="$SCRIPT_DIR/lancet"
PREBUILT_DLL="$SCRIPT_DIR/pg3d_internal.dll"
BUILD_DLL="$SCRIPT_DIR/target/x86_64-pc-windows-msvc/release/pg3d_internal.dll"
PROCESS="Pixel Gun 3D.exe"

if [[ -f "$PREBUILT_DLL" ]]; then
    DLL="$PREBUILT_DLL"
else
    DLL="$BUILD_DLL"
fi

if [[ ! -x "$INJECTOR" ]]; then
    echo "Error: lancet binary not found at $INJECTOR" >&2
    echo "Lancet is a separate dependency and is not included with PG3D-Internal." >&2
    exit 1
fi

if [[ ! -f "$DLL" ]]; then
    echo "Error: DLL not found at $DLL" >&2
    echo "Place a release DLL at $PREBUILT_DLL or build it with:" >&2
    echo "cargo xwin build --release --target x86_64-pc-windows-msvc" >&2
    exit 1
fi

exec "$INJECTOR" -p "$PROCESS" -d "$DLL" -m lla "$@"
