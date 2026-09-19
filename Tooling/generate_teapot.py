#!/usr/bin/env python3
"""Rebuild the embedded Utah teapot module from the licensed freeglut input."""
import json
import math
from pathlib import Path
import re

ROOT = Path(__file__).resolve().parents[1]
source = (ROOT / 'vendor/freeglut/fg_teapot_data.h').read_text()
patch_text = source.split('static int patchdata_teapot')[1].split('};')[0].split('=')[1]
patches = [list(map(int, re.findall(r'\d+', p))) for p in re.findall(r'\{([^{}]+)\}', patch_text)]
point_text = source.split('static GLfloat cpdata_teapot')[1].split('};')[0].split('=')[1]
points = [list(map(float, re.findall(r'-?\d+\.\d+', p))) for p in re.findall(r'\{([^{}]+)\}', point_text)]

def evaluate(patch, u, v):
    a = [(1-u)**3, 3*u*(1-u)**2, 3*u*u*(1-u), u**3]
    b = [(1-v)**3, 3*v*(1-v)**2, 3*v*v*(1-v), v**3]
    return [sum(a[i]*b[j]*points[patch[i*4+j]][k] for i in range(4) for j in range(4)) for k in range(3)]

triangles = []
for index, patch in enumerate(patches):
    for quadrant in range(4 if index < 6 else 2):
        def vertex(u, v):
            x, y, z = evaluate(patch, u, v)
            if index < 6:
                angle = quadrant * math.pi / 2
                x, y = x*math.cos(angle)-y*math.sin(angle), x*math.sin(angle)+y*math.cos(angle)
            elif quadrant:
                y = -y
            return [round(x/2, 5), round((z-1.5)/2, 5), round(-y/2, 5)]
        for i in range(3):
            for j in range(3):
                a, b, c, d = vertex(i/3,j/3), vertex((i+1)/3,j/3), vertex((i+1)/3,(j+1)/3), vertex(i/3,(j+1)/3)
                triangles.extend([[a,b,c], [a,c,d]])
header = '// Utah teapot tessellated from freeglut Bezier patches. See vendor/freeglut/fg_teapot_data.h for license.\n'
(ROOT / 'demos/teapot-mesh.ts').write_text(header + 'module.exports = ' + json.dumps(triangles, separators=(',', ':')) + ';\n')
print(f'Generated {len(triangles)} triangles')
