// F-1570, ADR 1670 amendment 4: half of a round duct of diameter 1 with a bend of 90 degrees (radius 1.5 to its axis), 2 long
// before it and 4 after it; the plane z = 0 is a symmetry plane.
DefineConstant[ h = 0.07 ];
SetFactory("OpenCASCADE");
Cylinder(1) = {-2, 0, 0, 2, 0, 0, 0.5};
Disk(100) = {0, 0, 0, 0.5};
Rotate {{0, 1, 0}, {0, 0, 0}, Pi/2} { Surface{100}; }
b[] = Extrude {{0, 0, 1}, {0, 1.5, 0}, Pi/2} { Surface{100}; };
Cylinder(20) = {1.5, 1.5, 0, 0, 4, 0, 0.5};
d() = BooleanUnion{ Volume{1}; Delete; }{ Volume{b[1], 20}; Delete; };
Box(40) = {-3, -2, 0, 7, 9, 2};
v() = BooleanIntersection{ Volume{d()}; Delete; }{ Volume{40}; Delete; };
e = 1e-3;
all() = Boundary{ Volume{v()}; };
in() = Surface In BoundingBox {-2-e, -1, -e, -2+e, 1, 1};
out() = Surface In BoundingBox {0.5, 5.5-e, -e, 2.5, 5.5+e, 1};
mid() = Surface In BoundingBox {-3, -1, -e, 3, 6, e};
Physical Surface("inlet") = { in() };
Physical Surface("outlet") = { out() };
Physical Surface("sides") = { mid() };
wall() = Abs(all());
wall() -= { in(), out(), mid() };
Physical Surface("body") = { wall() };
Physical Volume("fluid") = { v() };
Mesh.MeshSizeMin = h; Mesh.MeshSizeMax = h;
Mesh.MeshSizeFromPoints = 0; Mesh.MeshSizeFromCurvature = 0;
Mesh.Algorithm3D = 10; Mesh.Optimize = 1; Mesh.MshFileVersion = 4.1;
