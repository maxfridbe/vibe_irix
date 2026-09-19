# GLTeapot icon

The original GLTeapot vector icon comes from Haiku, not IRIX:
https://github.com/haiku/haiku/blob/master/src/apps/glteapot/GLTeapot.rdef

`REVISION` records the upstream revision inspected. `GLTeapot.rdef` is the
original resource file; `GLTeapot.hvif` is its `vector_icon` hex payload decoded
without modification. `assets/branding/glteapot.svg` is a vector conversion using
threedeyes/hvif-tools commit 3789a261230fd6faad0dfda3b7b2743a2d878125:

```sh
icon2icon vendor/haiku/GLTeapot.hvif assets/branding/glteapot.svg
```

Haiku's repository license is retained as `License.md`, together with the
GLTeapot directory's Be Sample Code license. The resource identifies GLTeapot
©2006–2009 Haiku, Inc. This project does not include the original executable.
