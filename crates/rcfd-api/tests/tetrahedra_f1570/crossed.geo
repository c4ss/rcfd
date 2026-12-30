// F-1570, ADR 1670: a free shape with inner edges, two crossed ellipsoids, in a box and with cell sizes like those of the run that
// showed the fault. It has no published drag; it is the held-out shape of the record.
DefineConstant[ h = 0.045 ];
SetFactory("OpenCASCADE");
Sphere(1) = {0, 0, 0, 0.5};
Dilate {{0, 0, 0}, {1.0, 0.45, 0.6}} { Volume{1}; }
Rotate {{0, 0, 1}, {0, 0, 0}, -Pi/8} { Volume{1}; }
Sphere(2) = {0.05, 0, 0, 0.5};
Dilate {{0.05, 0, 0}, {0.3, 0.9, 0.35}} { Volume{2}; }
Rotate {{1, 0, 0}, {0, 0, 0}, Pi/5} { Volume{2}; }
u() = BooleanUnion{ Volume{1}; Delete; }{ Volume{2}; Delete; };
Box(4) = {-3, -2.5, -2.5, 10, 5, 5};
BooleanDifference(50) = { Volume{4}; Delete; }{ Volume{u()}; Delete; };
e = 1e-3;
Physical Surface("inlet") = { Surface In BoundingBox {-3-e, -2.5-e, -2.5-e, -3+e, 2.5+e, 2.5+e} };
Physical Surface("outlet") = { Surface In BoundingBox {7-e, -2.5-e, -2.5-e, 7+e, 2.5+e, 2.5+e} };
Physical Surface("sides") = { Surface In BoundingBox {-3-e, -2.5-e, -2.5-e, 7+e, -2.5+e, 2.5+e}, Surface In BoundingBox {-3-e, 2.5-e, -2.5-e, 7+e, 2.5+e, 2.5+e},
  Surface In BoundingBox {-3-e, -2.5-e, -2.5-e, 7+e, 2.5+e, -2.5+e}, Surface In BoundingBox {-3-e, -2.5-e, 2.5-e, 7+e, 2.5+e, 2.5+e} };
body() = Surface In BoundingBox {-2, -2, -2, 2, 2, 2};
Physical Surface("body") = { body() };
Physical Volume("fluid") = {50};
Field[1] = Distance; Field[1].SurfacesList = {body()}; Field[1].Sampling = 60;
Field[2] = Threshold; Field[2].InField = 1; Field[2].SizeMin = h; Field[2].SizeMax = 0.5; Field[2].DistMin = 0.08; Field[2].DistMax = 2.5;
Field[3] = Box; Field[3].VIn = 0.13; Field[3].VOut = 0.5; Field[3].XMin = 0; Field[3].XMax = 4;
Field[3].YMin = -0.8; Field[3].YMax = 0.8; Field[3].ZMin = -0.8; Field[3].ZMax = 0.8; Field[3].Thickness = 1;
Field[4] = Min; Field[4].FieldsList = {2, 3};
Background Field = 4;
Mesh.MeshSizeExtendFromBoundary = 0; Mesh.MeshSizeFromPoints = 0; Mesh.MeshSizeFromCurvature = 0;
Mesh.Algorithm3D = 10; Mesh.Optimize = 1; Mesh.MshFileVersion = 4.1;
