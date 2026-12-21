#!/usr/bin/env python3
"""Reject obsolete managed names and an installed binary outside the SDK revision."""
import hashlib
import json
import os
from pathlib import Path
import re
from sdk_tools.paths import sdk_repository

ROOT = Path(__file__).resolve().parents[1]

def digest(path):
    with path.open('rb') as stream:
        return hashlib.file_digest(stream, 'sha256').hexdigest()

def check_symbols(sdk, dump):
    wanted = {}
    for path in sdk.rglob('*.rs'):
        for number, line in enumerate(path.read_text().splitlines(), 1):
            if line.lstrip().startswith('//'):
                continue
            for name in re.findall(r'"([^"\n]*)"', line):
                if re.search('[\u4e00-\u9fff]', name):
                    wanted.setdefault(name, []).append((path, number))
    remaining = set(wanted)
    by_symbol = {}
    for name in wanted:
        namespace, separator, leaf = name.rpartition('.')
        by_symbol.setdefault(leaf if separator else name, []).append((name, namespace))
    if not by_symbol:
        return []
    pattern = re.compile(r'(?<!\w)(?:' + '|'.join(
        re.escape(symbol) for symbol in sorted(by_symbol, key=len, reverse=True)
    ) + r')(?!\w)')
    for path in dump.rglob('*.cs'):
        source = path.read_text(errors='replace')
        for match in pattern.finditer(source):
            for name, namespace in by_symbol[match.group()]:
                if name in remaining and (not namespace or re.search(
                    r'namespace\s+' + re.escape(namespace) + r'\s*[;{]', source
                )):
                    remaining.remove(name)
        if not remaining:
            break
    return [f'{path}:{line}: managed symbol absent from current dump: {name}'
            for name in sorted(remaining) for path, line in wanted[name]]

def check_contracts(root, contracts, dump_root=None):
    dump_root = dump_root if dump_root is not None else root / 'dump/DiffableCs'
    errors = []
    for contract in contracts:
        source = root / contract['source']
        dump = dump_root / contract['dump']
        literal = '"' + contract['member'] + '"'
        if literal not in source.read_text():
            errors.append(f"{source}: {contract['role']} binding differs from its verified contract")
        if not dump.is_file():
            errors.append(f"{dump}: {contract['role']} declaring type is absent from current dump")
            continue
        if contract['declaration'] not in {line.strip() for line in dump.read_text().splitlines()}:
            errors.append(f"{dump}: {contract['role']} declaring type/signature differs from its verified contract")
    return errors


def format_finding_summary(symbol_errors, contract_errors, revision_errors):
    absent_symbols = len(symbol_errors)
    absent_types = sum(
        'declaring type is absent from current dump' in error
        for error in contract_errors
    )
    contract_diffs = len(contract_errors) - absent_types
    revision_mismatches = len(revision_errors)
    total = absent_symbols + contract_diffs + absent_types + revision_mismatches
    categories = (
        (absent_symbols, 'absent symbol', 'absent symbols'),
        (contract_diffs, 'contract diff', 'contract diffs'),
        (absent_types, 'absent declaring type', 'absent declaring types'),
        (revision_mismatches, 'revision mismatch', 'revision mismatches'),
    )
    parts = [
        f'{count} {singular if count == 1 else plural}'
        for count, singular, plural in categories
        if count
    ]
    finding_word = 'finding' if total == 1 else 'findings'
    return f"Summary: {total} {finding_word} ({', '.join(parts)})"


def main():
    repository = sdk_repository(ROOT)
    dump = repository / 'dump/DiffableCs'
    if not dump.is_dir():
        raise SystemExit('PG3D-SDK dump missing. Clone https://github.com/theremila/PG3D-SDK beside this project or set PG3D_SDK_REPO.')
    symbol_errors = check_symbols(ROOT / 'src/sdk', dump)
    contract_errors = check_contracts(ROOT, json.loads((ROOT / 'scripts/sdk_tools/contracts.json').read_text()), dump)
    revision_errors = []
    revision = json.loads((ROOT / 'scripts/sdk_tools/revision.json').read_text())
    published_revision = json.loads((repository / 'revision.json').read_text())
    if published_revision['files'] != revision['files']:
        revision_errors.append('PG3D-SDK revision does not match the application SDK; check out the matching metadata version')
    game = Path(os.environ.get('PG3D_GAME_DIR', str(Path.home() / '.local/share/Steam/steamapps/common/Pixel Gun 3D PC Edition')))
    for relative, expected in revision['files'].items():
        path = game / relative
        if path.is_file() and digest(path) != expected:
            revision_errors.append(f'{path}: game revision differs from SDK; dump and port bindings before building')
    errors = symbol_errors + contract_errors + revision_errors
    if errors:
        summary = format_finding_summary(symbol_errors, contract_errors, revision_errors)
        raise SystemExit('\n'.join(errors) + '\n' + summary)
    print('SDK managed names and available game binaries match the recorded revision')

if __name__ == '__main__':
    main()
