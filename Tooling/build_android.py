#!/usr/bin/env python3
"""Build and immediately validate/package each Android ABI sequentially."""
import argparse
import subprocess
from pathlib import Path
from android_targets import ANDROID_TARGETS

ROOT = Path(__file__).resolve().parents[1]


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--arch', choices=ANDROID_TARGETS, action='append')
    parser.add_argument('--debug', action='store_true')
    args = parser.parse_args()
    failed = False
    for arch in dict.fromkeys(args.arch or ANDROID_TARGETS):
        command = [str(ROOT / 'Tooling/build-phone.sh'), '--arch', arch]
        if not args.debug:
            command.append('--release')
        result = subprocess.run(command, cwd=ROOT, check=False)
        failed |= result.returncode != 0
    return int(failed)


if __name__ == '__main__':
    raise SystemExit(main())
