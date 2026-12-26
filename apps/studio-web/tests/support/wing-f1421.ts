// F-1421 (ADR 1533, "The bodies of the e2e test"): one body with a flow run and a stress run. A rectangular wing, span
// 1.0 m along x, chord 0.4 m along y, 0.1 m thick, with a corner at the origin. The flow case takes the wing's cell zone
// out of a block mesh written here, which leaves the wall patch `wing`; the solid case is a box of the same lengths.
// Short and coarse: nothing is claimed about the numbers.
import { writeFileSync } from 'node:fs';
import path from 'node:path';

export const FLOW_CASE = 'cases/wing-flow.toml';
export const SOLID_CASE = 'cases/wing-solid.toml';
/** The wing's lengths (m). */
export const WING = [1.0, 0.4, 0.1] as const;

const X = [0, 0.25, 0.5, 0.75, 1, 1.25, 1.5, 2];
const Y = [-1, -0.6, -0.3, -0.1, 0, 0.1, 0.2, 0.3, 0.4, 0.6, 1, 1.5, 2];
const Z = [-0.5, -0.3, -0.1, 0, 0.05, 0.1, 0.2, 0.4, 0.6];

/** The block as a Gmsh 2.2 file: patches inlet, outlet and far, cell zones air and wing. */
export function wingMesh(): string {
  const [nx, ny, nz] = [X.length, Y.length, Z.length];
  const node = (i: number, j: number, k: number) => 1 + i + nx * (j + ny * k);
  const nodes: string[] = [];
  Z.forEach((z) => Y.forEach((y) => X.forEach((x) => nodes.push(`${nodes.length + 1} ${x} ${y} ${z}`))));
  const elements: string[] = [];
  const add = (type: number, tag: number, at: number[]) => elements.push(`${elements.length + 1} ${type} 2 ${tag} ${tag} ${at.join(' ')}`);
  for (let k = 0; k < nz - 1; k++) {
    for (let i = 0; i < nx - 1; i++) {
      add(3, 1, [node(i, 0, k), node(i + 1, 0, k), node(i + 1, 0, k + 1), node(i, 0, k + 1)]);
      add(3, 2, [node(i, ny - 1, k), node(i + 1, ny - 1, k), node(i + 1, ny - 1, k + 1), node(i, ny - 1, k + 1)]);
    }
    for (let j = 0; j < ny - 1; j++) for (const i of [0, nx - 1]) add(3, 3, [node(i, j, k), node(i, j + 1, k), node(i, j + 1, k + 1), node(i, j, k + 1)]);
  }
  for (let j = 0; j < ny - 1; j++) for (let i = 0; i < nx - 1; i++) for (const k of [0, nz - 1]) add(3, 3, [node(i, j, k), node(i + 1, j, k), node(i + 1, j + 1, k), node(i, j + 1, k)]);
  for (let k = 0; k < nz - 1; k++)
    for (let j = 0; j < ny - 1; j++)
      for (let i = 0; i < nx - 1; i++) {
        const wing = X[i + 1]! <= WING[0] && Y[j]! >= 0 && Y[j + 1]! <= WING[1] && Z[k]! >= 0 && Z[k + 1]! <= WING[2];
        const quad = (l: number) => [node(i, j, l), node(i + 1, j, l), node(i + 1, j + 1, l), node(i, j + 1, l)];
        add(5, wing ? 5 : 4, [...quad(k), ...quad(k + 1)]);
      }
  return [
    '$MeshFormat\n2.2 0 8\n$EndMeshFormat',
    '$PhysicalNames\n5\n2 1 "inlet"\n2 2 "outlet"\n2 3 "far"\n3 4 "air"\n3 5 "wing"\n$EndPhysicalNames',
    `$Nodes\n${nodes.length}\n${nodes.join('\n')}\n$EndNodes`,
    `$Elements\n${elements.length}\n${elements.join('\n')}\n$EndElements\n`,
  ].join('\n');
}

const FLOW = `title = "Air along the chord of a rectangular wing (short and coarse)"

[mesh]
source = "file"
file = "../meshes/wing-block.msh"

[mesh.exclude]
zones = ["wing"]

[physics]
nu = 0.01
rho = 1.0

[initial]
velocity = [0.0, 1.0, 0.0]

[boundaries.inlet]
velocity = "fixed"
velocity_value = [0.0, 1.0, 0.0]

[boundaries.outlet]
velocity = "zero_gradient"
pressure = "fixed"

[boundaries.far]
velocity = "fixed"
velocity_value = [0.0, 1.0, 0.0]

[boundaries.wing]
velocity = "fixed"

[solver]
algorithm = "simplec"
convection = "linear_upwind"
max_iterations = 40

[output]
store_interval = 20
store_precision = "f32"
store_fields = ["ux", "uy", "uz", "p"]
`;

const SOLID = `title = "The same wing, held at its root and pushed up at its tip"

[mesh]
source = "generator"
generator = "box"
element = "hex8"
lengths = [${WING.map((l) => l.toFixed(1)).join(', ')}]
divisions = [16, 8, 2]

[materials.aluminium]
element_set = "all"
youngs_modulus = 7.0e10
poisson_ratio = 0.33
density = 2700.0

[constraints.root]
set = "xmin"
components = ["x", "y", "z"]

[loads.tip]
kind = "traction"
set = "xmax"
traction = [0.0, 0.0, 1.0e5]

[analysis]
type = "static"

[solver]
method = "direct"

[output]
vtu = "wing.vtu"
report = "wing.json"
`;

/** The mesh and both cases into a project folder. */
export function writeWing(project: string): void {
  writeFileSync(path.join(project, 'meshes', 'wing-block.msh'), wingMesh());
  writeFileSync(path.join(project, FLOW_CASE), FLOW);
  writeFileSync(path.join(project, SOLID_CASE), SOLID);
}
