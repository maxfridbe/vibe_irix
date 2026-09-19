# Utah teapot geometry

`fg_teapot_data.h` is the original freeglut geometry source, including its
permission notice and historical attribution. Source:
https://github.com/freeglut/freeglut/blob/master/src/fg_teapot_data.h

`REVISION` records the upstream revision inspected. `demos/teapot-mesh.ts` is a
576-triangle tessellation of the ten teapot Bezier patches, with body patches
rotated across four quadrants and handle/spout mirrored. Coordinates are centered
and scaled for the Vibe IRIX demonstration. It is a local TypeScript module;
no special teapot primitive is built into the scripting API.

Regenerate the embedded module with `python3 Tooling/generate_teapot.py`.
