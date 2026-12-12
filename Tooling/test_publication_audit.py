import json
from pathlib import Path
import subprocess
import tempfile
import unittest
from audit_publication import audit, inspect

class PublicationAuditTests(unittest.TestCase):
    def test_personal_identifier_is_redacted_and_word_bounded(self):
        report=inspect(b'/home/private-login/project\nPRIVATE-LOGIN', 'fixture', ['private-login'])
        self.assertEqual(len(report),2)
        self.assertNotIn('private-login',json.dumps(report))
        self.assertEqual(inspect(b'notprivate-login', 'fixture', ['private-login']),[])
    def test_report_redacts_matched_values(self):
        token='gh'+'p_'+'x'*36
        report=inspect(token.encode(),'fixture')
        self.assertEqual(report[0]['rule'],'github-token')
        self.assertNotIn(token,json.dumps(report))
    def test_missing_history_is_not_reported_clean(self):
        with tempfile.TemporaryDirectory() as folder:
            root=Path(folder);(root/'.git').mkdir()
            report=audit(root)
            self.assertFalse(report['history']['available'])
    def test_export_inside_another_checkout_has_no_history(self):
        with tempfile.TemporaryDirectory() as folder:
            subprocess.run(['git','init','-q',folder],check=True)
            export=Path(folder)/'export'
            export.mkdir()
            self.assertFalse(audit(export)['history']['available'])

    def test_deleted_historical_secret_and_signing_file_are_found(self):
        with tempfile.TemporaryDirectory() as folder:
            root=Path(folder)
            def git(*args):
                return subprocess.check_output(['git','-C',folder,'-c','user.name=Audit fixture','-c','user.email=fixture@example.invalid',*args],stderr=subprocess.DEVNULL)
            git('init','-q')
            token='gh'+'p_'+'x'*36
            (root/'removed.txt').write_text(token)
            (root/'private.jks').write_bytes(b'non-secret test fixture')
            git('add','.');git('commit','-qm','fixture one')
            (root/'removed.txt').unlink();(root/'private.jks').unlink()
            git('add','-u');git('commit','-qm','fixture two')
            report=audit(root)
            self.assertTrue(report['history']['available'])
            self.assertEqual(report['history']['commits'],2)
            self.assertTrue(any(item['location'].startswith('git:') for item in report['findings']))
            self.assertIn('git-history:private.jks',report['private_files'])
            self.assertNotIn(token,json.dumps(report))
