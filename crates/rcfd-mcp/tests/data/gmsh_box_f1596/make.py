"""Makes surface.stl and box.msh of F-1596 (ADR 1681 M14) with Gmsh: a box of 0.2 x 0.1 x 0.1 m with three named surfaces.
Not run by any test. Usage: python make.py <folder to write to>"""

import pathlib
import sys

import gmsh

out = pathlib.Path(sys.argv[1])
gmsh.initialize()
gmsh.option.setNumber("General.Terminal", 0)
gmsh.model.add("box")
gmsh.model.occ.addBox(0, 0, 0, 0.2, 0.1, 0.1)
gmsh.model.occ.synchronize()
names = {"inlet": [], "outlet": [], "walls": []}
for _, tag in gmsh.model.getEntities(2):
    x = gmsh.model.occ.getCenterOfMass(2, tag)[0]
    names["inlet" if x < 1e-9 else "outlet" if x > 0.2 - 1e-9 else "walls"].append(tag)
for i, (name, tags) in enumerate(names.items(), 1):
    gmsh.model.addPhysicalGroup(2, tags, i, name)
gmsh.model.addPhysicalGroup(3, [1], 4, "fluid")
gmsh.option.setNumber("Mesh.MeshSizeMin", 0.05)
gmsh.option.setNumber("Mesh.MeshSizeMax", 0.05)
gmsh.option.setNumber("Mesh.StlOneSolidPerSurface", 2)
gmsh.model.mesh.generate(2)
gmsh.write(str(out / "surface.stl"))
gmsh.model.mesh.generate(3)
gmsh.option.setNumber("Mesh.MshFileVersion", 4.1)
gmsh.write(str(out / "box.msh"))
print(gmsh.option.getString("General.Version"))
gmsh.finalize()
