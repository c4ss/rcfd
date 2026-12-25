//! F-1424 (ADR 1540): one blade passage between rotationally periodic patches on the compressible solver, through a case.
//! Checks A, P, M and R of the registration, with its limits. A limit that is missed stays in an ignored `*_known_miss`.

use rcfd_api::case::Case;
use rcfd_api::sim::Simulation;
use rcfd_core::vec3::{self, Vec3};
use rcfd_fv::compressible::{Prim, RiemannSolver};
use rcfd_fv::compressible_bc::{total_inlet, TotalInlet};
use rcfd_fv::mixing_plane::GasFace;
use rcfd_mesh::{BoundarySpec, Mesh, PatchKind};
use std::collections::BTreeMap;
use std::f64::consts::TAU;

const GAMMA: f64 = 1.4;
/// The uniform stream: density, axial velocity, pressure.
const S: [f64; 3] = [1.2, 120.0, 1e5];
/// The total enthalpy that the inlet of set-up P holds.
const H: f64 = 3.5 * 287.0 * 300.0;

const WHOLE: &str = "zone = \"box\"\nbox_min = [-2.0, -2.0, -0.01]\nbox_max = [2.0, 2.0, 0.5]";
const LAYERS: &str = "zone = \"box\"\nbox_min = [-2.0, -2.0, 0.1]\nbox_max = [2.0, 2.0, 0.3]";

/// Set-up A: a sector of 30 degrees with the zone `cells` at 300 rad/s.
fn sector(scheme: &str, cells: &str) -> String {
    let [rho, w, p] = S;
    format!(
        r#"
[mesh]
generator = "annulus_3d_sector"
nx = 4
ny = 4
nz = 8
sector_angle = 30.0
r_in = 0.5
r_out = 1.0
lz = 0.4
[solver]
algorithm = "compressible"
max_iterations = 20000
[boundaries.inner]
compressible_bc = "slip"
[boundaries.outer]
compressible_bc = "slip"
[boundaries.zmin]
compressible_bc = "fixed"
density_value = {rho:?}
velocity_value = [0.0, 0.0, {w:?}]
pressure_value = {p:?}
[boundaries.zmax]
compressible_bc = "pressure_outlet"
pressure_value = {p:?}
[compressible.initial.left]
density = {rho:?}
velocity = [0.0, 0.0, {w:?}]
pressure = {p:?}
[compressible]
mode = "steady"
gamma = 1.4
gas_constant = 287.0
flux = "hllc"
rk_order = 2
cfl = 0.8
reconstruction = "{scheme}"
steady_tolerance = 1e-12
mrf = true
[sources.rotor]
type = "mrf"
angular_velocity = 300.0
{cells}
"#
    )
}

fn start(t: &str) -> Simulation {
    let case = Case::parse_toml(t).unwrap_or_else(|e| panic!("{e:?}\n{t}"));
    Simulation::new(&case).unwrap_or_else(|e| panic!("{e:?}"))
}

/// Largest difference of two states: density and pressure over those of the stream, velocity over 120 m/s.
fn apart(a: &Prim, b: &Prim) -> f64 {
    ((a.rho - b.rho).abs() / S[0])
        .max((a.p - b.p).abs() / S[2])
        .max(vec3::norm(vec3::sub(a.u, b.u)) / S[1])
}

#[test]
fn a1_a_uniform_stream_passes_a_turning_sector_unchanged() {
    let stream = Prim {
        rho: S[0],
        u: [0.0, 0.0, S[1]],
        p: S[2],
    };
    for scheme in ["first_order", "tvd_van_leer"] {
        for (name, cells) in [("whole sector", WHOLE), ("middle layers", LAYERS)] {
            let mut sim = start(&sector(scheme, cells));
            for _ in 0..200 {
                sim.step();
            }
            let solver = sim.compressible_solver().unwrap();
            let e = solver.primitives().iter().fold(0.0f64, |e, q| e.max(apart(q, &stream)));
            println!(
                "A1 {scheme}, {name}: {} steps, largest relative change {e:.3e} (limit 1e-12)",
                solver.steps
            );
            assert!(solver.steps == 200 && e <= 1e-12, "A1 {scheme}, {name}");
        }
    }
}

const OMEGA: f64 = 140.0;
/// Axial cells of the blade row block, its cell length, and the axial points between which a blade stands.
const NZ: usize = 16;
const DZ: f64 = 0.025;
const BLADE: [usize; 2] = [4, 14];
/// Radial cells, axial cells of the downstream block, blades of the full circle and cells around per blade.
const NR: usize = 6;
const ND: usize = 6;
const BLADES: usize = 18;
const PITCH: usize = 4;
/// The cell around at which the passages start: the blades stand in their middle.
const FIRST: usize = 2;

/// `blades` passages of the blade row of ADR 1531 (set-up P) with the block behind the plane, which has `down` cells around
/// in the full circle. With 18 blades it is that circle, else a part of it between the patches `row_a`, `row_b` upstream
/// and `duct_a`, `duct_b` downstream.
#[derive(Clone, Copy)]
struct Row {
    blades: usize,
    down: usize,
}

impl Row {
    fn whole(&self) -> bool {
        self.blades == BLADES
    }

    /// Cells around upstream and downstream.
    fn around(&self) -> [usize; 2] {
        [PITCH * self.blades, self.down * self.blades / BLADES]
    }

    /// The mesh. A blade has two sides: the points strictly between its ends in z exist twice, one for the cells on each side.
    fn mesh(&self) -> Mesh {
        let whole = self.whole();
        let mut points: Vec<Vec3> = Vec::new();
        let mut cells: Vec<Vec<Vec<usize>>> = Vec::new();
        let mut patches: BTreeMap<&str, Vec<Vec<usize>>> = BTreeMap::new();
        let mut block = |n: [usize; 3], full: usize, z0: f64, dz: f64, bladed: bool, names: [&'static str; 4]| {
            let first = if bladed { FIRST } else { 0 };
            let mut ids: BTreeMap<[usize; 4], usize> = BTreeMap::new();
            let blade = |i: usize| bladed && (i + first) % PITCH == 0;
            for k in 0..n[2] {
                for j in 0..n[1] {
                    for i in 0..n[0] {
                        let mut p = |a: usize, b: usize, c: usize| {
                            let gi = if whole { (i + a) % n[0] } else { i + a };
                            let (gj, gk) = (j + b, k + c);
                            // the cell after the plane `gi` takes the second copy
                            let copy = usize::from(blade(gi) && gk > BLADE[0] && gk < BLADE[1] && a == 0);
                            *ids.entry([gi, gj, gk, copy]).or_insert_with(|| {
                                let r = 0.5 + 0.5 * gj as f64 / n[1] as f64;
                                let t = TAU * (gi + first) as f64 / full as f64;
                                points.push([r * t.cos(), r * t.sin(), z0 + dz * gk as f64]);
                                points.len() - 1
                            })
                        };
                        let faces = vec![
                            vec![p(0, 0, 0), p(0, 1, 0), p(0, 1, 1), p(0, 0, 1)],
                            vec![p(1, 0, 0), p(1, 1, 0), p(1, 1, 1), p(1, 0, 1)],
                            vec![p(0, 0, 0), p(1, 0, 0), p(1, 0, 1), p(0, 0, 1)],
                            vec![p(0, 1, 0), p(1, 1, 0), p(1, 1, 1), p(0, 1, 1)],
                            vec![p(0, 0, 0), p(1, 0, 0), p(1, 1, 0), p(0, 1, 0)],
                            vec![p(0, 0, 1), p(1, 0, 1), p(1, 1, 1), p(0, 1, 1)],
                        ];
                        let wall = |i: usize| blade(i) && (BLADE[0]..BLADE[1]).contains(&k);
                        let edge = [
                            (wall(i), "blades"),
                            (wall(i + 1), "blades"),
                            (j == 0, "hub"),
                            (j + 1 == n[1], "casing"),
                            (k == 0, names[0]),
                            (k + 1 == n[2], names[1]),
                        ];
                        for (face, (_, name)) in faces.iter().zip(edge).filter(|(_, (on, _))| *on) {
                            patches.entry(name).or_default().push(face.clone());
                        }
                        if !whole && i == 0 {
                            patches.entry(names[2]).or_default().push(faces[0].clone());
                        }
                        if !whole && i + 1 == n[0] {
                            patches.entry(names[3]).or_default().push(faces[1].clone());
                        }
                        cells.push(faces);
                    }
                }
            }
        };
        let [up, dn] = self.around();
        block(
            [up, NR, NZ],
            PITCH * BLADES,
            0.0,
            DZ,
            true,
            ["zmin", "plane_out", "row_a", "row_b"],
        );
        block(
            [dn, NR, ND],
            self.down,
            0.4,
            0.2 / ND as f64,
            false,
            ["plane_in", "zmax", "duct_a", "duct_b"],
        );
        let spec: Vec<BoundarySpec> = patches
            .into_iter()
            .map(|(name, faces)| BoundarySpec {
                name: name.into(),
                kind: PatchKind::Generic,
                faces,
            })
            .collect();
        let mut mesh = Mesh::from_cell_faces(points, &cells, &spec).unwrap();
        mesh.add_cell_zone("rotor", (0..up * NR * NZ).collect()).unwrap();
        mesh
    }

    fn case(&self, tag: &str) -> String {
        let dir = std::path::Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("f1424_{tag}_{}", std::process::id()));
        rcfd_io::openfoam::write_dir(&self.mesh(), &dir).unwrap();
        let dir = dir.display().to_string().replace('\\', "/");
        let angle = 360.0 * self.blades as f64 / BLADES as f64;
        let pairs = if self.whole() {
            String::new()
        } else {
            ["row", "duct"]
                .map(|n| {
                    format!("[mesh.periodic_pairs.{n}]\na = \"{n}_a\"\nb = \"{n}_b\"\ntype = \"rotational\"\naxis = [0.0, 0.0, 1.0]\nangle = {angle:?}\n")
                })
                .concat()
                + "[reports.row_a]\ntype = \"mass_flow\"\npatch = \"row_a\"\n[reports.row_b]\ntype = \"mass_flow\"\npatch = \"row_b\"\n"
        };
        format!(
            r#"
[mesh]
source = "file"
file = "{dir}"
{pairs}
[solver]
algorithm = "compressible"
max_iterations = 20000
[boundaries.hub]
compressible_bc = "slip"
[boundaries.casing]
compressible_bc = "slip"
[boundaries.blades]
compressible_bc = "slip"
[boundaries.zmin]
compressible_bc = "total_inlet"
total_pressure_value = 116410.0
temperature_value = 300.0
flow_direction = [0.0, 0.0, 1.0]
[boundaries.zmax]
compressible_bc = "pressure_outlet"
pressure_value = 1e5
[boundaries.plane_out]
[boundaries.plane_in]
[mixing_plane]
enabled = true
upstream_patch = "plane_out"
downstream_patch = "plane_in"
bands = 2
relax = 0.5
tolerance = 1e-10
[compressible.initial.left]
density = 1.2128
velocity = [0.0, 0.0, 160.0]
pressure = 1e5
[compressible]
mode = "steady"
gamma = 1.4
gas_constant = 287.0
flux = "hllc"
rk_order = 2
cfl = 0.8
reconstruction = "first_order"
steady_tolerance = 1e-12
mixing_plane = true
mrf = true
[sources.rotor]
type = "mrf"
zone = "cell_zone"
cell_zone = "rotor"
angular_velocity = {OMEGA:?}
"#
        )
    }

    fn run(&self, tag: &str) -> Simulation {
        let mut sim = start(&self.case(tag));
        let n = sim.run(20000);
        println!(
            "P {tag}: {} cells, {n} steps, converged {}, stop {:?}",
            sim.compressible_solver().unwrap().u.len(),
            sim.is_converged(),
            sim.stop_reason()
        );
        sim
    }

    /// The state of the cell `(i, j, k)` of the block, turned to the frame of the first passage of that block.
    fn cell(&self, sim: &Simulation, down: bool, [i, j, k]: [usize; 3]) -> Prim {
        let [up, dn] = self.around();
        let (n, start, full) = if down {
            (dn, up * NR * NZ, self.down)
        } else {
            (up, 0, PITCH * BLADES)
        };
        let q = sim.compressible_solver().unwrap().primitives()[start + i + n * (j + NR * k)];
        let (s, c) = (-TAU * i as f64 / full as f64).sin_cos();
        Prim {
            u: [c * q.u[0] - s * q.u[1], s * q.u[0] + c * q.u[1], q.u[2]],
            ..q
        }
    }
}

/// The fluxes of every band through one side of the plane: mass, total enthalpy, normal momentum with pressure, angular and
/// radial momentum.
fn side(sim: &Simulation, up: bool) -> Vec<[f64; 5]> {
    let mx = sim.mixing().unwrap();
    let mut out = vec![[0.0; 5]; mx.plane().n_bands()];
    for (x, s, q) in plane_faces(sim, up) {
        let m = q.rho * vec3::dot(q.u, s);
        let r = x[0].hypot(x[1]);
        let flux = &mut out[mx.plane().band_of(x).unwrap()];
        flux[0] += m;
        flux[1] += m * (GAMMA / (GAMMA - 1.0) * q.p / q.rho + 0.5 * vec3::dot(q.u, q.u));
        flux[2] += m * q.u[2] + q.p * s[2];
        flux[3] += m * (x[0] * q.u[1] - x[1] * q.u[0]);
        flux[4] += m * (x[0] * q.u[0] + x[1] * q.u[1]) / r;
    }
    out
}

/// Centre, area vector along the flow and state of the faces of one side of the plane.
fn plane_faces(sim: &Simulation, up: bool) -> Vec<(Vec3, Vec3, Prim)> {
    let solver = sim.compressible_solver().unwrap();
    let states = solver.plane_face_states().unwrap();
    let (mx, g) = (sim.mixing().unwrap(), &solver.geom);
    let (faces, sign) = if up {
        (mx.up_faces(), 1.0)
    } else {
        (mx.dn_faces(), -1.0)
    };
    faces
        .iter()
        .map(|&f| {
            let s = vec3::scale(g.mesh.face_area_vectors()[f], sign);
            (g.mesh.face_centres()[f], s, states[f - g.n_internal].unwrap())
        })
        .collect()
}

/// The rothalpy at every axial station of the blade row's block from the inlet to the last one before the plane: the solver's
/// own fluxes of energy less `omega` times that of angular momentum, over that of mass.
fn stations(sim: &Simulation) -> Vec<f64> {
    let solver = sim.compressible_solver().unwrap();
    let (m, gas) = (&solver.geom.mesh, solver.gas);
    let q = solver.primitives();
    let mut sum = [[0.0f64; 3]; NZ];
    let inlet = TotalInlet {
        p0: 116410.0,
        t0: 300.0,
        r_gas: 287.0,
        dir: [0.0, 0.0, 1.0],
    };
    let zmin = m.patch("zmin").unwrap().faces();
    for f in (0..m.n_internal_faces()).chain(zmin) {
        let (s, x) = (m.face_area_vectors()[f], m.face_centres()[f]);
        let a = vec3::norm(s);
        if s[2].abs() < 0.999 * a || x[2] > 0.4 {
            continue;
        }
        let (n, l) = (vec3::scale(s, 1.0 / a), &q[m.owner()[f]]);
        let flux = if f < m.n_internal_faces() {
            RiemannSolver::Hllc.flux(gas, l, &q[m.neighbour()[f]], n)
        } else {
            let b = total_inlet(gas, &inlet, l, n);
            RiemannSolver::Hllc.flux(gas, &b, &b, n)
        };
        let to = &mut sum[(x[2] / DZ).round() as usize];
        let a = a * n[2].signum();
        to[0] += a * flux[0];
        to[1] += a * flux[4];
        to[2] += a * (x[0] * flux[2] - x[1] * flux[1]);
    }
    sum.iter().map(|s| (s[1] - OMEGA * s[2]) / s[0]).collect()
}

/// The faces of the upstream side of the plane as donors.
fn donors(sim: &Simulation) -> Vec<GasFace> {
    let faces = plane_faces(sim, true).into_iter();
    faces
        .map(|(x, s, q)| GasFace {
            s,
            x,
            u: q.u,
            rho: q.rho,
            p: q.p,
        })
        .collect()
}

/// The rothalpy at the stations and of the bands at the plane.
fn rothalpies(sim: &Simulation) -> Vec<f64> {
    let bands = sim.mixing().unwrap().plane().average_gas(&donors(sim), GAMMA).unwrap();
    let mut out = stations(sim);
    out.extend(bands.iter().map(|b| b.rothalpy(OMEGA)));
    out
}

/// P1 to P3 (or P4): `part` against the full circle `all`.
fn against(name: &str, part: (Row, &Simulation), all: (Row, &Simulation)) {
    let ((row, one), (circle, sim)) = (part, all);
    let times = (BLADES / row.blades) as f64;
    let mut flux = [0.0f64; 5];
    for up in [true, false] {
        for (a, b) in side(one, up).iter().zip(side(sim, up)) {
            let swirl = b[0] * S[1];
            for (k, scale) in [b[0], b[1], b[2], swirl, swirl].into_iter().enumerate() {
                flux[k] = flux[k].max((times * a[k] - b[k]).abs() / scale);
            }
        }
    }
    let (a, b) = (rothalpies(one), rothalpies(sim));
    assert!(a.len() == b.len() && a.len() == NZ + 2);
    let i = a.iter().zip(&b).fold(0.0f64, |e, (a, b)| e.max((a - b).abs() / H));
    let mut cell = 0.0f64;
    for (down, nk) in [(false, NZ), (true, ND)] {
        let [n, m] = [row, circle].map(|r| r.around()[usize::from(down)]);
        for k in 0..nk {
            for j in 0..NR {
                // both states are turned to the angle of cell 0
                for c in 0..m {
                    cell = cell.max(apart(
                        &circle.cell(sim, down, [c, j, k]),
                        &row.cell(one, down, [c % n, j, k]),
                    ));
                }
            }
        }
    }
    println!("{name} fluxes: mass, total enthalpy, normal, angular, radial momentum {flux:?} (limit 1e-10)");
    println!("{name} rothalpy {i:.3e} (limit 1e-10)");
    println!("{name} cells {cell:.3e} (limit 1e-10)");
    assert!(one.is_converged() && sim.is_converged(), "{name} converged");
    assert!(flux.iter().all(|e| *e <= 1e-10), "{name} fluxes");
    assert!(i <= 1e-10, "{name} rothalpy");
    assert!(cell <= 1e-10, "{name} cells");
}

#[test]
fn p1_to_p3_one_passage_is_the_blade_row() {
    let (row, circle) = (Row { blades: 1, down: 54 }, Row { blades: 18, down: 54 });
    against(
        "P1-P3 one passage",
        (row, &row.run("one")),
        (circle, &circle.run("circle54")),
    );
}

#[test]
fn p4_three_passages_are_the_blade_row_of_adr_1531() {
    let (row, circle) = (Row { blades: 3, down: 60 }, Row { blades: 18, down: 60 });
    against(
        "P4 three passages",
        (row, &row.run("three")),
        (circle, &circle.run("circle60")),
    );
}

#[test]
fn p5_p6_m1_rothalpy_work_and_mass_of_one_passage() {
    let sim = Row { blades: 1, down: 54 }.run("alone");
    let i: Vec<f64> = rothalpies(&sim).iter().map(|i| i / H - 1.0).collect();
    let p5 = i.iter().fold(0.0f64, |e, x| e.max(x.abs()));
    let p6 = side(&sim, true)
        .iter()
        .fold(f64::MAX, |e, a| e.min(a[1] / a[0] / H - 1.0));
    println!("P5 rothalpy off the inlet's {p5:.3e} (limit 1e-3): {i:?}");
    println!("P6 rise of the total enthalpy {p6:.3e} (limit at least 1e-2)");
    let m: Vec<f64> = sim.report_values().into_iter().map(|(_, v)| v.unwrap().value).collect();
    let m1 = (m[0] + m[1]).abs() / m[0].abs().max(m[1].abs());
    println!("M1 mass flow of the two seams {m:?} kg/s, sum over the larger {m1:.3e} (limit 1e-12)");
    assert!(sim.is_converged() && p5 <= 1e-3, "P5");
    assert!(p6 >= 1e-2, "P6");
    assert!(m.len() == 2 && m1 <= 1e-12, "M1");
}

#[test]
fn r1_refusals() {
    let refused = |what: &str, base: &str, t: String, path: &str| {
        assert_ne!(t, base, "{what}: nothing was replaced");
        let errs = match Case::parse_toml(&t).and_then(|c| Simulation::new(&c)) {
            Ok(_) => Vec::new(),
            Err(e) => e,
        };
        let hit = errs.iter().find(|d| d.path == path);
        println!("R1 {what}: {:?}", hit.map(|d| &d.message));
        assert!(
            hit.is_some_and(|d| d.message.contains("periodic")),
            "R1 {what}: {errs:?}"
        );
    };
    let base = sector("first_order", WHOLE);
    // the same sector at rest, for what a zone refuses by itself
    let rest = base[..base.find("mrf = true").unwrap()].to_string();
    start(&rest);
    let on = |patch: &str, lines: &str| format!("{rest}[boundaries.{patch}]\n{lines}\n");
    refused(
        "a condition on a seam",
        &rest,
        on("theta_min", "compressible_bc = \"slip\""),
        "boundaries.theta_min.compressible_bc",
    );
    let sponge = "sponge_form = \"plain\"\nsponge_thickness = 0.1";
    refused(
        "a sponge on a seam",
        &rest,
        on("theta_max", sponge),
        "boundaries.theta_max.sponge_form",
    );
    let zmin = rest.replace("[boundaries.zmin]\n", &format!("[boundaries.zmin]\n{sponge}\n"));
    refused("a sponge elsewhere", &rest, zmin, "boundaries.zmin.sponge_form");
    let spring = "[boundaries.inner]\ncompressible_bc = \"mass_spring_damper\"\npressure_value = 1e5\nwall_mass = 1.0\nwall_stiffness = 1.0";
    let inner = "[boundaries.inner]\ncompressible_bc = \"slip\"";
    refused(
        "a wall on a spring",
        &rest,
        rest.replace(inner, spring),
        "boundaries.inner.compressible_bc",
    );
    refused(
        "seams by the key",
        &base,
        format!("{base}cyclic_seams = true\n"),
        "sources.rotor.cyclic_seams",
    );
    refused(
        "a zone about another axis",
        &base,
        format!("{base}rotation_origin = [0.01, 0.0, 0.0]\n"),
        "sources.rotor.zone",
    );
    refused(
        "one side of the seam only",
        &base,
        base.replace("box_min = [-2.0, -2.0,", "box_min = [-2.0, 0.2,"),
        "sources.rotor.zone",
    );
    // the pairs of a mesh file
    let row = Row { blades: 1, down: 54 }.case("refused");
    start(&row);
    for key in ["upstream_patch", "downstream_patch"] {
        let old = if key == "upstream_patch" {
            "plane_out"
        } else {
            "plane_in"
        };
        let t = row
            .replace(&format!("{key} = \"{old}\""), &format!("{key} = \"row_a\""))
            .replace(
                "[boundaries.plane_out]\n",
                "[boundaries.plane_out]\n[boundaries.row_a]\n",
            );
        refused(key, &row, t, &format!("mixing_plane.{key}"));
    }
    let dir = std::path::Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("f1424_box_{}", std::process::id()));
    let mesh = rcfd_mesh::gen::box_mesh([4, 2, 2], [1.0; 3], [rcfd_mesh::gen::Grading::Uniform; 3]).unwrap();
    rcfd_io::openfoam::write_dir(&mesh, &dir).unwrap();
    let dir = dir.display().to_string().replace('\\', "/");
    let shifted = format!(
        "[mesh]\nsource = \"file\"\nfile = \"{dir}\"\n[solver]\nalgorithm = \"compressible\"\n[compressible]\nmode = \"steady\"\n[compressible.initial.left]\ndensity = 1.2\npressure = 1e5\n"
    );
    let pair =
        "[mesh.periodic_pairs.y]\na = \"ymin\"\nb = \"ymax\"\ntype = \"translational\"\noffset = [0.0, 1.0, 0.0]\n";
    start(&shifted);
    refused("a translation", &shifted, format!("{shifted}{pair}"), "mesh");
    // a transient run on a moving mesh
    let moving = rest
        .replace("mode = \"steady\"", "mode = \"transient\"")
        .replace("[solver]", "[solver]\nend_time = 1e-3");
    start(&moving);
    refused(
        "a moving mesh",
        &moving,
        format!("{moving}[dynamic_mesh]\nenabled = true\ndeformation = \"rigid\"\ndisplacement_expression_z = \"0.01 [m] * sin(t / 1 [s])\"\n"),
        "dynamic_mesh.enabled",
    );
}
