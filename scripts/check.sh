#!/usr/bin/env bash
set -uo pipefail

repo_root="$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$repo_root"

check_dir="$(mktemp -d "${TMPDIR:-/tmp}/pg3d-checks.XXXXXX")"
trap 'rm -rf -- "$check_dir"' EXIT

declare -a stage_names=()
declare -a stage_status=()

run_advisory_stage() {
    local name="$1"
    shift
    local index="${#stage_names[@]}"
    local log="$check_dir/stage-$index.log"

    stage_names+=("$name")
    printf '\n========== %s (advisory) ==========\n' "$name"
    if "$@" >"$log" 2>&1; then
        cat "$log"
        stage_status+=("PASS")
        printf '[PASS] %s\n' "$name"
    else
        local result=$?
        cat "$log"
        stage_status+=("WARN")
        printf '[WARN] %s (exit %s; review required, not a build/test failure)\n' "$name" "$result"
    fi
}

run_stage() {
    local name="$1"
    shift
    local index="${#stage_names[@]}"
    local log="$check_dir/stage-$index.log"

    stage_names+=("$name")
    printf '\n========== %s ==========\n' "$name"
    if "$@" >"$log" 2>&1; then
        cat "$log"
        stage_status+=("PASS")
        printf '[PASS] %s\n' "$name"
    else
        local result=$?
        cat "$log"
        stage_status+=("FAIL")
        printf '[FAIL] %s (exit %s)\n' "$name" "$result"
    fi
}

check_test_format() {
    local -a test_sources=()
    mapfile -d '' test_sources < <(rg --files -0 tests -g '*.rs')
    if (("${#test_sources[@]}" == 0)); then
        echo "No Rust test sources found under tests/"
        return 1
    fi
    rustfmt --check --edition 2024 "${test_sources[@]}"
}

printf 'PG3D-Internal validation\n'
printf 'Repository: %s\n' "$repo_root"
printf 'SDK checkout: %s\n' "${PG3D_SDK_REPO:-$repo_root/../PG3D-SDK}"
printf 'Game directory: %s\n' "${PG3D_GAME_DIR:-$HOME/.local/share/Steam/steamapps/common/Pixel Gun 3D PC Edition}"
printf '\nEach stage runs independently; a failure will not hide later results.\n'

run_stage "Rust formatting" cargo fmt --check
run_stage "Rust test-source formatting" check_test_format
run_stage "Pinned SDK identity and runtime layouts" python3 scripts/check_sdk_compatibility.py --identity-only
run_advisory_stage "Managed symbols and binding contracts" python3 scripts/check_sdk_compatibility.py --report-only
run_advisory_stage "Generated SDK references" python3 scripts/sdk_reference.py --check
run_stage "Unit and tooling tests" ./scripts/test.sh
run_stage "Windows release Clippy" cargo xwin clippy --release --target x86_64-pc-windows-msvc -- -D warnings
run_stage "Windows release build" cargo xwin build --release --target x86_64-pc-windows-msvc

printf '\n========== SUMMARY ==========\n'
failures=0
warnings=0
for i in "${!stage_names[@]}"; do
    printf '%-34s %s\n' "${stage_names[$i]}" "${stage_status[$i]}"
    if [[ "${stage_status[$i]}" == "FAIL" ]]; then
        ((failures += 1))
    elif [[ "${stage_status[$i]}" == "WARN" ]]; then
        ((warnings += 1))
    fi
done

printf '\n'
if ((failures == 0 && warnings == 0)); then
    printf 'All %s validation stages passed.\n' "${#stage_names[@]}"
    exit 0
fi
if ((failures == 0)); then
    printf '%s of %s validation stages passed; %s completed with warnings. See the stage output above.\n' \
        "$((${#stage_names[@]} - warnings))" "${#stage_names[@]}" "$warnings"
    exit 0
fi
if ((warnings == 0)); then
    printf '%s of %s validation stages failed. See the stage output above.\n' "$failures" "${#stage_names[@]}"
    exit 1
fi

printf '%s of %s validation stages failed; %s completed with warnings. See the stage output above.\n' \
    "$failures" "${#stage_names[@]}" "$warnings"
exit 1
