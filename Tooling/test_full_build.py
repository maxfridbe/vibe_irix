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
    def run_plan(self, targets=(), strict=False, check=True, fail=False):
        with tempfile.TemporaryDirectory() as directory:
            root=Path(directory)
            (root/'version.txt').write_text('v26.0912.29')
            (root/'Tooling').mkdir()
            for target in ('linux','web'):
                script=root/'Tooling'/f'build_{target}.sh'
                script.write_text('#!/bin/sh\nprintf "checked target\\n"\nexit '+('7' if fail and target=='linux' else '0')+'\n')
                script.chmod(0o755)
            args=argparse.Namespace(targets=list(targets),all=strict,check=check,debug=False)
            with patch.object(full_build,'preflight',side_effect=lambda t,r:None if t in ('linux','web') else 'missing SDK'), contextlib.redirect_stdout(io.StringIO()):
                status=full_build.execute(args,root)
            report=json.loads(next((root/'Artifacts/logs').glob('*/summary.json')).read_text())
            return status,report
    def test_default_reports_unavailable_without_claiming_success(self):
        status,report=self.run_plan()
        self.assertEqual(status,0)
        self.assertEqual([r['status'] for r in report['results']],['ready','ready','skipped','skipped','skipped'])
    def test_explicit_and_all_targets_fail_when_unavailable(self):
        self.assertEqual(self.run_plan(targets=['android'])[0],1)
        self.assertEqual(self.run_plan(strict=True)[0],1)
    def test_failure_is_recorded_and_other_builds_still_run(self):
        status,report=self.run_plan(targets=['linux','web'],check=False,fail=True)
        self.assertEqual(status,1)
        self.assertEqual([r['status'] for r in report['results']],['failed','passed'])
        self.assertEqual(report['results'][0]['exit_code'],7)
