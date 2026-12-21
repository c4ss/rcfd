//! F-1070 (ADR 1258): `dynamic_mesh.region_motion = <name>` moves the patches of a rigid or smoothed dynamic mesh by a
//! motion of `[motions]` with `[connectors]`, explicit or with the strong coupling of F-350.
//!
//! P: the falling block and the spring-mounted piston of F-244 and the strongly coupled piston of F-251, each as a
//! `six_dof` case and as a motion, step by step to the bit. E: a rigid mesh and prescribed motions. H: a hinged plate on a
//! torsional spring against the potential-flow added inertia. R, K: refusals and keys. The limits were registered in ADR
//! 1258 before this file existed; the block's mesh and the turning points are copied from `sixdof_flow_f244.rs`.

use rcfd_api::case::Case;
use rcfd_api::sim::Simulation;
use rcfd_core::vec3::Vec3;
use rcfd_io::native_mesh::{write_file, NativeMesh};
use rcfd_mesh::{BoundarySpec, Mesh, PatchKind};
use serde_json::{json, Value};
use std::f64::consts::{PI, TAU};
use std::path::Path;

fn parse(text: &str) -> Case {
    Case::parse_toml(text).unwrap_or_else(|d| panic!("{d:#?}\n{text}"))
}

fn simulation(text: &str) -> Simulation {
    Simulation::new(&parse(text)).unwrap_or_else(|d| panic!("{d:#?}\n{text}"))
}

fn step(s: &mut Simulation, n: usize) {
    s.step();
    assert!(s.failure().is_none(), "step {n}: {:?}", s.failure());
}

/// Velocity, pressure, face flux and mesh points.
fn state(s: &Simulation) -> Vec<f64> {
    let f = s.pimple_solver().unwrap();
    let mut v: Vec<f64> = f.u.values.iter().flatten().copied().collect();
    v.extend(&f.p.values);
    v.extend(&f.phi);
    v.extend(f.geom.mesh.points().iter().flatten());
    v
}

fn differing(a: &[f64], b: &[f64]) -> usize {
    assert_eq!(a.len(), b.len());
    a.iter().zip(b).filter(|(x, y)| x.to_bits() != y.to_bits()).count()
}

/// Run the `six_dof` text and the motion text side by side: the number of values whose bits differ, over all steps, among
/// the flow, the mesh, and the body's position and velocity on world axis `k` against the motion's; the largest
/// displacement. The coupling records are equal.
fn side_by_side(six: &str, motion: &str, k: usize, steps: usize) -> (usize, usize, f64) {
    let (mut a, mut b) = (simulation(six), simulation(motion));
    let x0 = a.dynamic_body().unwrap().state.x[k];
    let (mut bad, mut n_values, mut travel) = (0, 0, 0.0f64);
    for n in 1..=steps {
        step(&mut a, n);
        step(&mut b, n);
        let (mut sa, mut sb) = (state(&a), state(&b));
        let body = &a.dynamic_body().unwrap().state;
        let m = b.dynamic_motion().unwrap();
        sa.extend([body.x[k], body.v[k]]);
        sb.extend([m.position, m.rate]);
        bad += differing(&sa, &sb);
        n_values += sa.len();
        travel = travel.max((body.x[k] - x0).abs());
    }
    assert_eq!(a.coupling_records(), b.coupling_records());
    (bad, n_values, travel)
}

// ---- P1: the falling block of F-244 (ADR 0211 FB) ----

const H: f64 = 0.01; // gap width
const WB: f64 = 0.04; // block width
const HB: f64 = 5.0; // block height
const YB: f64 = 0.1; // fluid below the block (and above it)
const DZ: f64 = 0.01; // depth
const RHO: f64 = 1.0;
const NU: f64 = 0.01;
const MASS: f64 = 0.03;
const GRAV: f64 = 27.0;
const N_GAP: usize = 16;

fn width() -> f64 {
    WB + 2.0 * H
}

/// Cell sizes growing from `first` by `growth` while below `cap`, starting at the fine end.
fn ramp(first: f64, growth: f64, cap: f64) -> Vec<f64> {
    let mut out = Vec::new();
    let mut s = first;
    while s < cap {
        out.push(s);
        s *= growth;
    }
    out
}

/// One-sided distribution of `len`: the ramp, then equal cells of at most `cap`. Sizes from the fine end.
fn one_sided(len: f64, first: f64, growth: f64, cap: f64) -> Vec<f64> {
    let mut sizes = ramp(first, growth, cap);
    let rest = len - sizes.iter().sum::<f64>();
    assert!(rest > 0.0, "ramp longer than the segment");
    let n = (rest / cap).ceil() as usize;
    let len = sizes.len();
    sizes.resize(len + n, rest / n as f64);
    sizes
}

/// Two-sided distribution of `len`: the ramp at both ends, equal cells of at most `cap` in the middle.
fn two_sided(len: f64, first: f64, growth: f64, cap: f64) -> Vec<f64> {
    let r = ramp(first, growth, cap);
    let mid = len - 2.0 * r.iter().sum::<f64>();
    assert!(mid > 0.0, "ramps longer than the segment");
    let n = (mid / cap).ceil() as usize;
    let mut sizes = r.clone();
    let len = sizes.len();
    sizes.resize(len + n, mid / n as f64);
    sizes.extend(r.iter().rev());
    sizes
}

/// Append the coordinates of a segment `[start, end]` with the given sizes (the first coordinate is already present).
fn push_segment(coords: &mut Vec<f64>, sizes: &[f64], end: f64) {
    for (k, s) in sizes.iter().enumerate() {
        let next = if k + 1 == sizes.len() {
            end
        } else {
            coords.last().unwrap() + s
        };
        coords.push(next);
    }
}

/// The mesh of FB: a masked structured grid (one cell in z) with the block removed. Returns the mesh and
/// `(columns, rows, cells across the block, rows along the block)`.
fn falling_block_mesh() -> (Mesh, [usize; 4]) {
    let w = width();
    let mut xs = vec![0.0];
    push_segment(&mut xs, &[H / N_GAP as f64; N_GAP], H);
    let span_x = two_sided(WB, H / 16.0, 1.2, H / 4.0);
    push_segment(&mut xs, &span_x, H + WB);
    push_segment(&mut xs, &[H / N_GAP as f64; N_GAP], w);
    let mut ys = vec![0.0];
    let mut below = one_sided(YB, H / 16.0, 1.2, H / 2.0);
    below.reverse();
    push_segment(&mut ys, &below, YB);
    let span_y = two_sided(HB, H / 16.0, 1.15, 2.0 * H);
    push_segment(&mut ys, &span_y, YB + HB);
    let above = one_sided(YB, H / 16.0, 1.2, H / 2.0);
    push_segment(&mut ys, &above, YB + HB + YB);
    let (nx, ny) = (xs.len() - 1, ys.len() - 1);
    let (i0, i1) = (N_GAP, N_GAP + span_x.len());
    let (j0, j1) = (below.len(), below.len() + span_y.len());
    let solid = |i: usize, j: usize| i >= i0 && i < i1 && j >= j0 && j < j1;
    // compact point numbering: only the corners of fluid cells
    let gid = |i: usize, j: usize, k: usize| i + (nx + 1) * (j + (ny + 1) * k);
    let mut map = vec![usize::MAX; (nx + 1) * (ny + 1) * 2];
    let mut points: Vec<Vec3> = Vec::new();
    let names = ["block", "left", "right", "bottom", "top", "frontAndBack"];
    let mut specs: Vec<BoundarySpec> = names
        .iter()
        .map(|n| BoundarySpec {
            name: (*n).to_string(),
            kind: if *n == "frontAndBack" {
                PatchKind::Empty
            } else {
                PatchKind::Wall
            },
            faces: vec![],
        })
        .collect();
    let mut cells = Vec::new();
    for j in 0..ny {
        for i in 0..nx {
            if solid(i, j) {
                continue;
            }
            let mut p = [0usize; 8];
            for (c, pc) in p.iter_mut().enumerate() {
                let (a, b, k) = (i + (c & 1), j + ((c >> 1) & 1), c >> 2);
                let g = gid(a, b, k);
                if map[g] == usize::MAX {
                    map[g] = points.len();
                    points.push([xs[a], ys[b], if k == 0 { 0.0 } else { DZ }]);
                }
                *pc = map[g];
            }
            let faces = vec![
                vec![p[0], p[2], p[6], p[4]], // x-
                vec![p[1], p[3], p[7], p[5]], // x+
                vec![p[0], p[1], p[5], p[4]], // y-
                vec![p[2], p[3], p[7], p[6]], // y+
                vec![p[0], p[1], p[3], p[2]], // z-
                vec![p[4], p[5], p[7], p[6]], // z+
            ];
            let patch: [Option<&str>; 6] = [
                if i == 0 {
                    Some("left")
                } else if solid(i - 1, j) {
                    Some("block")
                } else {
                    None
                },
                if i + 1 == nx {
                    Some("right")
                } else if solid(i + 1, j) {
                    Some("block")
                } else {
                    None
                },
                if j == 0 {
                    Some("bottom")
                } else if solid(i, j - 1) {
                    Some("block")
                } else {
                    None
                },
                if j + 1 == ny {
                    Some("top")
                } else if solid(i, j + 1) {
                    Some("block")
                } else {
                    None
                },
                Some("frontAndBack"),
                Some("frontAndBack"),
            ];
            for (d, f) in faces.iter().enumerate() {
                if let Some(name) = patch[d] {
                    specs.iter_mut().find(|s| s.name == name).unwrap().faces.push(f.clone());
                }
            }
            cells.push(faces);
        }
    }
    let mesh = Mesh::from_cell_faces(points, &cells, &specs).unwrap();
    (mesh, [nx, ny, span_x.len(), span_y.len()])
}

/// The time constant `tau = (M + m_a)/C` and the terminal velocity of ADR 0211.
fn fb_tau_and_speed() -> (f64, f64) {
    let b = (WB + H) / H;
    let c = 2.0 * RHO * NU * HB * DZ * (3.0 * b * b + 1.0) / H;
    let m_a = 2.0 * RHO * HB * H * DZ * (0.3 * b * b - 0.5 * b + 1.0 / 3.0);
    ((MASS + m_a) / c, (MASS - RHO * WB * HB * DZ) * GRAV / c)
}

/// The block's two texts, `six_dof` and motion, on the mesh file `file`.
fn block(file: &Path) -> [String; 2] {
    let (tau, _) = fb_tau_and_speed();
    // the net acceleration (M - rho V_b) g / M
    let g = -(MASS - RHO * WB * HB * DZ) * GRAV / MASS;
    let at = [0.5 * width(), YB + 0.5 * HB, 0.5 * DZ];
    let base = format!(
        r#"
[mesh]
source = "file"
file = "{}"
[physics]
nu = {NU:?}
rho = {RHO:?}
gravity = [0.0, {g:?}, 0.0]
[boundaries.block]
velocity = "fixed"
[boundaries.left]
velocity = "fixed"
[boundaries.right]
velocity = "fixed"
[boundaries.bottom]
velocity = "fixed"
[boundaries.top]
velocity = "fixed"
[solver]
algorithm = "piso"
convection = "central"
dt = {:?}
end_time = 100.0
momentum_rel_tol = 1e-13
momentum_max_iter = 5000
pressure_rel_tol = 1e-13
pressure_abs_tol = 1e-16
pressure_max_iter = 20000
[dynamic_mesh]
enabled = true
moving_patches = ["block"]
fixed_patches = ["bottom", "top"]
deformation = "smoothing"
"#,
        file.display().to_string().replace('\\', "/"),
        tau / 40.0
    );
    [
        format!(
            "{base}motion = \"six_dof\"\n[dynamic_mesh.six_dof]\nmass = {MASS:?}\ninertia = [1.0, 1.0, 1.0]\nposition = {at:?}\ntranslation_locked = [true, false, true]\ngravity = true\n"
        ),
        format!(
            "{base}region_motion = \"block\"\n[motions.block]\nkind = \"solved\"\ndofs = [\"translation\"]\naxis = [0.0, 1.0, 0.0]\norigin = {at:?}\ninertia = {MASS:?}\n[connectors.weight]\ntype = \"constant\"\na = \"block.translation\"\nvalue = {:?}\n",
            g * MASS
        ),
    ]
}

fn falling_block(what: &str, steps: usize) {
    let dir = std::env::temp_dir().join(format!("rcfd-f1070-{}-{what}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let file = dir.join("block.rcfdmesh");
    let (mesh, _) = falling_block_mesh();
    let cells = mesh.n_cells();
    let nm = NativeMesh {
        mesh: Some(mesh),
        ..NativeMesh::default()
    };
    write_file(&file, &nm).unwrap();
    let [six, motion] = block(&file);
    let (bad, n, travel) = side_by_side(&six, &motion, 1, steps);
    std::fs::remove_dir_all(&dir).unwrap();
    println!("{what}: falling block, {cells} cells, {steps} steps, travel {travel:.4e} m: {bad} of {n} values differ (limit 0)");
    assert!(travel > 0.0, "{what}: the block did not move");
    assert_eq!(bad, 0, "{what}");
}

#[test]
#[cfg_attr(debug_assertions, ignore = "heavy: run in release")]
fn p1_falling_block_first_steps_bit_for_bit() {
    falling_block("P1", 10);
}

#[test]
#[ignore = "heavy record of ADR 1258 P1h: the whole run of ADR 0211 A1b at tau/40"]
fn p1h_falling_block_whole_run_bit_for_bit() {
    falling_block("P1h", 400);
}

// ---- P2, P3: the piston of F-244 and F-251 ----

/// Added mass of the column, `rho A L0`.
const M_A: f64 = 1.0 * 0.04 * 1.0;
/// Initial displacement of the piston.
const X: f64 = 0.01;

fn stiffness(mass: f64) -> f64 {
    TAU * TAU * (mass + M_A)
}

/// The piston of `strong_coupling_case_f350.rs` (the column `L0 - x` with the body at `X`), without its body.
fn piston_base(dt: f64) -> String {
    format!(
        r#"
[mesh]
generator = "box_3d"
nx = 20
ny = 2
nz = 2
lx = 0.99
ly = 0.2
lz = 0.2
[physics]
nu = 0.01
rho = 1.0
[boundaries.xmin]
velocity = "fixed"
[boundaries.xmax]
velocity = "zero_gradient"
pressure = "fixed"
pressure_value = 0.0
[boundaries.ymin]
velocity = "zero_gradient"
[boundaries.ymax]
velocity = "zero_gradient"
[boundaries.zmin]
velocity = "zero_gradient"
[boundaries.zmax]
velocity = "zero_gradient"
[solver]
algorithm = "piso"
convection = "central"
dt = {dt:?}
end_time = 100.0
momentum_rel_tol = 1e-13
momentum_max_iter = 5000
pressure_rel_tol = 1e-13
pressure_abs_tol = 1e-16
pressure_max_iter = 5000
[dynamic_mesh]
enabled = true
moving_patches = ["xmin"]
fixed_patches = ["xmax"]
deformation = "smoothing"
"#
    )
}

fn piston_six(mass: f64, dt: f64, extra: &str, coupling: &str) -> String {
    let k = stiffness(mass);
    let table = if coupling.is_empty() {
        String::new()
    } else {
        format!("[dynamic_mesh.six_dof.coupling]\n{coupling}")
    };
    format!(
        "{}motion = \"six_dof\"\n[dynamic_mesh.six_dof]\nmass = {mass:?}\ninertia = [1.0, 1.0, 1.0]\nposition = [{X:?}, 0.0, 0.0]\ntranslation_locked = [false, true, true]\nstiffness = [{k:?}, 0.0, 0.0]\n{extra}\n{table}",
        piston_base(dt)
    )
}

fn piston_motion(mass: f64, k: f64, dt: f64, extra: &str, coupling: &str) -> String {
    let table = if coupling.is_empty() {
        String::new()
    } else {
        format!("[dynamic_mesh.region_coupling]\n{coupling}")
    };
    format!(
        "{}region_motion = \"piston\"\n{table}\n[motions.piston]\nkind = \"solved\"\ndofs = [\"translation\"]\naxis = [1.0, 0.0, 0.0]\norigin = [{X:?}, 0.0, 0.0]\ninertia = {mass:?}\n{extra}\n[connectors.spring]\ntype = \"spring\"\na = \"piston.translation\"\nstiffness = {k:?}\n",
        piston_base(dt)
    )
}

#[test]
fn p2_spring_piston_bit_for_bit() {
    let m = 0.2;
    let (bad, n, travel) = side_by_side(
        &piston_six(m, 0.01, "", ""),
        &piston_motion(m, stiffness(m), 0.01, "", ""),
        0,
        650,
    );
    println!("P2: loose piston of F-244, 650 steps, largest displacement {travel:.4e} m: {bad} of {n} values differ (limit 0)");
    assert!(travel > X, "P2: the piston did not swing");
    assert_eq!(bad, 0, "P2");
}

#[test]
fn p0c_one_ulp_of_stiffness_changes_the_bits() {
    let m = 0.2;
    let up = f64::from_bits(stiffness(m).to_bits() + 1);
    let (bad, n, _) = side_by_side(
        &piston_six(m, 0.01, "", ""),
        &piston_motion(m, up, 0.01, "", ""),
        0,
        100,
    );
    println!("P0c: one ulp of stiffness, 100 steps: {bad} of {n} values differ (limit > 0)");
    assert!(bad > 0, "P0c");
}

/// The piston mass at F-350's mass ratio 4.
const LIGHT: f64 = M_A / 4.0;

/// ADR 0250's strong settings.
fn strong() -> String {
    format!(
        "scheme = \"strong\"\nrelaxation = \"aitken\"\nadded_mass = {M_A:?}\ntolerance = 1e-8\nforce_scale = {:?}\nmax_iterations = 20\n",
        stiffness(LIGHT) * X
    )
}

#[test]
fn p3_strongly_coupled_piston_bit_for_bit() {
    let (bad, n, travel) = side_by_side(
        &piston_six(LIGHT, 0.01, "", &strong()),
        &piston_motion(LIGHT, stiffness(LIGHT), 0.01, "", &strong()),
        0,
        1150,
    );
    println!("P3: strong piston of F-251 at the mass ratio 4, 1150 steps, largest displacement {travel:.4e} m: {bad} of {n} values differ (limit 0)");
    assert!(travel > X, "P3: the piston did not swing");
    assert_eq!(bad, 0, "P3");
}

#[test]
fn p3k_every_coupling_key_bit_for_bit() {
    let keys = format!(
        "scheme = \"strong\"\nrelaxation = \"fixed\"\nadded_mass = 0.032\ntolerance = 1e-10\nforce_scale = {:?}\nmoment_scale = 1e-3\nmax_iterations = 30\nat_cap = \"continue\"\nwall_pressure = \"extrapolated\"\n",
        0.5 * stiffness(LIGHT) * X
    );
    let (bad, n, _) = side_by_side(
        &piston_six(LIGHT, 0.01, "", &keys),
        &piston_motion(LIGHT, stiffness(LIGHT), 0.01, "", &keys),
        0,
        40,
    );
    println!("P3k: every coupling key, 40 steps: {bad} of {n} values differ (limit 0)");
    assert_eq!(bad, 0, "P3k");
}

#[test]
fn f1_force_patches_of_the_motion() {
    let (m, fp) = (0.2, "force_patches = [\"xmax\"]");
    let motion = piston_motion(m, stiffness(m), 0.01, fp, "");
    let (bad, n, _) = side_by_side(&piston_six(m, 0.01, fp, ""), &motion, 0, 20);
    let (mut a, mut b) = (
        simulation(&motion),
        simulation(&piston_motion(m, stiffness(m), 0.01, "", "")),
    );
    for n in 1..=20 {
        step(&mut a, n);
        step(&mut b, n);
    }
    let moved = differing(&state(&a), &state(&b));
    println!("F1: force_patches = [xmax], 20 steps: {bad} of {n} values differ (limit 0); against the moving patch {moved} differ (limit > 0)");
    assert_eq!(bad, 0, "F1");
    assert!(moved > 0, "F1: force_patches changes nothing");
}

// ---- E: rigid mesh, prescribed motions ----

/// The box of `motion_mesh_bits_f1065.rs` with tight solves.
const BOX: &str = r#"
[mesh]
generator = "box_2d"
nx = 20
ny = 2
lx = 1.0
ly = 0.2
[physics]
nu = 0.01
rho = 1.0
[boundaries.xmin]
velocity = "fixed"
[boundaries.xmax]
velocity = "zero_gradient"
pressure = "fixed"
pressure_value = 0.0
[boundaries.ymin]
velocity = "zero_gradient"
[boundaries.ymax]
velocity = "zero_gradient"
[solver]
algorithm = "piso"
convection = "central"
dt = 0.005
end_time = 10.0
momentum_rel_tol = 1e-13
momentum_max_iter = 5000
pressure_rel_tol = 1e-13
pressure_abs_tol = 1e-16
pressure_max_iter = 5000
[dynamic_mesh]
enabled = true
moving_patches = ["xmin"]
"#;

#[test]
fn e1_rigid_solved_rotation_against_six_dof() {
    let six = format!("{BOX}motion = \"six_dof\"\ndeformation = \"rigid\"\n[dynamic_mesh.six_dof]\nmass = 1.0\ninertia = [1.0, 1.0, 0.5]\ntranslation_locked = [true, true, true]\nrotation = \"about_axis\"\naxis = [0.0, 0.0, 1.0]\nposition = [0.5, 0.1, 0.0]\ntorsion_stiffness = 20.0\ntorsion_damping = 0.1\ntorsion_rest_angle = 0.2\n");
    let motion = format!("{BOX}region_motion = \"flap\"\ndeformation = \"rigid\"\n[motions.flap]\nkind = \"solved\"\naxis = [0.0, 0.0, 1.0]\norigin = [0.5, 0.1, 0.0]\ninertia = 0.5\n[connectors.spring]\ntype = \"spring\"\na = \"flap.rotation\"\nstiffness = 20.0\nrest = 0.2\n[connectors.damper]\ntype = \"damper\"\na = \"flap.rotation\"\ndamping = 0.1\n");
    let (mut a, mut b) = (simulation(&six), simulation(&motion));
    let mut worst = 0.0f64;
    for n in 1..=30 {
        step(&mut a, n);
        step(&mut b, n);
        let (sa, sb) = (a.pimple_solver().unwrap(), b.pimple_solver().unwrap());
        let mut rel = |x: Vec<f64>, y: Vec<f64>| {
            let size = x.iter().fold(0.0f64, |m, v| m.max(v.abs()));
            let d = x.iter().zip(&y).fold(0.0f64, |m, (p, q)| m.max((p - q).abs()));
            worst = worst.max(d / size);
        };
        let flat = |v: &[Vec3]| v.iter().flatten().copied().collect::<Vec<f64>>();
        rel(flat(&sa.u.values), flat(&sb.u.values));
        rel(sa.p.values.clone(), sb.p.values.clone());
        rel(sa.phi.clone(), sb.phi.clone());
        rel(flat(sa.geom.mesh.points()), flat(sb.geom.mesh.points()));
    }
    let (th, m) = (a.dynamic_body().unwrap().state.theta, b.dynamic_motion().unwrap());
    println!(
        "E1: rigid flap to {th:.6} rad and {:.6} rad: largest relative difference {worst:.2e} (limit 1e-8)",
        m.position
    );
    assert!(th > 0.01, "E1: the flap did not turn");
    assert!(worst <= 1e-8, "E1 {worst}");
}

#[test]
fn e2_prescribed_motion_on_rigid_and_smoothed_mesh_bit_for_bit() {
    let angle = "0.05 * sin(20 * t / 1 [s])";
    for (deformation, extra) in [("rigid", ""), ("smoothing", "fixed_patches = [\"xmax\"]\n")] {
        let base = format!("{BOX}deformation = \"{deformation}\"\n{extra}");
        let old = format!("{base}rotation_angle_expression = \"{angle}\"\nrotation_origin = [0.1, 0.1, 0.0]\n");
        let new = format!("{base}region_motion = \"flap\"\n[motions.flap]\nkind = \"prescribed\"\naxis = [0.0, 0.0, 1.0]\norigin = [0.1, 0.1, 0.0]\nangle_expression = \"{angle}\"\n");
        let (mut a, mut b) = (simulation(&old), simulation(&new));
        let p0 = a.geom.mesh.points().to_vec();
        let mut bad = 0;
        for n in 1..=30 {
            step(&mut a, n);
            step(&mut b, n);
            bad += differing(&state(&a), &state(&b));
        }
        let moved = a.geom.mesh.points().iter().zip(&p0).any(|(p, q)| p != q);
        println!("E2 {deformation}: 30 steps, {bad} values differ (limit 0)");
        assert!(moved, "E2 {deformation}: the mesh did not move");
        assert_eq!(bad, 0, "E2 {deformation}");
    }
}

// ---- H: the hinged plate ----

/// Height of the plate, length of the channel and depth of the cell layer (`box_2d`: `lx/nx`).
const PLATE_H: f64 = 0.2;
const PLATE_L: f64 = 0.2;
const PLATE_W: f64 = 0.01;
/// Release angle.
const THETA0: f64 = 0.005;

/// Added inertia of the plate about its hinge (ADR 1258, "The hinged plate").
fn added_inertia() -> f64 {
    let (h, l) = (PLATE_H, PLATE_L);
    let series: f64 = (0..2000)
        .map(|i| f64::from(2 * i + 1))
        .map(|n| {
            let (k, b) = (n * PI / h, 4.0 * h / (PI * PI * n * n));
            b * b * (k * l).tanh() / k
        })
        .sum();
    PLATE_W * (l * h.powi(3) / 4.0 + 0.5 * h * series)
}

struct Plate {
    omega: f64,
    crossings: usize,
    growth: f64,
    /// `-sum(M theta'')/sum(theta''^2)`, the added inertia the fluid moment shows.
    inertia: f64,
    moment: f64,
    iterations: f64,
}

fn plate_run(steps_per_period: usize) -> Plate {
    let i_a = added_inertia();
    let i = i_a / 4.0;
    let k = TAU * TAU * (i + i_a);
    let text = format!(
        r#"
[mesh]
generator = "box_2d"
nx = 20
ny = 20
lx = {PLATE_L:?}
ly = {PLATE_H:?}
grading = 4.0
[physics]
nu = 1e-6
rho = 1.0
[boundaries.xmin]
velocity = "fixed"
[boundaries.xmax]
velocity = "zero_gradient"
pressure = "fixed"
pressure_value = 0.0
[boundaries.ymin]
velocity = "symmetry"
[boundaries.ymax]
velocity = "symmetry"
[solver]
algorithm = "piso"
convection = "central"
dt = {:?}
end_time = 100.0
momentum_rel_tol = 1e-13
momentum_max_iter = 5000
pressure_rel_tol = 1e-13
pressure_abs_tol = 1e-16
pressure_max_iter = 5000
[dynamic_mesh]
enabled = true
moving_patches = ["xmin"]
fixed_patches = ["xmax"]
deformation = "smoothing"
region_motion = "plate"
[dynamic_mesh.smoothing]
method = "inverse_volume"
[dynamic_mesh.region_coupling]
scheme = "strong"
added_mass = {i_a:?}
tolerance = 1e-8
force_scale = {:?}
moment_scale = {:?}
max_iterations = 20
[motions.plate]
kind = "solved"
axis = [0.0, 0.0, 1.0]
inertia = {i:?}
initial = {{ angle = {THETA0:?} }}
[connectors.spring]
type = "spring"
a = "plate.rotation"
stiffness = {k:?}
"#,
        1.0 / steps_per_period as f64,
        k * THETA0 / PLATE_H,
        k * THETA0
    );
    let mut s = simulation(&text);
    let (mut t, mut x) = (vec![0.0], vec![THETA0]);
    let (mut ma, mut aa, mut moment) = (0.0, 0.0, 0.0f64);
    for n in 1..=13 * steps_per_period / 2 {
        step(&mut s, n);
        let m = s.dynamic_motion().unwrap();
        t.push(n as f64 / steps_per_period as f64);
        x.push(m.position);
        ma += m.fluid_load * m.acceleration;
        aa += m.acceleration * m.acceleration;
        moment = moment.max(m.fluid_load.abs());
    }
    let r = s.coupling_records();
    assert!(
        r.len() + 1 == t.len() && r.iter().all(|r| r.converged),
        "H3: a step did not converge"
    );
    let (omega, crossings) = measured_omega(&t, &x);
    Plate {
        omega,
        crossings,
        growth: worst_growth(&x),
        inertia: -ma / aa,
        moment,
        iterations: r.iter().map(|r| r.iterations as f64).sum::<f64>() / r.len() as f64,
    }
}

/// `omega_m = 2 pi (N - 1)/(t_N - t_1)` over all upward crossings, and their number.
fn measured_omega(t: &[f64], x: &[f64]) -> (f64, usize) {
    let c: Vec<f64> = (1..x.len())
        .filter(|&i| x[i - 1] < 0.0 && x[i] >= 0.0)
        .map(|i| t[i - 1] + (t[i] - t[i - 1]) * (-x[i - 1]) / (x[i] - x[i - 1]))
        .collect();
    assert!(c.len() >= 2, "fewer than two upward crossings");
    (TAU * (c.len() - 1) as f64 / (c[c.len() - 1] - c[0]), c.len())
}

/// Largest ratio of successive maxima and of the magnitudes of successive minima.
fn worst_growth(x: &[f64]) -> f64 {
    let (mut maxima, mut minima) = (vec![x[0]], Vec::new());
    for w in x.windows(3) {
        let curv = w[0] - 2.0 * w[1] + w[2];
        let peak = w[1] - (w[2] - w[0]).powi(2) / (8.0 * curv);
        if w[1] > w[0] && w[1] >= w[2] && curv != 0.0 {
            maxima.push(peak);
        } else if w[1] < w[0] && w[1] <= w[2] && curv != 0.0 {
            minima.push(peak);
        }
    }
    let ratios = |v: &[f64]| v.windows(2).fold(0.0f64, |m, w| m.max((w[1] / w[0]).abs()));
    ratios(&maxima).max(ratios(&minima))
}

#[test]
#[cfg_attr(debug_assertions, ignore = "heavy: run in release")]
fn h_hinged_plate_oscillates_at_the_added_inertia_frequency() {
    let i_a = added_inertia();
    println!("H: closed-form added inertia {i_a:.6e} kg m^2");
    let (a, b) = (plate_run(100), plate_run(200));
    for (what, r) in [("T/100", &a), ("T/200", &b)] {
        println!(
            "H {what}: omega_m/omega {:.6} over {} crossings, turning-point ratio {:.5}, {:.2} flow solves a step; H4 fluid moment up to {:.4e} N m, -sum(M a)/sum(a^2) / I_a = {:.6}",
            r.omega / TAU, r.crossings, r.growth, r.iterations, r.moment, r.inertia / i_a
        );
    }
    let h1 = (a.omega / TAU - 1.0).abs();
    let h2 = (b.omega - a.omega).abs() / a.omega;
    let hc = (a.omega / (TAU * 5.0f64.sqrt()) - 1.0).abs();
    println!("H1 {h1:.3e} (limit 0.02); H2 {h2:.3e} (limit 5e-3); Hc {hc:.3} (limit >= 0.08)");
    assert!(h1 <= 0.02, "H1 {h1}");
    assert!(h2 <= 5e-3, "H2 {h2}");
    for r in [&a, &b] {
        assert!(
            r.growth <= 1.0 + 1e-3 && r.crossings >= 6,
            "H3 {} {}",
            r.growth,
            r.crossings
        );
    }
    assert!(hc >= 0.08, "Hc {hc}");
}

// ---- R: refusals ----

/// `text` is refused by `Case::parse_toml` at `path`; the message, and the line the diagnostic names.
fn refused(what: &str, text: &str, path: &str) -> (String, Option<usize>) {
    let d = Case::parse_toml(text)
        .err()
        .unwrap_or_else(|| panic!("{what}: not refused\n{text}"));
    let shown: Vec<String> = d.iter().map(ToString::to_string).collect();
    let hit = d.iter().find(|x| x.path == path);
    let hit = hit.unwrap_or_else(|| panic!("{what}: no diagnostic at {path}: {shown:#?}"));
    println!("{what}: {hit}");
    (hit.message.clone(), hit.line)
}

fn with(text: &str, old: &str, new: &str) -> String {
    assert!(text.contains(old), "the text has no {old:?}");
    text.replacen(old, new, 1)
}

fn clean() -> String {
    piston_motion(LIGHT, stiffness(LIGHT), 0.01, "", &strong())
}

/// The clean text turned into a prescribed rotation, without its spring and its coupling.
fn clean_prescribed() -> String {
    let t = piston_motion(LIGHT, 1.0, 0.01, "", "");
    let t = &t[..t.find("[motions.piston]").unwrap()];
    format!("{t}[motions.piston]\nkind = \"prescribed\"\naxis = [0.0, 0.0, 1.0]\nangular_velocity = 0.1\n")
}

#[test]
fn r1_region_motion_together_with_six_dof_is_refused() {
    let key = "dynamic_mesh.region_motion";
    for (what, text) in [
        (
            "R1 motion",
            with(&clean(), "enabled = true", "enabled = true\nmotion = \"six_dof\""),
        ),
        ("R1 table", format!("{}\n[dynamic_mesh.six_dof]\nmass = 1.0\n", clean())),
    ] {
        let (m, line) = refused(what, &text, key);
        let at = text.lines().position(|l| l.starts_with("region_motion =")).unwrap() + 1;
        assert_eq!(line, Some(at), "{what}: line");
        assert!(m.contains("six_dof"), "{what}: {m}");
    }
}

#[test]
fn r2_the_other_refusals_are_located() {
    let (c, p) = (clean(), clean_prescribed());
    let key = "dynamic_mesh.region_motion";
    let coupling = |k: &str| format!("dynamic_mesh.region_coupling.{k}");
    let named = "region_motion = \"piston\"";
    let dofs = "dofs = [\"translation\"]";
    let smoothing = "deformation = \"smoothing\"";
    let mass = format!("inertia = {LIGHT:?}");
    let rows: Vec<(&str, String, String)> = vec![
        (
            "no such motion",
            with(&c, named, "region_motion = \"pistn\""),
            key.into(),
        ),
        (
            "a fixed motion",
            with(
                &p,
                "kind = \"prescribed\"\naxis = [0.0, 0.0, 1.0]\nangular_velocity = 0.1",
                "kind = \"fixed\"",
            ),
            key.into(),
        ),
        (
            "compressible",
            with(&p, "algorithm = \"piso\"", "algorithm = \"compressible\""),
            key.into(),
        ),
        (
            "layering",
            with(&p, smoothing, "deformation = \"layering\""),
            key.into(),
        ),
        (
            "remeshing",
            with(&p, smoothing, "deformation = \"remeshing\""),
            key.into(),
        ),
        (
            "no moving patch",
            with(
                &with(&c, "moving_patches = [\"xmin\"]\n", ""),
                smoothing,
                "deformation = \"rigid\"",
            ),
            "dynamic_mesh.moving_patches".into(),
        ),
        (
            "a displacement beside it",
            with(
                &p,
                named,
                &format!("{named}\ndisplacement_expression_x = \"1 [m/s] * t\""),
            ),
            "dynamic_mesh.displacement_expression_x".into(),
        ),
        (
            "an angle beside it",
            with(
                &p,
                named,
                &format!("{named}\nrotation_angle_expression = \"t / 1 [s]\""),
            ),
            "dynamic_mesh.rotation_angle_expression".into(),
        ),
        (
            "a region",
            with(&c, dofs, &format!("{dofs}\nregion = \"fluid\"")),
            "motions.piston.region".into(),
        ),
        (
            "coupling without a motion",
            with(&c, &format!("{named}\n"), ""),
            "dynamic_mesh.region_coupling".into(),
        ),
        (
            "strong with a prescribed motion",
            with(
                &p,
                "[motions.piston]",
                "[dynamic_mesh.region_coupling]\nscheme = \"strong\"\n[motions.piston]",
            ),
            coupling("scheme"),
        ),
        (
            "strong with resting walls",
            with(
                &with(&c, smoothing, "deformation = \"rigid\""),
                named,
                &format!("{named}\nrest_patches = [\"ymin\"]"),
            ),
            coupling("scheme"),
        ),
        (
            "strong and explicit",
            with(
                &c,
                "[connectors.spring]",
                "[motions.piston.coupling]\nscheme = \"explicit\"\n[connectors.spring]",
            ),
            coupling("scheme"),
        ),
        (
            "tolerance",
            with(&c, "tolerance = 1e-8", "tolerance = 0.0"),
            coupling("tolerance"),
        ),
        (
            "added mass",
            with(&c, &format!("added_mass = {M_A:?}"), "added_mass = -1.0"),
            coupling("added_mass"),
        ),
        (
            "cap",
            with(&c, "max_iterations = 20", "max_iterations = 0"),
            coupling("max_iterations"),
        ),
        (
            "two DOFs",
            with(&c, dofs, "dofs = [\"translation\", \"rotation\"]"),
            "motions.piston.dofs".into(),
        ),
        (
            "a prescribed translation",
            with(&p, "kind = \"prescribed\"", &format!("kind = \"prescribed\"\n{dofs}")),
            "motions.piston.dofs".into(),
        ),
        (
            "inertia_from",
            with(&c, &mass, "inertia_from = { solid_case = \"a.toml\", set = \"b\" }"),
            "motions.piston.inertia_from".into(),
        ),
        (
            "initial",
            with(&c, &mass, &format!("{mass}\ninitial = {{ angle = 0.1 }}")),
            "motions.piston.initial".into(),
        ),
        (
            "the DOF's other name",
            with(&c, "a = \"piston.translation\"", "a = \"piston.rotation\""),
            "connectors.spring.a".into(),
        ),
    ];
    for (what, text, path) in &rows {
        refused(&format!("R2 {what}"), text, path);
    }
    // found when the run is built, where the patches are known
    let text = piston_motion(LIGHT, 1.0, 0.01, "force_patches = [\"lid\"]", "");
    let d = Simulation::new(&parse(&text))
        .err()
        .expect("R2: an unknown force patch is not refused");
    println!("R2 force patch: {}", d[0]);
    assert_eq!(d[0].path, "motions.piston.force_patches");
}

#[test]
fn rc_the_texts_without_their_faults_load() {
    for (what, text) in [("solved", clean()), ("prescribed", clean_prescribed())] {
        let d = Case::parse_toml(&text).err().unwrap_or_default();
        println!("Rc {what}: {} diagnostics", d.len());
        assert!(d.is_empty(), "Rc {what}: {d:#?}");
    }
}

// ---- K: the keys ----

#[test]
fn k1_the_keys_are_absent_until_written() {
    let data = Case::new().tree.to_json();
    let dm = &data["dynamic_mesh"];
    assert!(dm.get("enabled").is_some());
    assert!(
        dm.get("region_motion").is_none() && dm.get("region_coupling").is_none(),
        "K1: {dm}"
    );
    let js = rcfd_api::schema::case_schema().to_json_schema();
    let node = &js["properties"]["dynamic_mesh"]["properties"];
    assert_eq!(node["region_coupling"]["x-rcfd-optional"], json!(true));
    assert!(node["region_motion"]["type"] == json!("string") && node["region_motion"]["default"] == json!(""));
}

/// K2, the half a test can hold (the comparison with the base is in the addendum): the committed Studio inventory has the
/// key and the ten keys of its coupling table.
#[test]
fn k2_the_inventory_holds_the_new_keys() {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../apps/studio-web/capabilities/inventory.json");
    let inv: Value = serde_json::from_str(&std::fs::read_to_string(&path).unwrap()).unwrap();
    let have: Vec<&str> = inv["capabilities"]
        .as_array()
        .unwrap()
        .iter()
        .filter_map(|c| c["id"].as_str())
        .collect();
    for k in [
        "scheme",
        "relaxation",
        "added_mass",
        "tolerance",
        "force_scale",
        "moment_scale",
        "max_iterations",
        "at_cap",
        "wall_pressure",
    ] {
        let id = format!("case:dynamic_mesh.region_coupling.{k}");
        assert!(have.contains(&id.as_str()), "K2: {id}");
    }
    assert!(have.contains(&"case:dynamic_mesh.region_motion"), "K2");
}
