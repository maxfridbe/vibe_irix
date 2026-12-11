import tempfile
import unittest
import zipfile
from pathlib import Path
from apk_checks import check_resource_table, check_static_cpp_symbols, check_js_value_representation
from android_targets import ANDROID_TARGETS, check_apk_abi

class ApkChecks(unittest.TestCase):
    def test_package_must_match_requested_abi(self):
        for architecture, (abi, _) in ANDROID_TARGETS.items():
            library = f'lib/{abi}/libvibe_irix.so'
            with self.subTest(architecture=architecture):
                self.assertEqual(check_apk_abi([library], architecture), library)
                with self.assertRaisesRegex(ValueError, 'Expected only'):
                    check_apk_abi([], architecture)
                with self.assertRaisesRegex(ValueError, 'Missing application'):
                    check_apk_abi([f'lib/{abi}/libwrong.so'], architecture)
                for other_abi, _ in ANDROID_TARGETS.values():
                    if other_abi != abi:
                        with self.assertRaisesRegex(ValueError, 'Expected only'):
                            check_apk_abi([f'lib/{other_abi}/libvibe_irix.so'], architecture)
                        with self.assertRaisesRegex(ValueError, 'Expected only'):
                            check_apk_abi([library, f'lib/{other_abi}/libvibe_irix.so'], architecture)

    def test_nan_boxed_runtime_is_rejected(self):
        with self.assertRaisesRegex(ValueError, 'jsvalue-enum'):
            check_js_value_representation(b'ELF\0this platform is not compatible with a nan-boxed `JsValueInner`')
        check_js_value_representation(b'ELF\0portable runtime')

    def test_missing_cpp_runtime_is_rejected(self):
        for symbol in ('__cxa_pure_virtual', '_Znwm', '__gxx_personality_v0'):
            with self.subTest(symbol=symbol), self.assertRaisesRegex(ValueError, r'Unresolved C\+\+'):
                check_static_cpp_symbols(f'80: 00000000 0 NOTYPE GLOBAL DEFAULT UND {symbol}')

    def test_platform_hooks_and_defined_cpp_symbols_pass(self):
        check_static_cpp_symbols('''
 1: 00000000 0 FUNC GLOBAL DEFAULT UND __cxa_finalize@LIBC (2)
 2: 00000000 0 FUNC GLOBAL DEFAULT UND __cxa_atexit@LIBC (2)
 3: 00100000 24 FUNC GLOBAL DEFAULT 12 __cxa_pure_virtual
 4: 00000000 0 FUNC WEAK DEFAULT UND optional_function
''')

    def make_apk(self, path, compression, misalign=False):
        with zipfile.ZipFile(path, "w") as apk:
            if misalign:
                apk.writestr("x", b"xx", compress_type=zipfile.ZIP_STORED)
            apk.writestr("resources.arsc", b"resource table", compress_type=compression)

    def test_stored_aligned_table_passes(self):
        with tempfile.TemporaryDirectory() as directory:
            path = Path(directory) / "app.apk"
            self.make_apk(path, zipfile.ZIP_STORED)
            check_resource_table(path)

    def test_compressed_table_is_rejected(self):
        with tempfile.TemporaryDirectory() as directory:
            path = Path(directory) / "app.apk"
            self.make_apk(path, zipfile.ZIP_DEFLATED)
            with self.assertRaisesRegex(ValueError, "compressed"):
                check_resource_table(path)

    def test_unaligned_table_is_rejected(self):
        with tempfile.TemporaryDirectory() as directory:
            path = Path(directory) / "app.apk"
            self.make_apk(path, zipfile.ZIP_STORED, misalign=True)
            with self.assertRaisesRegex(ValueError, "aligned"):
                check_resource_table(path)

if __name__ == "__main__":
    unittest.main()
