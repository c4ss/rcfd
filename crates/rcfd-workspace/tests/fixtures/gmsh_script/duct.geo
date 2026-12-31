// A duct with an elliptic section of half axes s and 1 / s, so of one area, and of length 6 (F-1572, ADR 1758).
DefineConstant[
  s = {1, Min 0.5, Max 2, Name "Shape/s"},
  top = {10, Name "Shape/largest s"}
];
If (s > top)
  Error("no shape for s = %g", s);
  Abort;
EndIf
nc = 6; nr = 5; nz = 21; core = 0.5;
// the section: straight edges between 4 nc points of the ellipse, around a square core
n = 4 * nc;
For i In {0:n-1}
  t = Pi * (2 * i / n - 3 / 4);
  Point(100 + i) = {s * Cos(t), Sin(t) / s, 0};
EndFor
For i In {0:n-1}
  Line(100 + i) = {100 + i, 100 + (i + 1) % n};
EndFor
For i In {0:3}
  t = Pi * (i / 2 - 3 / 4);
  Point(1 + i) = {core * s * Cos(t), core * Sin(t) / s, 0};
EndFor
For i In {0:3}
  Line(1 + i) = {1 + i, 1 + (i + 1) % 4};
  Line(11 + i) = {1 + i, 100 + i * nc};
EndFor
Curve Loop(1) = {1:4};
Plane Surface(1) = {1};
For i In {0:3}
  j = (i + 1) % 4;
  Curve Loop(2 + i) = {11 + i, 100 + i * nc : 99 + (i + 1) * nc, -(11 + j), -(1 + i)};
  Plane Surface(2 + i) = {2 + i};
  Transfinite Surface {2 + i} = {1 + i, 100 + i * nc, 100 + j * nc, 1 + j};
EndFor
Transfinite Surface {1};
Transfinite Curve {1:4} = nc + 1;
Transfinite Curve {11:14} = nr + 1;
Transfinite Curve {100 : 99 + n} = 2;
Recombine Surface {1:5};
ends[] = {};
volumes[] = {};
walls[] = {};
For i In {1:5}
  out[] = Extrude {0, 0, 6} { Surface{i}; Layers{nz}; Recombine; };
  ends[] += out[0];
  volumes[] += out[1];
  If (i > 1)
    walls[] += out[{3 : 2 + nc}];
  EndIf
EndFor
Physical Surface("inlet") = {1:5};
Physical Surface("outlet") = ends[];
Physical Surface("wall") = walls[];
Physical Volume("fluid") = volumes[];
