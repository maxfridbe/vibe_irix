#!/usr/bin/env python3
"""Compile the Java-only launcher, scoped storage and NativeActivity bridge."""
from pathlib import Path
import os
import shutil
import subprocess
import sys

root = Path(__file__).resolve().parents[1]
sdk = Path(os.environ.get('ANDROID_HOME', str(Path.home() / 'android-sdk')))
classes = root / 'Artifacts/build/cargo/android-java/classes'
dex = root / 'Artifacts/build/cargo/android-java/dex'
shutil.rmtree(classes, ignore_errors=True)
shutil.rmtree(dex, ignore_errors=True)
classes.mkdir(parents=True, exist_ok=True)
dex.mkdir(parents=True, exist_ok=True)
javac = shutil.which('javac')
if not javac:
    sys.exit('Java compiler required: install openjdk-21-jdk-headless')
sources = sorted((root / 'android/java').rglob('*.java'))
subprocess.run([javac, '--release', '8', '-g', '-Xlint:-options', '-classpath', str(sdk / 'platforms/android-34/android.jar'), '-d', str(classes), *map(str, sources)], check=True)
subprocess.run([str(sdk / 'build-tools/34.0.0/d8'), '--min-api', '26', '--lib', str(sdk / 'platforms/android-34/android.jar'), '--output', str(dex), *map(str, classes.rglob('*.class'))], check=True)
print(dex / 'classes.dex')
