//! F-729 (ADR 1035): planar periodic sliding in the case tree (`[mesh.sliding]` with `[mesh.sliding.planar]` on
//! `mesh.generator = "box_2d"`, `periodic_x = true`: the periodic channel cut at `y = ly/2` into a slider and a stator of
//! the same period). Checks K1p, L0p, K0p (the pair and the keys), W1p to W4p (the wall conditions of the slider in its
//! image), U1p, U2p, C3p, X0p, X1p (a uniform flow over two periods), CW1, CWN (plane Couette flow with the slider's wall),
//! TF1, TF2, TFL (the through-flow between porous plates against its closed form), L1p, L2p (the tree loop is ADR 0634's
//! library loop) and E1p, E2p (refusals). The limits are those registered in ADR 1035 before this code ran; each test
//! prints every measured number and then asserts the registered checks it carries.

use rcfd_api::case::Case;
use rcfd_api::sim::Simulation;
use rcfd_core::vec3::{self, Vec3};
use rcfd_fv::bc::FixedValue;
use rcfd_fv::convection::face_flux;
use rcfd_fv::pimple::PimpleSolver;
use rcfd_fv::sliding_periodic::{periodic_sliding_step, planar_slider_wall_conditions};
use rcfd_fv::{FvGeometry, VectorField};
use rcfd_mesh::gen::{annulus_3d_sector, axis_coords, box_2d_coords, Grading};
use rcfd_mesh::sliding_periodic::{PeriodicSlidingInterface, PeriodicSlidingMesh};
use rcfd_mesh::PatchKind;
use std::sync::Arc;
use std::time::Instant;

/// ADR 0634's planar step (no node coincidence in 420 steps, `arith.py`).
const DT: f64 = 0.00493;
/// 420 steps: 2.07 periods, re-imaging at 203 and 406.
const STEPS: usize = 420;
const REIMAGING: [usize; 2] = [203, 406];
/// The slider's velocity.
const V: f64 = 1.0;
/// The through-flow of TF: `v0`, `Re = v0 ly / nu`.
const V0: f64 = 0.025;
const RE: f64 = 0.25;
const N_SLIDER: usize = 20 * 8;

/// PC and the solver of ADR 1035 (`@SLIDING@`, `@INITIAL@`, `@YMIN@`, `@YMAX@` replaced).
const BASE: &str = r#"[mesh]
generator = "box_2d"
nx = 20
ny = 16
lx = 1.0
ly = 1.0
periodic_x = true
@SLIDING@
[physics]
nu = 0.1

[initial]
@INITIAL@

[boundaries.ymin]
@YMIN@

[boundaries.ymax]
@YMAX@

[solver]
algorithm = "piso"
convection = "central"
non_orthogonal_correctors = 6
momentum_rel_tol = 1e-13
pressure_rel_tol = 1e-13
pressure_abs_tol = 1e-16
momentum_max_iter = 5000
pressure_max_iter = 5000
dt = 0.00493
end_time = 10.0
"#;

fn sliding(walls: &str) -> String {
    format!(
        "\n[mesh.sliding]\nrotor_walls = \"{walls}\"\n\n[mesh.sliding.planar]\nslide_velocity = 1.0\nstator_nx = 16\n"
    )
}

const WALL: &str = "velocity = \"fixed\"";
const UNIFORM: &str = "velocity = \"fixed\"\nvelocity_value = [0.3, 0.5, 0.0]";
const TF_IN: &str = "velocity = \"fixed\"\nvelocity_value = [0.0, 0.025, 0.0]";
const TF_OUT: &str = "velocity = \"fixed\"\nvelocity_value = [1.0, 0.025, 0.0]";
const U: Vec3 = [0.3, 0.5, 0.0];

/// The perturbation of FL1 and FL2: the stream function `psi = 0.5 sin(2 pi x) y^2 (1 - y)^2`.
const PX: &str = " + 0.5 [m/s] * sin(2 * pi * x / 1 [m]) * 2 * (y / 1 [m]) * (1 - y / 1 [m]) * (1 - 2 * y / 1 [m])";
const PY: &str = " - 0.5 [m/s] * 2 * pi * cos(2 * pi * x / 1 [m]) * (y / 1 [m])^2 * (1 - y / 1 [m])^2";

fn cw_initial(perturbed: bool) -> String {
    let (px, py) = if perturbed { (PX, PY) } else { ("", "") };
    format!("velocity_expression_x = \"1 [m/s] * y / 1 [m]{px}\"\nvelocity_expression_y = \"0 [m/s]{py}\"")
}

fn tf_initial(perturbed: bool) -> String {
    let (px, py) = if perturbed { (PX, PY) } else { ("", "") };
    format!(
        "velocity_expression_x = \"1 [m/s] * (exp(0.25 * y / 1 [m]) - 1) / (exp(0.25) - 1){px}\"\nvelocity_expression_y = \"0.025 [m/s]{py}\""
    )
}

fn text(sliding: &str, initial: &str, ymin: &str, ymax: &str) -> String {
    BASE.replace("@SLIDING@", sliding)
        .replace("@INITIAL@", initial)
        .replace("@YMIN@", ymin)
        .replace("@YMAX@", ymax)
}

/// US: `rotor_walls` at its default (not written).
fn us() -> String {
    let s = sliding("rotating").replace("rotor_walls = \"rotating\"\n", "");
    text(&s, "velocity = [0.3, 0.5, 0.0]", UNIFORM, UNIFORM)
}

fn cw(walls: &str, perturbed: bool) -> String {
    text(&sliding(walls), &cw_initial(perturbed), WALL, WALL)
}

fn tf(perturbed: bool) -> String {
    text(&sliding("rotating"), &tf_initial(perturbed), TF_IN, TF_OUT)
}

/// The closed form of TF (ADR 1035, the references): `u = V (exp(Re y) - 1) / (exp(Re) - 1)`, `v = v0`.
fn tf_exact(y: f64) -> Vec3 {
    [V * ((RE * y).exp() - 1.0) / (RE.exp() - 1.0), V0, 0.0]
}

fn case(t: &str) -> Case {
    Case::parse_toml(t).unwrap_or_else(|e| panic!("{e:?}\n{t}"))
}

fn sim_of(t: &str) -> Simulation {
    Simulation::new(&case(t)).unwrap_or_else(|e| panic!("{e:?}"))
}

type Fails = Vec<(&'static str, String)>;

fn check(fails: &mut Fails, id: &'static str, ok: bool, what: String) {
    println!("{id}: {what} -> {}", if ok { "met" } else { "MISSED" });
    if !ok {
        fails.push((id, what));
    }
}

fn require(fails: &Fails, ids: &[&str]) {
    let bad: Vec<_> = fails.iter().filter(|x| ids.contains(&x.0)).collect();
    assert!(bad.is_empty(), "{bad:?}");
}

fn last(sim: &Simulation, name: &str) -> f64 {
    *sim.monitors
        .get(name)
        .unwrap_or_else(|| panic!("no monitor {name}"))
        .y
        .last()
        .unwrap()
}

/// A measure for a running maximum: NaN counts as infinite.
fn finite_or_inf(x: f64) -> f64 {
    if x.is_nan() {
        f64::INFINITY
    } else {
        x
    }
}

/// The largest value over all steps and over the re-imaging steps alone.
#[derive(Debug, Default, Clone, Copy)]
struct Max {
    all: f64,
    reim: f64,
}

impl Max {
    fn put(&mut self, x: f64, reim: bool) {
        let x = finite_or_inf(x);
        self.all = self.all.max(x);
        if reim {
            self.reim = self.reim.max(x);
        }
    }
    fn within(&self, limit: f64) -> bool {
        self.all <= limit && self.reim <= limit
    }
    fn show(&self) -> String {
        format!("{:.3e} (re-imaging steps {:.3e})", self.all, self.reim)
    }
}

/// Per-step records of a tree run of the planar pair.
#[derive(Debug, Default)]
struct Stats {
    net: Max,
    gcl: Max,
    cont: Max,
    non_orth: Max,
    pieces_bad: usize,
    no_wrap: usize,
    reimaged: Vec<usize>,
    /// `max_c abs(u_c - u_ref(x_c)) / scale` and `max_c abs(p_c - pbar) / scale^2`.
    u_dev: Max,
    p_dev: Max,
}

fn patch_flux(sim: &Simulation, name: &str) -> f64 {
    let m = &sim.geom.mesh;
    m.patch(name).unwrap().faces().map(|f| sim.flux()[f]).sum()
}

/// One tree step and its records; `reference` gives the velocity the field is compared with, `scale` its scale.
fn tree_step(sim: &mut Simulation, st: &mut Stats, n: usize, reference: &dyn Fn(Vec3) -> Vec3, scale: f64) {
    let k0 = sim.monitors.get("sliding_image").map_or(0.0, |m| *m.y.last().unwrap());
    sim.step();
    assert!(sim.failure().is_none(), "step {n}: {:?}", sim.failure());
    let reim = last(sim, "sliding_image") > k0;
    if reim {
        st.reimaged.push(n);
    }
    let faces = sim.sliding_interface_faces().unwrap().len();
    let wraps = sim.sliding_wrap_pairs().unwrap().len();
    if faces + wraps != 36 {
        st.pieces_bad += 1;
    }
    if wraps == 0 {
        st.no_wrap += 1;
    }
    let q_in = -patch_flux(sim, "ymin");
    if q_in > 0.0 {
        st.net
            .put((last(sim, "sliding_interface_flux") + q_in).abs() / q_in, reim);
    }
    st.gcl.put(last(sim, "sliding_gcl"), reim);
    st.cont.put(last(sim, "continuity"), reim);
    st.non_orth.put(last(sim, "sliding_non_orthogonality"), reim);
    let m = &sim.geom.mesh;
    let u = &sim.velocity().values;
    let du = m
        .cell_centres()
        .iter()
        .zip(u)
        .map(|(x, v)| vec3::norm(vec3::sub(*v, reference(*x))))
        .fold(0.0, f64::max)
        / scale;
    let p = sim.field("p").unwrap();
    let v = m.cell_volumes();
    let pbar = p.iter().zip(v).map(|(a, b)| a * b).sum::<f64>() / v.iter().sum::<f64>();
    let dp = p.iter().map(|x| (x - pbar).abs()).fold(0.0, f64::max) / (scale * scale);
    st.u_dev.put(du, reim);
    st.p_dev.put(dp, reim);
}

fn run_tree(t: &str, reference: &dyn Fn(Vec3) -> Vec3, scale: f64) -> (Simulation, Stats, f64) {
    let t0 = Instant::now();
    let mut sim = sim_of(t);
    let mut st = Stats::default();
    for n in 1..=STEPS {
        tree_step(&mut sim, &mut st, n, reference, scale);
    }
    (sim, st, t0.elapsed().as_secs_f64())
}

/// C3p's measure: the re-imaging steps and the final offset.
fn c3(fails: &mut Fails, name: &str, sim: &Simulation, st: &Stats) {
    let off = last(sim, "sliding_offset");
    check(
        fails,
        "C3p",
        st.reimaged == REIMAGING && off >= 2.0,
        format!(
            "{name}: re-imaging steps {:?} ({REIMAGING:?}), final sliding_offset {off:.6} (>= 2), image {}",
            st.reimaged,
            last(sim, "sliding_image")
        ),
    );
}

fn x0(fails: &mut Fails, name: &str, st: &Stats) {
    check(
        fails,
        "X0p",
        st.non_orth.within(70.0),
        format!(
            "{name}: every step sliding_non_orthogonality {} deg (70)",
            st.non_orth.show()
        ),
    );
}

// -------------------------------------------------------------------------------------------------------------------
// The library pair and loop
// -------------------------------------------------------------------------------------------------------------------

/// The test's own pair of PC (ADR 1035 FL1L / FL2L): `box_2d_coords` on uniform lines, thickness `lx / nx`.
fn library_pair() -> PeriodicSlidingInterface {
    let dz = 1.0 / 20.0;
    let ys_s = axis_coords(8, 0.5, Grading::Uniform).unwrap();
    let ys_r: Vec<f64> = ys_s.iter().map(|y| 0.5 + y).collect();
    let block = |n: usize, ys: &[f64]| {
        let xs = axis_coords(n, 1.0, Grading::Uniform).unwrap();
        let mut m = box_2d_coords(&xs, ys, dz).unwrap();
        m.set_periodic("xmin", "xmax").unwrap();
        m.set_periodic("xmax", "xmin").unwrap();
        m
    };
    PeriodicSlidingInterface::planar(
        block(20, &ys_r),
        "ymin",
        block(16, &ys_s),
        "ymax",
        [1.0, 0.0, 0.0],
        1e-8,
    )
    .unwrap()
}

fn zoned(mut m: PeriodicSlidingMesh) -> PeriodicSlidingMesh {
    let n = m.n_rotor_cells();
    m.mesh.add_cell_zone("rotor", (0..n).collect()).unwrap();
    m
}

/// ADR 0634's turned loop on the solver of a tree simulation that the tree never steps.
struct LibLoop {
    sc: PeriodicSlidingInterface,
    cur: PeriodicSlidingMesh,
    walls: Vec<String>,
}

impl LibLoop {
    fn new(walls: &[&str]) -> Self {
        let sc = library_pair();
        let cur = zoned(sc.mesh_turned(0.0).unwrap());
        LibLoop {
            sc,
            cur,
            walls: walls.iter().map(|s| s.to_string()).collect(),
        }
    }

    fn step(&mut self, s: &mut PimpleSolver) {
        let turned = V * (s.time + DT);
        let new = zoned(self.sc.mesh_turned(turned).unwrap());
        let st = periodic_sliding_step(&s.geom, &self.cur, &new, &s.phi, &s.u.values, DT).unwrap();
        let g = s.geom.clone();
        let dpdn = if self.walls.is_empty() {
            Vec::new()
        } else {
            planar_slider_wall_conditions(&mut s.u, &st, &g, &new, &self.walls, V, DT).unwrap()
        };
        s.step_sliding_periodic(DT, st, dpdn).unwrap();
        self.cur = new;
        assert!(
            s.u.values.iter().flatten().all(|x| x.is_finite()),
            "non-finite velocity"
        );
    }
}

fn max_diff(a: &[Vec3], b: &[Vec3]) -> f64 {
    a.iter()
        .zip(b)
        .map(|(x, y)| vec3::norm(vec3::sub(*x, *y)))
        .fold(0.0, f64::max)
}

// -------------------------------------------------------------------------------------------------------------------
// K: the pair and the keys
// -------------------------------------------------------------------------------------------------------------------

#[test]
fn k_the_pair_and_the_keys() {
    let mut fails = Fails::new();
    let sim = sim_of(&us());
    let m = &sim.geom.mesh;
    let size = |n: &str| m.patch(n).map(|p| p.size);
    let kind = |n: &str| m.patch(n).map(|p| p.kind.clone());
    let zone = m.cell_zone("rotor").map(|z| z.ids.clone());
    let zone_ok = zone.as_deref() == Some(&(0..N_SLIDER).collect::<Vec<_>>()[..]);
    let faces = sim.sliding_interface_faces().unwrap().len();
    let wraps = sim.sliding_wrap_pairs().unwrap().len();
    let sizes = [
        ("xmin", 16),
        ("xmax", 16),
        ("ymin", 16),
        ("ymax", 20),
        ("frontAndBack", 576),
        ("sliding_wrap_a", 0),
        ("sliding_wrap_b", 0),
    ];
    let sizes_ok = sizes.iter().all(|(n, k)| size(n) == Some(*k));
    let cyclic = kind("xmin") == Some(PatchKind::Cyclic) && kind("xmax") == Some(PatchKind::Cyclic);
    let q =
        rcfd_mesh::non_conformal::interface_non_orthogonality(m, sim.sliding_interface_faces().unwrap(), 70.0).unwrap();
    let got: Vec<(String, usize)> = m.patches().iter().map(|p| (p.name.clone(), p.size)).collect();
    check(
        &mut fails,
        "K1p",
        m.n_cells() == 288 && zone_ok && sizes_ok && cyclic && faces == 32 && wraps == 0 && q.worst_deg <= 70.0,
        format!(
            "{} cells (288), zone rotor 0..{N_SLIDER} {zone_ok}, patches {got:?}, xmin / xmax cyclic {cyclic}, {faces} direct faces (32), {wraps} wrap pairs (0), worst interface non-orthogonality {:.2} deg (70)",
            m.n_cells(),
            q.worst_deg
        ),
    );
    // L0p: against the library pair at offset 0
    let lib = zoned(library_pair().mesh_turned(0.0).unwrap());
    let (h_tree, h_lib) = (m.content_hash(), lib.mesh.content_hash());
    check(
        &mut fails,
        "L0p",
        h_tree == h_lib,
        format!("tree mesh {h_tree:#018x}, library pair {h_lib:#018x}"),
    );
    // K0p (i): box_2d without the table
    let plain = case(&text("", "velocity = [0.3, 0.5, 0.0]", UNIFORM, UNIFORM));
    let (j0, t0) = (plain.tree().to_json(), plain.to_toml());
    let k0a = j0.pointer("/mesh/sliding").is_none() && !t0.contains("sliding");
    // K0p (ii): ADR 0646's sector case FS (the table without [mesh.sliding.planar])
    let fs = case(&fs_text());
    let (j1, t1) = (fs.tree().to_json(), fs.to_toml());
    let k0b =
        j1.pointer("/mesh/sliding").is_some() && j1.pointer("/mesh/sliding/planar").is_none() && !t1.contains("planar");
    check(
        &mut fails,
        "K0p",
        k0a && k0b,
        format!("box_2d without the table: no /mesh/sliding and no 'sliding' in to_toml {k0a}; FS: no /mesh/sliding/planar and no 'planar' in to_toml {k0b}"),
    );
    require(&fails, &["K1p", "L0p", "K0p"]);
}

/// ADR 0646's FS (the sector with `[mesh.sliding]`, walls at rest), as `sliding_sector_case_f711.rs` writes it.
fn fs_text() -> String {
    let r = "sqrt((x / 1 [m])^2 + (y / 1 [m])^2)";
    let t = "atan2(y / 1 [m], x / 1 [m])";
    let ux = "0.08333333333333333 [m/s] * (6 * (R^2 - 1) * (4 - R^2) / R * cos(6 * T) * cos(T) + 2 * R * (5 - 2 * R^2) * sin(6 * T) * sin(T))";
    let uy = "0.08333333333333333 [m/s] * (6 * (R^2 - 1) * (4 - R^2) / R * cos(6 * T) * sin(T) - 2 * R * (5 - 2 * R^2) * sin(6 * T) * cos(T))";
    let sub = |e: &str| e.replace('R', r).replace('T', t);
    format!(
        r#"[mesh]
generator = "annulus_3d_sector_cylindrical_interface"
nx = 24
nx_right = 20
sector_angle = 60.0
ny = 8
nz = 1
ny_right = 8
nz_right = 1
r_in = 1.0
r_interface = 1.5
r_out = 2.0
lz = 0.1

[mesh.sliding]
angular_velocity = 1.0
rotor_walls = "rest"

[physics]
nu = 0.01

[initial]
velocity_expression_x = "{}"
velocity_expression_y = "{}"

[boundaries.inner]
velocity = "fixed"

[boundaries.outer]
velocity = "fixed"

[boundaries.zmin]
velocity = "symmetry"

[boundaries.zmax]
velocity = "symmetry"

[solver]
algorithm = "piso"
convection = "central"
non_orthogonal_correctors = 6
dt = 0.005
end_time = 10.0
"#,
        sub(ux),
        sub(uy)
    )
}

// -------------------------------------------------------------------------------------------------------------------
// W: the wall conditions of the slider in its image
// -------------------------------------------------------------------------------------------------------------------

/// WP of ADR 1035 from the offset `a` to `b` (`dt = 0.005`): (largest `ymax` value error, largest `abs(dpdn)` on both
/// patches, `ymin` faces not zero, `reimage` is `None`, image change).
fn wp(a: f64, b: f64) -> (f64, f64, usize, bool, i64) {
    let dt = 0.005;
    let sc = library_pair();
    let old = zoned(sc.mesh_turned(a).unwrap());
    let new = zoned(sc.mesh_turned(b).unwrap());
    let og = FvGeometry::new(Arc::new(old.mesh.clone())).unwrap();
    let mut u = VectorField::uniform("U", &og, [0.0; 3]);
    for (c, x) in og.mesh.cell_centres().iter().enumerate() {
        u.values[c] = [x[0], -x[1], 0.0];
    }
    u.set_bc(&og, "ymax", Box::new(FixedValue::vector([1.0, 0.0, 0.0])))
        .unwrap();
    u.set_bc(&og, "ymin", Box::new(FixedValue::vector([0.0; 3]))).unwrap();
    let phi = face_flux(&og, &u.values, &u.boundary_values(&og));
    let st = periodic_sliding_step(&og, &old, &new, &phi, &u.values, dt).unwrap();
    let walls = vec!["ymax".to_string(), "ymin".to_string()];
    let dpdn = planar_slider_wall_conditions(&mut u, &st, &og, &new, &walls, 1.0, dt).unwrap();
    let g = &st.geom;
    let bv = u.boundary_values(g);
    let ni = g.n_internal;
    let mut e_top: f64 = 0.0;
    for f in g.mesh.patch("ymax").unwrap().faces() {
        e_top = e_top.max(vec3::norm(vec3::sub(bv[f - ni], [1.0, 0.0, 0.0])));
    }
    let mut not_zero = 0;
    let mut dmax: f64 = 0.0;
    for name in ["ymax", "ymin"] {
        for f in g.mesh.patch(name).unwrap().faces() {
            dmax = dmax.max(finite_or_inf(dpdn[f - ni].abs()));
            if name == "ymin" && bv[f - ni] != [0.0; 3] {
                not_zero += 1;
            }
        }
    }
    (e_top, dmax, not_zero, st.reimage.is_none(), new.image - old.image)
}

#[test]
fn w_wall_conditions_of_the_slider_in_its_image() {
    let mut fails = Fails::new();
    let (e1, d1, z1, r1, k1) = wp(0.0123, 0.0173);
    check(
        &mut fails,
        "W1p",
        e1 <= 1e-12 && d1 <= 1e-9 && k1 == 0,
        format!("step without re-imaging (image change {k1}): ymax values against [1, 0, 0] {e1:.3e} (1e-12), dpdn {d1:.3e} (1e-9)"),
    );
    let (e2, d2, z2, r2, k2) = wp(1.0 - 0.0025, 1.0 + 0.0025);
    check(
        &mut fails,
        "W2p",
        e2 <= 1e-12 && d2 <= 1e-9 && r2 && k2 == 1 && r1,
        format!("re-imaging step (image change {k2}): ymax values {e2:.3e} (1e-12), dpdn {d2:.3e} (1e-9), reimage None {r2} (first step {r1})"),
    );
    check(
        &mut fails,
        "W3p",
        z1 == 0 && z2 == 0,
        format!("ymin (stator) faces not [0, 0, 0]: {z1} and {z2} of 16"),
    );
    // W4p: a sector pair; a mesh that is not the step's
    let ang = 60f64.to_radians();
    let a = annulus_3d_sector(24, 8, 1, 1.0, 1.5, 0.1, ang, Grading::Uniform).unwrap();
    let b = annulus_3d_sector(20, 8, 1, 1.5, 2.0, 0.1, ang, Grading::Uniform).unwrap();
    let ss = PeriodicSlidingInterface::sector(a, "outer", b, "inner", [0.0; 3], [0.0, 0.0, 1.0], ang, 1e-8).unwrap();
    let (o, n) = (ss.mesh_turned(0.01).unwrap(), ss.mesh_turned(0.02).unwrap());
    let og = FvGeometry::new(Arc::new(o.mesh.clone())).unwrap();
    let mut u = VectorField::uniform("U", &og, [0.0; 3]);
    let st = periodic_sliding_step(&og, &o, &n, &vec![0.0; o.mesh.n_faces()], &u.values, 0.005).unwrap();
    let e_sector = planar_slider_wall_conditions(&mut u, &st, &og, &n, &["inner".to_string()], 1.0, 0.005);
    let sc = library_pair();
    let (po, pn) = (sc.mesh_turned(0.01).unwrap(), sc.mesh_turned(0.02).unwrap());
    let pg = FvGeometry::new(Arc::new(po.mesh.clone())).unwrap();
    let mut pu = VectorField::uniform("U", &pg, [0.0; 3]);
    let pst = periodic_sliding_step(&pg, &po, &pn, &vec![0.0; po.mesh.n_faces()], &pu.values, 0.005).unwrap();
    let e_mesh = planar_slider_wall_conditions(&mut pu, &pst, &pg, &n, &["ymax".to_string()], 1.0, 0.005);
    check(
        &mut fails,
        "W4p",
        e_sector.is_err() && e_mesh.is_err(),
        format!("sector pair: {:?}; another mesh: {:?}", e_sector.err(), e_mesh.err()),
    );
    require(&fails, &["W1p", "W2p", "W3p", "W4p"]);
}

// -------------------------------------------------------------------------------------------------------------------
// U: a uniform flow over two periods
// -------------------------------------------------------------------------------------------------------------------

#[test]
fn u_uniform_flow_over_two_periods() {
    let mut fails = Fails::new();
    let (sim, st, secs) = run_tree(&us(), &|_| U, vec3::norm(U));
    println!("US: {STEPS} steps in {secs:.1} s");
    check(
        &mut fails,
        "U1p",
        st.u_dev.within(1e-10) && st.p_dev.within(1e-10),
        format!(
            "every step velocity {} abs(U), pressure {} abs(U)^2 (1e-10 each)",
            st.u_dev.show(),
            st.p_dev.show()
        ),
    );
    check(
        &mut fails,
        "U2p",
        st.gcl.within(1e-12) && st.cont.within(1e-9) && st.net.within(1e-10),
        format!(
            "every step GCL {} (1e-12), continuity {} (1e-9), abs(Q_I + Q_in) / Q_in {} (1e-10)",
            st.gcl.show(),
            st.cont.show(),
            st.net.show()
        ),
    );
    c3(&mut fails, "US", &sim, &st);
    x0(&mut fails, "US", &st);
    check(
        &mut fails,
        "X1p",
        st.pieces_bad == 0 && st.no_wrap == 0,
        format!(
            "steps with direct faces + wrap pairs != 36: {}; steps without a wrap pair: {}",
            st.pieces_bad, st.no_wrap
        ),
    );
    require(&fails, &["U1p", "U2p", "C3p", "X0p", "X1p"]);
}

// -------------------------------------------------------------------------------------------------------------------
// CW: plane Couette flow with the slider's wall
// -------------------------------------------------------------------------------------------------------------------

fn couette(x: Vec3) -> Vec3 {
    [V * x[1], 0.0, 0.0]
}

#[test]
fn cw_couette_flow_with_the_slider_wall() {
    let mut fails = Fails::new();
    let (sim, st, secs) = run_tree(&cw("rotating", false), &couette, V);
    println!("CW: {STEPS} steps in {secs:.1} s");
    check(
        &mut fails,
        "CW1",
        st.u_dev.within(1e-9) && st.p_dev.within(1e-9),
        format!(
            "every step velocity against V y / ly {} V, pressure {} V^2 (1e-9 each)",
            st.u_dev.show(),
            st.p_dev.show()
        ),
    );
    c3(&mut fails, "CW", &sim, &st);
    x0(&mut fails, "CW", &st);
    let (_, stn, _) = run_tree(&cw("rest", false), &couette, V);
    check(
        &mut fails,
        "CWN",
        stn.u_dev.all >= 1e-2,
        format!(
            "control, the slider's wall at rest: CW1's velocity measure {} (>= 1e-2)",
            stn.u_dev.show()
        ),
    );
    require(&fails, &["CW1", "C3p", "X0p", "CWN"]);
}

// -------------------------------------------------------------------------------------------------------------------
// TF: the through-flow between porous plates
// -------------------------------------------------------------------------------------------------------------------

#[test]
fn tf_through_flow_against_the_closed_form() {
    let mut fails = Fails::new();
    let (sim, st, secs) = run_tree(&tf(false), &|x| tf_exact(x[1]), V);
    println!("TF: {STEPS} steps in {secs:.1} s");
    check(
        &mut fails,
        "TF1",
        st.u_dev.within(1e-3),
        format!(
            "every step velocity against the closed form {} V (1e-3)",
            st.u_dev.show()
        ),
    );
    check(
        &mut fails,
        "TF2",
        st.cont.within(1e-9) && st.gcl.within(1e-12) && st.net.within(1e-10),
        format!(
            "every step continuity {} (1e-9), GCL {} (1e-12), abs(Q_I + Q_in) / Q_in {} (1e-10)",
            st.cont.show(),
            st.gcl.show(),
            st.net.show()
        ),
    );
    let lin = sim
        .geom
        .mesh
        .cell_centres()
        .iter()
        .zip(&sim.velocity().values)
        .map(|(x, u)| vec3::norm(vec3::sub(*u, [V * x[1], V0, 0.0])))
        .fold(0.0, f64::max)
        / V;
    check(
        &mut fails,
        "TFL",
        lin >= 1e-2,
        format!("control: last step against the plain Couette profile {lin:.3e} V (>= 1e-2)"),
    );
    c3(&mut fails, "TF", &sim, &st);
    x0(&mut fails, "TF", &st);
    require(&fails, &["TF1", "TF2", "TFL", "C3p", "X0p"]);
}

// -------------------------------------------------------------------------------------------------------------------
// L: the tree loop is the library loop
// -------------------------------------------------------------------------------------------------------------------

fn tree_against_library(fails: &mut Fails, id: &'static str, name: &str, t: &str, walls: &[&str]) {
    let t0 = Instant::now();
    let mut tree = sim_of(t);
    let mut lib_sim = sim_of(t);
    let mut lib = LibLoop::new(walls);
    for _ in 0..STEPS {
        tree.step();
        assert!(tree.failure().is_none(), "{:?}", tree.failure());
        lib.step(lib_sim.pimple_solver_mut().unwrap());
    }
    let sl = lib_sim.pimple_solver().unwrap();
    let smax = sl
        .geom
        .mesh
        .face_area_vectors()
        .iter()
        .map(|s| vec3::norm(*s))
        .fold(0.0, f64::max);
    let lu = max_diff(&tree.velocity().values, &sl.u.values) / V;
    let lp = tree
        .flux()
        .iter()
        .zip(&sl.phi)
        .map(|(a, b)| (a - b).abs())
        .fold(0.0, f64::max)
        / (V * smax);
    let umax = tree
        .velocity()
        .values
        .iter()
        .map(|x| vec3::norm(*x))
        .fold(0.0, f64::max);
    check(
        fails,
        id,
        lu <= 1e-12 && lp <= 1e-12 && tree.flux().len() == sl.phi.len(),
        format!(
            "{name}: tree against the library loop after {STEPS} steps ({:.1} s; largest abs(u) {umax:.4}, image {}): velocity {lu:.3e}, flux {lp:.3e} (1e-12 each)",
            t0.elapsed().as_secs_f64(),
            last(&tree, "sliding_image")
        ),
    );
}

#[test]
fn l_tree_loop_is_the_library_loop() {
    let mut fails = Fails::new();
    tree_against_library(&mut fails, "L1p", "FL1", &cw("rotating", true), &["ymax", "ymin"]);
    tree_against_library(&mut fails, "L2p", "FL2", &tf(true), &[]);
    require(&fails, &["L1p", "L2p"]);
}

// -------------------------------------------------------------------------------------------------------------------
// E: refusals
// -------------------------------------------------------------------------------------------------------------------

fn refusal(t: &str) -> String {
    match Case::parse_toml(t) {
        Err(d) => format!(
            "parse: {}",
            d.iter().map(ToString::to_string).collect::<Vec<_>>().join("; ")
        ),
        Ok(c) => {
            let sem = c.semantic_errors();
            if !sem.is_empty() {
                format!(
                    "semantic: {}",
                    sem.iter().map(ToString::to_string).collect::<Vec<_>>().join("; ")
                )
            } else {
                match Simulation::new(&c) {
                    Err(d) => format!(
                        "new: {}",
                        d.iter().map(ToString::to_string).collect::<Vec<_>>().join("; ")
                    ),
                    Ok(_) => "no error".into(),
                }
            }
        }
    }
}

#[test]
fn e_refusals_are_located() {
    let base = us();
    let cases: Vec<(String, &str)> = vec![
        (
            base.replace("periodic_x = true", "periodic_x = false"),
            "mesh.periodic_x",
        ),
        (base.replace("ny = 16", "ny = 15"), "mesh.ny"),
        (
            base.replace("periodic_x = true", "periodic_x = true\nperiodic_y = true"),
            "mesh.periodic_y",
        ),
        (
            base.replace("periodic_x = true", "periodic_x = true\ngrading = 2.0"),
            "mesh.grading",
        ),
        (
            base.replace("periodic_x = true", "periodic_x = true\nwall_layers = 2"),
            "mesh.wall_layers",
        ),
        (
            base.replace("[mesh.sliding]\n", "[mesh.sliding]\nangular_velocity = 1.0\n"),
            "mesh.sliding.angular_velocity",
        ),
        (
            format!("{base}\n[mesh.sliding.coincidences]\ncoupled = true\n"),
            "mesh.sliding.coincidences",
        ),
        (format!("{base}\n[turbulence]\nmodel = \"k_epsilon\"\n"), "turbulence"),
        (
            fs_text().replace(
                "rotor_walls = \"rest\"\n",
                "rotor_walls = \"rest\"\n\n[mesh.sliding.planar]\nslide_velocity = 1.0\n",
            ),
            "mesh.sliding.planar",
        ),
    ];
    let mut bad = Vec::new();
    for (t, path) in &cases {
        assert!(t != &base && t != &fs_text(), "set-up of {path}");
        let msg = refusal(t);
        let ok = msg != "no error" && (msg.contains(path) || msg.contains("mesh.sliding"));
        println!("E1p {path}: {} -> {msg}", if ok { "met" } else { "MISSED" });
        if !ok {
            bad.push(path.to_string());
        }
    }
    let s = sim_of(&base);
    let e2 = !s.supports_restart();
    println!(
        "E2p: supports_restart {} -> {}",
        s.supports_restart(),
        if e2 { "met" } else { "MISSED" }
    );
    assert!(bad.is_empty() && e2, "E1p {bad:?}, E2p {e2}");
}
