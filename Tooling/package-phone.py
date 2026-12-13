#!/usr/bin/env python3
"""Compress and re-sign cargo-apk's uncompressed package for test delivery."""
from pathlib import Path
import argparse
import os
import subprocess
import tempfile
import tomllib
import zipfile
import xml.etree.ElementTree as ET
import re
from version import formats, parse
from package_notices import package as package_notices
from apk_checks import check_embedded_assets, check_resource_table, check_static_cpp_symbols, check_js_value_representation
from android_targets import ANDROID_TARGETS, check_apk_abi

parser = argparse.ArgumentParser(description=__doc__)
parser.add_argument("--release", action="store_true", help="Package the optimized release build")
parser.add_argument('--arch', choices=ANDROID_TARGETS, required=True)
args = parser.parse_args()
profile = "release" if args.release else "debug"
root = Path(__file__).resolve().parents[1]
sdk = Path(os.environ.get('ANDROID_HOME', str(Path.home() / 'android-sdk')))
ndk = Path(os.environ.get('ANDROID_NDK_HOME', str(sdk / 'ndk/26.1.10909125')))
build_tools = sdk / 'build-tools/34.0.0'
source = root / f'Artifacts/build/cargo/{profile}/apk/vibe_irix.apk'
version, cargo_version, version_code = formats(*parse((root / 'version.txt').read_text().strip()))
assert tomllib.loads((root / 'Cargo.toml').read_text())['package']['version'] == cargo_version
aapt = str(build_tools / 'aapt')
badging = subprocess.check_output([aapt, 'dump', 'badging', str(source)], text=True)
assert re.search(r"versionName='([^']+)'", badging)[1] == cargo_version, "APK is stale: rebuild before packaging"
with zipfile.ZipFile(source) as apk:
    so_name = check_apk_abi(apk.namelist(), args.arch)
destination = root / f'Artifacts/packages/android/{version}/vibe-irix-{version}-{args.arch}-{profile}.apk'
destination.parent.mkdir(parents=True, exist_ok=True)
subprocess.run(['python3', str(root / 'Tooling/build-android-java.py')], check=True)
if args.release:
    assert 'application-debuggable' not in badging, 'Release APK must not be debuggable'
with tempfile.TemporaryDirectory(prefix='irix-apk-') as work:
    work = Path(work)
    manifest = ET.parse(source.parent / 'AndroidManifest.xml')
    namespace = '{http://schemas.android.com/apk/res/android}'
    manifest.getroot().set(namespace + 'versionName', version)
    manifest.getroot().set(namespace + 'versionCode', str(version_code))
    ET.SubElement(manifest.getroot(), 'uses-permission', {namespace + 'name': 'android.permission.INTERNET'})
    application = manifest.getroot().find('application')
    application.set(namespace + 'usesCleartextTraffic', 'true')
    application.set(namespace + 'icon', '@mipmap/ic_launcher')
    application.set(namespace + 'hasCode', 'true')
    ET.SubElement(application, 'provider', {
        namespace + 'name': 'org.vibe.irix.ShareProvider',
        namespace + 'authorities': 'org.vibe.irix.share',
        namespace + 'exported': 'false',
        namespace + 'grantUriPermissions': 'true',
    })
    native = application.find('activity')
    native.set(namespace + 'name', 'org.vibe.irix.VibeActivity')
    native.set(namespace + 'launchMode', 'singleTask')
    native.set(namespace + 'exported', 'true')
    for intent in list(native.findall('intent-filter')):
        native.remove(intent)
    ET.SubElement(application, 'activity', {
        namespace + 'name': 'org.vibe.irix.LauncherActivity',
        namespace + 'exported': 'true',
        namespace + 'theme': '@android:style/Theme.DeviceDefault.NoActionBar',
    })
    ET.SubElement(native, 'meta-data', {namespace + 'name': 'android.app.shortcuts', namespace + 'resource': '@xml/shortcuts'})
    intent = ET.SubElement(native, 'intent-filter')
    ET.SubElement(intent, 'action', {namespace + 'name': 'android.intent.action.MAIN'})
    ET.SubElement(intent, 'category', {namespace + 'name': 'android.intent.category.LAUNCHER'})
    manifest.write(work / 'AndroidManifest.xml', encoding='utf-8', xml_declaration=True)
    resources = work / 'resources.apk'
    subprocess.run([aapt, 'package', '-f', '-M', str(work / 'AndroidManifest.xml'),
        '-S', str(root / 'assets/android-res'), '-I', str(sdk / 'platforms/android-34/android.jar'),
        '-F', str(resources)], check=True)
    with zipfile.ZipFile(resources) as bundle:
        replacement = {name: bundle.read(name) for name in bundle.namelist()}
    library = work / 'libvibe_irix.so'
    with zipfile.ZipFile(source) as apk:
        check_apk_abi(apk.namelist(), args.arch)
        library.write_bytes(apk.read(so_name))
        check_js_value_representation(library.read_bytes())
        subprocess.run([str(ndk / 'toolchains/llvm/prebuilt/linux-x86_64/bin/llvm-strip'), '--strip-unneeded', str(library)], check=True)
        symbols = subprocess.check_output([str(ndk / 'toolchains/llvm/prebuilt/linux-x86_64/bin/llvm-readelf'), '--dyn-syms', '--wide', str(library)], text=True)
        check_static_cpp_symbols(symbols)
        print('Native C++ runtime: no unresolved required symbols')
        notices = package_notices(work / "notices", android=True)
        with zipfile.ZipFile(work / 'unsigned.apk', 'w', compression=zipfile.ZIP_DEFLATED, compresslevel=9) as packed:
            for entry in apk.infolist():
                if entry.filename == 'classes.dex' or entry.filename.startswith(('META-INF/', 'res/')) or entry.filename in replacement:
                    continue
                data = library.read_bytes() if entry.filename == so_name else apk.read(entry)
                packed.writestr(entry.filename, data)
            packed.write(root / 'Artifacts/build/cargo/android-java/dex/classes.dex', 'classes.dex')
            for name, data in replacement.items():
                packed.writestr(name, data, compress_type=zipfile.ZIP_STORED if name == "resources.arsc" else zipfile.ZIP_DEFLATED)
            for notice in notices.rglob("*"):
                if notice.is_file():
                    packed.write(notice, "assets/third-party/" + str(notice.relative_to(notices)))
    subprocess.run([str(build_tools / 'zipalign'), '-f', '4', str(work / 'unsigned.apk'), str(work / 'aligned.apk')], check=True)
    subprocess.run([str(build_tools / 'apksigner'), 'sign', '--ks', str(Path.home() / '.android/debug.keystore'), '--ks-key-alias', 'androiddebugkey', '--ks-pass', 'pass:android', '--key-pass', 'pass:android', '--out', str(destination), str(work / 'aligned.apk')], check=True)
subprocess.run([str(build_tools / 'apksigner'), 'verify', '--verbose', str(destination)], check=True)
check_resource_table(destination)
with zipfile.ZipFile(destination) as apk:
    shipped_library = check_apk_abi(apk.namelist(), args.arch)
    assets = root / "assets"
    embedded = [*sorted((assets / "fonts").glob("*.ttf")),
                assets / "branding/logo.png", assets / "wasm/sqlite3.wasm"]
    check_embedded_assets(apk, shipped_library,
                          ((path.relative_to(assets).as_posix(), path.read_bytes()) for path in embedded))
print('Verified embedded fonts, logo and SQLite without loose copies')
print('Resource table: uncompressed and four-byte aligned')
final_badging = subprocess.check_output([aapt, 'dump', 'badging', str(destination)], text=True)
assert f"versionName='{version}'" in final_badging and f"versionCode='{version_code}'" in final_badging
assert 'application-icon' in final_badging
assert "launchable-activity: name='org.vibe.irix.VibeActivity'" in final_badging, 'The app icon must open the desktop directly'
if args.release:
    assert 'application-debuggable' not in final_badging
print(f'{destination}: {destination.stat().st_size / 1024**2:.1f} MiB')
