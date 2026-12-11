import argparse
import contextlib
import io
import json
from pathlib import Path
import tempfile
import unittest
from unittest.mock import patch
import full_build

class BuildTests(unittest.TestCase):
    def run_plan(self, targets=(), strict=False, check=True, fail=False, available=False):
        with tempfile.TemporaryDirectory() as directory:
            root=Path(directory)
            (root/'version.txt').write_text('v26.0912.29')
            (root/'Tooling').mkdir()
            for target in ('linux','web'):
                script=root/'Tooling'/f'build_{target}.sh'
                script.write_text('#!/bin/sh\nprintf "checked target\\n"\nexit '+('7' if fail and target=='linux' else '0')+'\n')
                script.chmod(0o755)
            args=argparse.Namespace(targets=list(targets),all=strict,check=check,debug=False,available=available)
            with patch.object(full_build,'preflight',side_effect=lambda t,r:None if t in ('linux','web') else 'missing SDK'), contextlib.redirect_stdout(io.StringIO()):
                status=full_build.execute(args,root)
            report=json.loads(next((root/'Artifacts/logs').glob('*/summary.json')).read_text())
            return status,report
    def test_default_requires_every_release_target(self):
        status,report=self.run_plan()
        self.assertEqual(status,1)
        self.assertEqual([r['target'] for r in report['results']],list(full_build.DEFAULT_TARGETS))
        self.assertEqual([r['status'] for r in report['results']],['ready','ready']+['unavailable']*5)
    def test_available_mode_explicitly_skips_missing_tools(self):
        status,report=self.run_plan(available=True)
        self.assertEqual(status,0)
        self.assertEqual([r['status'] for r in report['results']],['ready','ready']+['skipped']*5)
    def test_android_alias_covers_every_abi_once(self):
        status,report=self.run_plan(targets=['android-armv7','android'])
        self.assertEqual(status,1)
        self.assertEqual([r['target'] for r in report['results']],
                         ['android-armv7','android-armv8','android-x86','android-x86_64'])
    def test_android_build_receives_architecture_and_profile(self):
        with tempfile.TemporaryDirectory() as directory:
            root=Path(directory)
            (root/'version.txt').write_text('v26.0919.04')
            (root/'Tooling').mkdir()
            script=root/'Tooling/build_android.sh'
            script.write_text('#!/bin/sh\nprintf "%s\\n" "$@"\n')
            script.chmod(0o755)
            args=argparse.Namespace(targets=['android'],all=False,available=False,check=False,debug=True)
            with patch.object(full_build,'preflight',return_value=None), contextlib.redirect_stdout(io.StringIO()):
                self.assertEqual(full_build.execute(args,root),0)
            report=json.loads(next((root/'Artifacts/logs').glob('*/summary.json')).read_text())
            for record in report['results']:
                self.assertEqual(record['status'],'passed')
                self.assertEqual((root/record['log']).read_text().splitlines(),
                                 ['--arch',record['target'].removeprefix('android-'),'--debug'])
    def test_preflight_checks_selected_android_rust_target(self):
        with patch.object(full_build.shutil,'which',return_value='/tool'), patch.object(
                full_build,'command_output',return_value='aarch64-linux-android'):
            self.assertEqual(full_build.preflight('android-armv7'),
                             'Rust target armv7-linux-androideabi is not installed')
    def test_explicit_and_all_targets_fail_when_unavailable(self):
        self.assertEqual(self.run_plan(targets=['android'])[0],1)
        self.assertEqual(self.run_plan(strict=True)[0],1)
    def test_failure_is_recorded_and_other_builds_still_run(self):
        status,report=self.run_plan(targets=['linux','web'],check=False,fail=True)
        self.assertEqual(status,1)
        self.assertEqual([r['status'] for r in report['results']],['failed','passed'])
        self.assertEqual(report['results'][0]['exit_code'],7)
