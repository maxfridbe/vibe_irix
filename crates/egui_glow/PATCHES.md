# Local GLES2 renderer

This is a local copy of `egui_glow` 0.29.1, from
<https://github.com/emilk/egui/tree/0.29.1/crates/egui_glow>.
Its upstream MIT and Apache-2.0 licenses and author credit are retained.

The ARMv7 port modifies the painter, shader selection and GLSL shaders for
OpenGL ES 2.0 compatibility. The root manifest applies this copy through
`[patch.crates-io]`; desktop and browser builds continue to use Bevy's renderer.
Review and retain these compatibility changes when updating from upstream.
