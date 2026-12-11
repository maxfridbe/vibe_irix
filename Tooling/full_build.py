#!/usr/bin/env python3
"""Build the complete release matrix without installing tools or deploying apps."""
import argparse
from datetime import datetime, timezone
import json
import os
from pathlib import Path
import platform
import shutil
import subprocess
import sys
import tomllib
from android_targets import ANDROID_TARGETS

ROOT = Path(__file__).resolve().parents[1]
DEFAULT_TARGETS = ('linux', 'web', *(f'android-{a}' for a in ANDROID_TARGETS), 'windows')
TARGETS = (*DEFAULT_TARGETS, 'macos')


def expand_targets(targets):
    expanded = []
    for target in targets:
        items = [f'android-{a}' for a in ANDROID_TARGETS] if target == 'android' else [target]
        for item in items:
            if item not in expanded:
                expanded.append(item)
    return expanded

def command_output(*args):
    try:
        return subprocess.check_output(args, text=True, stderr=subprocess.DEVNULL, timeout=20).strip()
    except (OSError, subprocess.SubprocessError):
        return ''

def preflight(target, root=ROOT):
    for tool in ('cargo', 'rustc', 'rustup'):
        if not shutil.which(tool):
            return f'{tool} is not installed'
    installed = command_output('rustup', 'target', 'list', '--installed').splitlines()
    triples = {'web':'wasm32-unknown-unknown', 'windows':'x86_64-pc-windows-gnu',
               **{f'android-{a}': triple for a, (_, triple) in ANDROID_TARGETS.items()}}
    if target in triples and triples[target] not in installed:
        return f'Rust target {triples[target]} is not installed'
    if target == 'linux' and platform.system() != 'Linux':
        return 'Linux native build requires a Linux host'
    if target == 'macos' and (platform.system() != 'Darwin' or not shutil.which('xcrun')):
        return 'macOS build requires a Mac with Xcode command-line tools'
    if target == 'windows' and not shutil.which('x86_64-w64-mingw32-gcc'):
        return 'MinGW x86_64-w64-mingw32-gcc is not installed'
    if target == 'web':
        lock = tomllib.loads((root/'Cargo.lock').read_text())
        version = next(p['version'] for p in lock['package'] if p['name']=='wasm-bindgen')
        if command_output('wasm-bindgen', '--version') != f'wasm-bindgen {version}':
            return f'wasm-bindgen-cli {version} is required; install into Artifacts/tools'
    if target.startswith('android-'):
        for tool in ('cargo-apk', 'javac', 'java'):
            if not shutil.which(tool): return f'{tool} is not installed'
        sdk = Path(os.environ.get('ANDROID_HOME', str(Path.home()/'android-sdk')))
        ndk = Path(os.environ.get('ANDROID_NDK_HOME', str(sdk/'ndk/26.1.10909125')))
        for path in (sdk/'platforms/android-34/android.jar', sdk/'build-tools/34.0.0/aapt', sdk/'build-tools/34.0.0/d8', sdk/'build-tools/34.0.0/apksigner', sdk/'build-tools/34.0.0/zipalign', ndk/'source.properties'):
            if not path.exists(): return f'Missing Android prerequisite: {path}'
        if not (Path.home()/'.android/debug.keystore').exists(): return 'Android development keystore is missing (~/.android/debug.keystore)'
    if platform.system() == 'Linux' and not command_output(os.environ.get('CC', 'cc'), '--version'):
        return 'Host C compiler is unavailable or cannot run (check compiler/container access)'
    return None

def execute(args, root=ROOT):
    selected = expand_targets(args.targets) if args.targets else list(TARGETS if args.all else DEFAULT_TARGETS)
    strict = not args.available
    version = (root/'version.txt').read_text().strip()
    stamp = datetime.now(timezone.utc).strftime('%Y%m%dT%H%M%S.%fZ')
    run_dir = root/'Artifacts/logs'/f'full-build-{stamp}'
    run_dir.mkdir(parents=True)
    results = []
    for target in selected:
        reason = preflight(target, root)
        record = {'target':target, 'status':'ready', 'reason':reason or '', 'log':None}
        if reason:
            record['status'] = 'unavailable' if strict else 'skipped'
            print(f'[{target}] {record["status"]}: {reason}', flush=True)
        elif args.check:
            print(f'[{target}] ready', flush=True)
        else:
            log = run_dir/f'{target}.log'
            record['log'] = str(log.relative_to(root))
            print(f'[{target}] building; log: {record["log"]}', flush=True)
            if target.startswith('android-'):
                command = [str(root/'Tooling/build_android.sh'), '--arch', target.removeprefix('android-')]
            else:
                command = [str(root/'Tooling'/f'build_{target}.sh')]
            if args.debug: command.append('--debug')
            with log.open('w') as output:
                try:
                    result = subprocess.run(command, cwd=root, stdout=output, stderr=subprocess.STDOUT, check=False)
                    record['status'] = 'passed' if result.returncode == 0 else 'failed'
                    record['exit_code'] = result.returncode
                except OSError as error:
                    record.update(status='failed', reason=str(error), exit_code=1)
            print(f'[{target}] {record["status"]}', flush=True)
        results.append(record)
    summary = {'version':version, 'profile':'debug' if args.debug else 'release', 'check_only':args.check, 'results':results}
    report = run_dir/'summary.json'
    report.write_text(json.dumps(summary, indent=2)+'\n')
    print(f'Summary: {report.relative_to(root)}')
    failed = any(r['status'] in ('failed','unavailable') for r in results)
    nothing_available = not any(r['status'] in ('passed','ready') for r in results)
    return 1 if failed or nothing_available else 0

def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('targets', nargs='*', help='Targets (android expands to all four ABIs): '+', '.join(TARGETS))
    parser.add_argument('--all', action='store_true', help='Require the default matrix plus macOS (requires separate hosts)')
    parser.add_argument('--available', action='store_true', help='Opt in to skipping unavailable toolchains')
    parser.add_argument('--check', '--dry-run', action='store_true', help='Check prerequisites and write a plan without building')
    parser.add_argument('--debug', action='store_true', help='Build development packages (default: release)')
    args = parser.parse_args()
    if any(t not in (*TARGETS, 'android') for t in args.targets): parser.error('Unknown target; choose android or '+', '.join(TARGETS))
    if args.all and args.targets: parser.error('--all cannot be combined with an explicit target list')
    if args.all and args.available: parser.error('--all cannot be combined with --available')
    if len(args.targets) != len(set(args.targets)): parser.error('Duplicate targets are not allowed')
    os.environ['PATH'] = str(ROOT/'Artifacts/tools/bin')+os.pathsep+os.environ.get('PATH','')
    os.environ['CARGO_TARGET_DIR'] = str(ROOT/'Artifacts/build/cargo')
    return execute(args)

if __name__ == '__main__':
    sys.exit(main())
