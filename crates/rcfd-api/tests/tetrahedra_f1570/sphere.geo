// F-1570, ADR 1670: a sphere of diameter 1 in a box of 20 x 10 x 10 (it blocks 0.79 percent). `h` is the edge length on the sphere:
// gmsh -3 sphere.geo -setnumber h 0.10 -o sphere.msh
DefineConstant[ h = 0.10 ];
SetFactory("OpenCASCADE");
Sphere(1) = {0, 0, 0, 0.5};
Box(2) = {-6, -5, -5, 20, 10, 10};
BooleanDifference(3) = { Volume{2}; Delete; }{ Volume{1}; Delete; };
e = 1e-3;
Physical Surface("inlet") = { Surface In BoundingBox {-6-e, -5-e, -5-e, -6+e, 5+e, 5+e} };
Physical Surface("outlet") = { Surface In BoundingBox {14-e, -5-e, -5-e, 14+e, 5+e, 5+e} };
Physical Surface("sides") = { Surface In BoundingBox {-6-e, -5-e, -5-e, 14+e, -5+e, 5+e}, Surface In BoundingBox {-6-e, 5-e, -5-e, 14+e, 5+e, 5+e},
  Surface In BoundingBox {-6-e, -5-e, -5-e, 14+e, 5+e, -5+e}, Surface In BoundingBox {-6-e, -5-e, 5-e, 14+e, 5+e, 5+e} };
body() = Surface In BoundingBox {-1, -1, -1, 1, 1, 1};
Physical Surface("body") = { body() };
Physical Volume("fluid") = {3};
Field[1] = Distance; Field[1].SurfacesList = {body()}; Field[1].Sampling = 60;
Field[2] = Threshold; Field[2].InField = 1; Field[2].SizeMin = h; Field[2].SizeMax = 12*h; Field[2].DistMin = 0.1; Field[2].DistMax = 4;
Field[3] = Box; Field[3].VIn = 2.5*h; Field[3].VOut = 12*h; Field[3].XMin = 0; Field[3].XMax = 4;
Field[3].YMin = -0.8; Field[3].YMax = 0.8; Field[3].ZMin = -0.8; Field[3].ZMax = 0.8; Field[3].Thickness = 2;
Field[4] = Min; Field[4].FieldsList = {2, 3};
Background Field = 4;
Mesh.MeshSizeExtendFromBoundary = 0; Mesh.MeshSizeFromPoints = 0; Mesh.MeshSizeFromCurvature = 0;
Mesh.Algorithm3D = 10; Mesh.Optimize = 1; Mesh.MshFileVersion = 4.1;
