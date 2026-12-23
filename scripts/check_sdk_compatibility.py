#!/usr/bin/env python3
"""Validate managed symbols, binding contracts, runtime layout assumptions, and SDK identity."""
import argparse
import hashlib
import json
import os
from pathlib import Path
import re
import subprocess

from sdk_tools.paths import sdk_repository

ROOT = Path(__file__).resolve().parents[1]
OFFSET_PATTERN = re.compile(r'\+\s*0x[0-9a-fA-F]+|\bunwrap_or\s*\(\s*0x[0-9a-fA-F]+')

def digest(path):
    with path.open('rb') as stream:
        return hashlib.file_digest(stream, 'sha256').hexdigest()

BINDING_CALLS = (
    "class_from_name",
    "nested_class",
    "field_from_name",
    "field_offset",
    "field_with_type_and_kind",
    "field_offset_with_type_and_kind",
    "field_offset_by_type",
    "method_from_name",
    "method_with_signature",
    "method_with_signature_and_kind",
    # Small local wrappers used by SDK resolver modules.
    "field",
    "off",
    "method",
    "method_sig",
    "method_ptr_sig",
)
BINDING_CALL_PATTERN = re.compile(
    r"\b(?:" + "|".join(map(re.escape, BINDING_CALLS)) + r")\s*\("
)
RUST_STRING_PATTERN = re.compile(r'"((?:\\.|[^"\\])*)"')


def binding_string_literals(source):
    """Yield string literals inside known managed-binding calls only."""
    for call in BINDING_CALL_PATTERN.finditer(source):
        index = call.end()
        depth = 1
        in_string = False
        escaped = False
        while index < len(source) and depth:
            char = source[index]
            if in_string:
                if escaped:
                    escaped = False
                elif char == "\\":
                    escaped = True
                elif char == '"':
                    in_string = False
            else:
                if char == '"':
                    in_string = True
                elif char == "(":
                    depth += 1
                elif char == ")":
                    depth -= 1
            index += 1
        if depth:
            continue
        arguments = source[call.end():index - 1]
        for literal in RUST_STRING_PATTERN.finditer(arguments):
            value = literal.group(1)
            if re.search(r"[\u4e00-\u9fff]", value):
                yield value, source.count("\n", 0, call.start()) + 1


def check_symbols(sdk, dump):
    """Check obfuscated names used by runtime-binding calls, not log/UI text."""
    wanted = {}
    for path in sdk.rglob("*.rs"):
        source = path.read_text()
        for name, number in binding_string_literals(source):
            wanted.setdefault(name, []).append((path, number))

    remaining = set(wanted)
    by_symbol = {}
    for name in wanted:
        namespace, separator, leaf = name.rpartition(".")
        by_symbol.setdefault(leaf if separator else name, []).append((name, namespace))
    if not by_symbol:
        return []

    pattern = re.compile(
        r"(?<!\w)(?:"
        + "|".join(
            re.escape(symbol) for symbol in sorted(by_symbol, key=len, reverse=True)
        )
        + r")(?!\w)"
    )
    for path in dump.rglob("*.cs"):
        source = path.read_text(errors="replace")
        for match in pattern.finditer(source):
            for name, namespace in by_symbol[match.group()]:
                if name in remaining and (
                    not namespace
                    or re.search(
                        r"namespace\s+" + re.escape(namespace) + r"\s*[;{]",
                        source,
                    )
                ):
                    remaining.remove(name)
        if not remaining:
            break

    return [
        f"{path}:{line}: managed symbol absent from current dump: {name}"
        for name in sorted(remaining)
        for path, line in wanted[name]
    ]
def check_contracts(root, contracts, dump_root=None):
    dump_root = dump_root if dump_root is not None else root / 'dump/DiffableCs'
    errors = []
    for contract in contracts:
        source = root / contract['source']
        dump = dump_root / contract['dump']
        literal = '"' + contract['member'] + '"'
        if not source.is_file() or literal not in source.read_text():
            errors.append(f"{source}: {contract['role']} binding differs from its verified contract")
        if not dump.is_file():
            errors.append(f"{dump}: {contract['role']} declaring type is absent from current dump")
            continue
        if contract['declaration'] not in {line.strip() for line in dump.read_text().splitlines()}:
            errors.append(f"{dump}: {contract['role']} declaring type/signature differs from its verified contract")
    return errors

def check_sdk_checkout(repository, expected_commit):
    if not expected_commit or not re.fullmatch(r'[0-9a-f]{40}', expected_commit):
        return ['SDK commit pin is missing or is not a full 40-character commit SHA']
    head = subprocess.run(
        ['git', 'rev-parse', 'HEAD'], cwd=repository, capture_output=True, text=True
    )
    if head.returncode != 0:
        return [f'{repository}: SDK checkout is not a readable Git repository']
    errors = []
    actual = head.stdout.strip()
    if actual != expected_commit:
        errors.append(f'{repository}: expected SDK commit {expected_commit}, found {actual}')
    status = subprocess.run(
        ['git', 'status', '--porcelain', '--untracked-files=no'],
        cwd=repository, capture_output=True, text=True
    )
    if status.returncode != 0:
        errors.append(f'{repository}: could not inspect SDK working-tree status')
    elif status.stdout.strip():
        errors.append(f'{repository}: SDK checkout has modified tracked files')
    return errors

def check_layout_assumptions(root, assumptions):
    errors = []
    allowed = set()
    for assumption in assumptions:
        source = assumption.get('source', '')
        expression = assumption.get('expression', '')
        path = root / source
        if not source or not expression or not path.is_file():
            errors.append(f'{source}: declared runtime layout assumption is incomplete or its source is missing')
            continue
        if expression not in path.read_text():
            errors.append(f'{source}: declared runtime layout assumption changed: {assumption.get("id", expression)}')
            continue
        allowed.add((source, expression))
    for path in (root / 'src').rglob('*.rs'):
        relative = path.relative_to(root).as_posix()
        for number, line in enumerate(path.read_text().splitlines(), 1):
            stripped = line.strip()
            if stripped.startswith('//'):
                continue
            for match in OFFSET_PATTERN.finditer(line):
                expression = match.group(0).strip()
                if not any(
                    source == relative and expression in allowed_expression
                    for source, allowed_expression in allowed
                ):
                    errors.append(
                        f'{relative}:{number}: unregistered hardcoded object/layout offset: {expression}'
                    )
    return errors

def format_finding_summary(symbol_errors, contract_errors, revision_errors, layout_errors=None):
    layout_errors = layout_errors or []
    absent_symbols = len(symbol_errors)
    absent_types = sum(
        'declaring type is absent from current dump' in error
        for error in contract_errors
    )
    contract_diffs = len(contract_errors) - absent_types
    revision_mismatches = len(revision_errors)
    layout_mismatches = len(layout_errors)
    total = absent_symbols + contract_diffs + absent_types + revision_mismatches + layout_mismatches
    categories = (
        (absent_symbols, 'absent symbol', 'absent symbols'),
        (contract_diffs, 'contract diff', 'contract diffs'),
        (absent_types, 'absent declaring type', 'absent declaring types'),
        (revision_mismatches, 'revision mismatch', 'revision mismatches'),
        (layout_mismatches, 'layout assumption mismatch', 'layout assumption mismatches'),
    )
    parts = [
        f'{count} {singular if count == 1 else plural}'
        for count, singular, plural in categories
        if count
    ]
    finding_word = 'finding' if total == 1 else 'findings'
    return f"Summary: {total} {finding_word} ({', '.join(parts)})"

def main(argv=None):
    parser = argparse.ArgumentParser()
    parser.add_argument('--identity-only', action='store_true',
                        help='check the pinned SDK, game hashes, and declared runtime layouts only')
    parser.add_argument('--report-only', action='store_true',
                        help='print all findings but return success; use only alongside the identity gate')
    args = parser.parse_args(argv)

    repository = sdk_repository(ROOT)
    dump = repository / 'dump/DiffableCs'
    if not dump.is_dir():
        raise SystemExit(
            'PG3D-SDK dump missing. Clone https://github.com/4niss-1/PG3D-SDK '
            'beside this project or set PG3D_SDK_REPO.'
        )
    revision = json.loads((ROOT / 'scripts/sdk_tools/revision.json').read_text())
    symbol_errors = []
    contract_errors = []
    if not args.identity_only:
        symbol_errors = check_symbols(ROOT / 'src/sdk', dump)
        contract_errors = check_contracts(
            ROOT,
            json.loads((ROOT / 'scripts/sdk_tools/contracts.json').read_text()),
            dump,
        )
    revision_errors = check_sdk_checkout(repository, revision.get('sdk_commit'))
    published_revision_path = repository / 'revision.json'
    if not published_revision_path.is_file():
        revision_errors.append(f'{repository}: SDK revision.json is missing')
    else:
        published_revision = json.loads(published_revision_path.read_text())
        if published_revision.get('files') != revision.get('files'):
            revision_errors.append(
                'PG3D-SDK game-file hashes do not match the application revision manifest'
            )
    layout_errors = check_layout_assumptions(ROOT, revision.get('layout_assumptions', []))
    game = Path(os.environ.get(
        'PG3D_GAME_DIR',
        str(Path.home() / '.local/share/Steam/steamapps/common/Pixel Gun 3D PC Edition')
    ))
    for relative, expected in revision['files'].items():
        path = game / relative
        if path.is_file() and digest(path) != expected:
            revision_errors.append(
                f'{path}: game revision differs from SDK; refresh the dump and port bindings before building'
            )
        elif os.environ.get('PG3D_REQUIRE_GAME') == '1' and not path.is_file():
            revision_errors.append(f'{path}: required installed-game file is missing')
    errors = symbol_errors + contract_errors + revision_errors + layout_errors
    if errors:
        summary = format_finding_summary(
            symbol_errors, contract_errors, revision_errors, layout_errors
        )
        message = '\n'.join(errors) + '\n' + summary
        if args.report_only:
            print(message)
            return 0
        raise SystemExit(message)
    print(
        'SDK identity and runtime layouts match the pinned reference '
        f'{revision["sdk_commit"]}'
    )
    return 0

if __name__ == '__main__':
    raise SystemExit(main())
