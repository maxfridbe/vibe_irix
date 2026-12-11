import io
from pathlib import Path
import subprocess
import tempfile
import unittest

from prepare_publication import prepare, sanitize_stream


class PublicationExportTests(unittest.TestCase):
    def test_binary_lengths_and_text_redaction(self):
        binary = b'\0private-person\xff\ndata 10\n'
        stream = io.BytesIO(b'blob\nmark :1\ndata '+str(len(binary)).encode()+b'\n'+binary+
                            b'\nblob\nmark :2\ndata 14\nprivate-person\n')
        output = io.BytesIO()
        sanitize_stream(stream, output, ['private-person'])
        self.assertIn(binary, output.getvalue())
        self.assertTrue(output.getvalue().endswith(b'data 11\ncontributor\n'))

    def test_history_branches_tags_and_binary_are_preserved_without_identity(self):
        with tempfile.TemporaryDirectory() as folder:
            source, destination = Path(folder)/'source', Path(folder)/'public'
            source.mkdir()
            def git(*args):
                return subprocess.check_output(['git','-C',str(source),'-c','user.name=Private Person',
                                                '-c','user.email=private@example.invalid',*args],stderr=subprocess.DEVNULL)
            git('init','-q')
            (source/'notes.txt').write_text('Private Person\n/home/private-login/project\n')
            (source/'image.bin').write_bytes(b'\0\xff\r\n\x01')
            git('add','.'); git('commit','-qm','Private Person initial commit')
            git('branch','base')
            git('tag','-a','v1','-m','Private Person release')
            (source/'notes.txt').unlink()
            git('add','-u'); git('commit','-qm','Remove notes')
            original = git('rev-parse','HEAD')
            report = prepare(source,destination,['private-login'])
            self.assertEqual(report['findings'],[])
            self.assertEqual(report['history']['commits'],2)
            self.assertEqual(git('rev-parse','HEAD'),original)
            def public(*args):
                return subprocess.check_output(['git','-C',str(destination),*args],stderr=subprocess.DEVNULL)
            self.assertEqual(public('show','base:notes.txt'),b'contributor\n/home/contributor/project\n')
            self.assertEqual(public('show','v1:image.bin'),b'\0\xff\r\n\x01')
            self.assertEqual(public('remote'),b'')
            self.assertNotIn(b'Private Person',public('log','--all','--format=fuller'))
            refs=public('for-each-ref','--format=%(refname)')
            self.assertNotIn(b'refs/original',refs)
            self.assertNotEqual(public('rev-parse','HEAD'),original)
            with self.assertRaisesRegex(ValueError,'must not exist'):
                prepare(source,destination)
