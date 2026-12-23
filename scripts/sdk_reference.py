#!/usr/bin/env python3
"""Delegate reference generation to the separate PG3D-SDK checkout."""
from pathlib import Path
import subprocess
import sys
from sdk_tools.paths import sdk_repository

ROOT = Path(__file__).resolve().parents[1]


def main():
    repository = sdk_repository(ROOT)
    entrypoint = repository / 'scripts/sdk_reference.py'
    if not entrypoint.is_file():
        raise SystemExit('PG3D-SDK checkout missing. Clone https://github.com/4niss-1/PG3D-SDK '
                         'beside this project (at the pinned revision in scripts/sdk_tools/revision.json) '
                         'or set PG3D_SDK_REPO.')
    raise SystemExit(subprocess.run([sys.executable, str(entrypoint), *sys.argv[1:]]).returncode)


if __name__ == '__main__':
    main()
