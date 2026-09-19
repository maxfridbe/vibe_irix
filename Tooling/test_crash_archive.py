"""Round-trip the production Java tar/gzip writer with text and binary reports."""
from pathlib import Path
import subprocess
import tarfile
import tempfile
import unittest

ROOT = Path(__file__).resolve().parents[1]

class CrashArchiveTest(unittest.TestCase):
    def test_reports_roundtrip_without_binary_corruption(self):
        with tempfile.TemporaryDirectory() as directory:
            work = Path(directory)
            source = work / 'ArchiveProbe.java'
            source.write_text('''package org.vibe.irix;
import java.io.*;
public class ArchiveProbe {
  public static void main(String[] args) throws Exception {
    try(TarGzip tar=new TarGzip(new FileOutputStream(args[0]))) {
      for(int i=1;i<args.length;i++){File file=new File(args[i]);tar.add(file.getName(),file);}
    }
  }
}''')
            subprocess.run(['javac', '-d', str(work), str(ROOT/'android/java/org/vibe/irix/TarGzip.java'), str(source)], check=True)
            reports = {'panic-java.txt': 'Exception: test Ω\n\tat native load\n'.encode(), 'native.pb': bytes(range(256))*5, 'empty.txt': b''}
            for name, data in reports.items():
                (work/name).write_bytes(data)
            archive = work/'logs.tar.gz'
            subprocess.run(['java', '-cp', str(work), 'org.vibe.irix.ArchiveProbe', str(archive), *[str(work/name) for name in reports]], check=True)
            with tarfile.open(archive, 'r:gz') as bundle:
                self.assertEqual(set(bundle.getnames()), set(reports))
                for name, data in reports.items():
                    self.assertEqual(bundle.extractfile(name).read(), data)

if __name__ == '__main__':
    unittest.main()
