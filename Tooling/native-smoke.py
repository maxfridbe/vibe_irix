#!/usr/bin/env python3
"""Run under xvfb-run. Captures the full composited X window, including egui."""
from pathlib import Path
import os
import tempfile
import atexit
import subprocess
import time
from PIL import Image
from Xlib import display, X

root = Path(__file__).resolve().parents[1]
os.chdir(root)
output = root / 'screenshots'
output.mkdir(parents=True, exist_ok=True)
log = open(root / 'Artifacts/build/cargo/native-smoke.log', 'w')
profile = tempfile.TemporaryDirectory(prefix='native-smoke-', dir=root / 'Artifacts/build')
atexit.register(profile.cleanup)
env = dict(os.environ, XDG_CONFIG_HOME=profile.name + '/config', XDG_DATA_HOME=profile.name + '/data')
app = subprocess.Popen([str(root / 'Artifacts/build/cargo/debug/vibe_irix')], stdout=log, stderr=subprocess.STDOUT, env=env)
try:
    window = None
    for _ in range(100):
        if app.poll() is not None:
            raise RuntimeError('Native app exited; see Artifacts/build/cargo/native-smoke.log')
        result = subprocess.run(['xdotool','search','--name','Vibe IRIX'],capture_output=True,text=True)
        if result.returncode == 0:
            window = result.stdout.splitlines()[0]
            break
        time.sleep(0.1)
    if not window:
        raise RuntimeError('No application window appeared')
    subprocess.run(['xdotool','windowfocus',window],check=True)
    time.sleep(2)
    connection = display.Display()
    screen = connection.create_resource_object('window', int(window))
    def capture(name):
        geometry = screen.get_geometry()
        raw = screen.get_image(0,0,geometry.width,geometry.height,X.ZPixmap,0xffffffff)
        image = Image.frombytes('RGB',(geometry.width,geometry.height),raw.data,'raw','BGRX')
        if len(image.getcolors(geometry.width*geometry.height) or []) < 100:
            raise RuntimeError('Screenshot has no rendered UI')
        image.save(output / name)
        return image
    baseline = capture('native-desktop.png')
    # Scale scrubbing keeps its physical drag origin as the whole UI changes size.
    subprocess.run(['xdotool','mousemove','285','780','mousedown','1'],check=True)
    time.sleep(0.1)
    subprocess.run(['xdotool','mousemove','385','780'],check=True)
    time.sleep(0.5)
    scrubbed = capture('native-scale-drag.png')
    assert baseline.getpixel((195,30)) != scrubbed.getpixel((195,30)), 'Percentage drag did not zoom'
    time.sleep(0.4)
    resting = capture('native-scale-drag-rest.png')
    assert scrubbed.crop((33,21,280,355)).tobytes() == resting.crop((33,21,280,355)).tobytes(), 'Zoom drifted while pointer rested'
    subprocess.run(['xdotool','mousemove','120','780'],check=True)
    time.sleep(0.5)
    subprocess.run(['xdotool','mouseup','1'],check=True)
    thirty = capture('native-30-percent.png')
    assert baseline.getpixel((70,110)) != thirty.getpixel((70,110)), 'Drag did not shrink desktop'
    subprocess.run(['xdotool','keydown','ctrl'],check=True)
    time.sleep(0.1)
    subprocess.run(['xdotool','key','0'],check=True)
    time.sleep(0.1)
    subprocess.run(['xdotool','keyup','ctrl'],check=True)
    time.sleep(0.5)
    restored = capture('native-scale-drag-reset.png')
    assert baseline.crop((22,14,189,238)).tobytes() == restored.crop((22,14,189,238)).tobytes(), 'Reset after scale drag failed'

    # Ctrl-wheel must scale the shell without changing the Directory View thumbwheel.
    subprocess.run(['xdotool','mousemove','290','207','keydown','ctrl'],check=True)
    time.sleep(0.2)
    subprocess.run(['xdotool','click','4'],check=True)
    time.sleep(0.4)
    wheel_up = capture('native-wheel-zoom.png')
    assert baseline.getpixel((195,30)) != wheel_up.getpixel((195,30)), 'Ctrl-wheel did not enlarge Toolchest'
    subprocess.run(['xdotool','click','5'],check=True)
    time.sleep(0.3)
    subprocess.run(['xdotool','keyup','ctrl'],check=True)
    time.sleep(0.3)
    wheel_reset = capture('native-wheel-restored.png')
    assert baseline.crop((22,14,189,238)).tobytes() == wheel_reset.crop((22,14,189,238)).tobytes(), 'Ctrl-wheel roundtrip did not restore scale'

    # Native key events verify Bevy input, egui scaling, and GPU transforms agree.
    subprocess.run(['xdotool','keydown','ctrl','shift'],check=True)
    time.sleep(0.2)
    subprocess.run(['xdotool','key','equal'],check=True)
    time.sleep(0.2)
    subprocess.run(['xdotool','keyup','shift','ctrl'],check=True)
    time.sleep(0.6)
    zoomed = capture('native-scaled.png')
    assert baseline.getpixel((195,30)) != zoomed.getpixel((195,30)), 'Toolchest did not scale'
    # Hit the scaled Desktop menu and open its settings item.
    subprocess.run(['xdotool','mousemove','66','66','click','1'],check=True)
    time.sleep(0.3)
    subprocess.run(['xdotool','mousemove','300','138','click','1'],check=True)
    time.sleep(0.5)
    settings_image=capture('native-settings.png')
    assert settings_image.getpixel((390,250)) != zoomed.getpixel((390,250)), 'Settings did not open from scaled pointer input'
    # Enable large controls, then emulate a pointer-only pen press-and-hold.
    subprocess.run(['xdotool','mousemove','480','443','click','1'],check=True)
    time.sleep(0.6)
    touch_image = capture('native-touch-pen.png')
    assert touch_image.getpixel((70,310)) != settings_image.getpixel((70,310)), 'Toolchest targets did not enlarge'
    subprocess.run(['xdotool','mousemove','196','449','mousedown','1'],check=True)
    time.sleep(1.0)
    hold_image = capture('native-hold-menu.png')
    subprocess.run(['xdotool','mouseup','1'],check=True)
    time.sleep(0.2)
    assert touch_image.crop((180,430,350,530)).tobytes() != hold_image.crop((180,430,350,530)).tobytes(), 'Pen hold produced no context feedback'
    subprocess.run(['xdotool','key','Escape'],check=True)
    # Verify further host-managed scaling with the larger controls active.
    for _ in range(4):
        subprocess.run(['xdotool','keydown','ctrl'],check=True)
        time.sleep(0.2)
        subprocess.run(['xdotool','key','equal'],check=True)
        time.sleep(0.2)
        subprocess.run(['xdotool','keyup','ctrl'],check=True)
        time.sleep(0.2)
    large_image = capture('native-150-percent.png')
    subprocess.run(['xdotool','keydown','ctrl'],check=True)
    time.sleep(0.2)
    subprocess.run(['xdotool','key','minus'],check=True)
    time.sleep(0.2)
    subprocess.run(['xdotool','keyup','ctrl'],check=True)
    time.sleep(0.4)
    smaller = capture('native-140-percent.png')
    assert smaller.getpixel((310,80)) != large_image.getpixel((310,80)), 'Ctrl+minus did not shrink the Toolchest'
    subprocess.run(['xdotool','windowsize',window,'960','600'],check=True)
    time.sleep(0.6)
    resized = capture('native-resized.png')
    assert resized.size == (960,600), 'Native viewport did not resize'
    subprocess.run(['xdotool','keydown','ctrl'],check=True)
    time.sleep(0.2)
    subprocess.run(['xdotool','key','0'],check=True)
    time.sleep(0.2)
    subprocess.run(['xdotool','keyup','ctrl'],check=True)
    time.sleep(0.4)
    reset_image = capture('native-resized-reset.png')
    subprocess.run(['xdotool','mousemove','610','362','click','1'],check=True)
    time.sleep(0.5)
    horizontal = capture('native-horizontal-toolchest.png')
    assert horizontal.getpixel((280,30)) != reset_image.getpixel((280,30)), 'Horizontal Toolchest did not appear'
    subprocess.run(['xdotool','mousemove','75','76','click','1'],check=True)
    time.sleep(0.3)
    capture('native-horizontal-menu.png')
    print('Native UI rendered; Ctrl-wheel roundtrip, shifted Ctrl+plus, Ctrl+minus/reset, viewport resize, horizontal Toolchest/menu, scaled pointer input and pen hold checked.')
    print('Screenshots saved to screenshots/native-*.png')
finally:
    app.terminate()
    try:
        app.wait(timeout=5)
    except subprocess.TimeoutExpired:
        app.kill()
        app.wait()
    log.close()
