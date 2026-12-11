# Implementation screenshots

These are captures of the implemented UI, not design mockups.

- `web-desktop.png` shows the integrated WASM package in Chromium with WebGL2 via Mesa.
- `android-x86_64.png` shows the integrated x86_64 release on an Android emulator after tapping **Kbd**.
- `android-armv7.png`: existing capture supplied with the ARMv7 port, showing
  its GLES2 desktop. It predates the multi-ABI build integration and is not
  evidence that the integrated ARM64/x86 packages have been run.

- `horizontal-toolchest.png`, `horizontal-touch-controls.png`: horizontal layout with classic and large controls.
- `native-horizontal-toolchest.png`, `native-horizontal-menu.png`: orientation changed through native Settings input, followed by opening the horizontal Desktop menu.
- `native-desktop.png` and `keyboard.png` show the integrated Linux release under Xvfb with software OpenGL. Click **Kbd** on the Toolchest to reproduce the second view.
- `native-wheel-zoom.png`, `native-wheel-restored.png`: Ctrl+wheel up/down over the icon thumbwheel scales the shell and then restores its layout.
- `native-scaled.png`: same native app after keyboard zoom from 100% to 110%.
- `native-settings.png`: Desktop Settings opened through native mouse input at 110% scale.
- `native-touch-pen.png`, `native-hold-menu.png`: large controls and a pointer-only pen context menu through native input.
- `native-140-percent.png`: after Ctrl+minus reduces the whole interface from 150% to 140%.
- `native-resized.png`, `native-resized-reset.png`: native viewport reduced to 960×600, before and after Ctrl+0 resets scale.
- `native-150-percent.png`: native interface at 150% keyboard zoom with touch/pen controls active.
- `independent-icon-zoom.png`: Directory View icons at 100 px alongside an independently sized Icon Catalog.
- `touch-pen-controls.png`: larger controls and window chrome for touch and pen.
- `catalog-controls.png`: large vector icons, the vertical catalog zoom wheel and arrow-ended scrollbar based on the additional controls reference.
- `desktop.png`, `vector-settings.png`, `scaled-ui.png`: the same egui UI tessellated and rasterized by the display-independent capture example.

Reproduce native captures with `Tooling/native-smoke.py` as documented in the root README. Reproduce CPU captures with `cargo run --example capture`.

For a fresh Android capture, launch the installed app on a test device and run
`adb exec-out screencap -p > screenshots/android-armv7.png` (select the device
with `-s` when needed). Review the capture before committing it; keep personal
notifications, device identifiers and host directories out of published images.
