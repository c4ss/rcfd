//! F-1122 (ADR 1282): `[load_only.<name>]` of the solid case file. A bar with a load-only block at its tip, its mesh in a
//! native mesh file, run from case texts against the closed forms of a bar with the block's mass at its tip (S1 to S3, M1,
//! M2, H1, H2, T1, N1), the conservation of the mapped loads and of the mass (C1, C2, P1, N2), the bar alone (B1, E1), the
//! refusals (R1 to R3) and the report (W1). Every value is printed.

use rcfd_api::case::Diagnostic;
use rcfd_api::solid_case::{
    run_solid_case_any, AdvancedOutcome, CaseRun, DynamicOutcome, IntermediateOutcome, SolidCase, SolidOutcome,
};
use rcfd_core::vec3::{cross, norm, sub, Vec3};
use rcfd_fem::buckling::{factors, BucklingOptions};
use rcfd_fem::builders::{hex_box, tet_box, upgrade_to_tet10};
use rcfd_fem::geometric::Prestress;
use rcfd_fem::loads::nodal_load_vector;
use rcfd_fem::solve::{solve_static, StaticOptions};
use rcfd_fem::{BlockProperty, Constraint, ElementKind, FaceRef, Load, Material, SolidMesh, SolidModel};
use rcfd_io::native_mesh::{write_file, NativeMesh};
use serde_json::Value;
use std::f64::consts::PI;
use std::path::{Path, PathBuf};

/// A list of measured values against their limits; every value is printed, the test fails at the end if any missed.
struct Checks(Vec<String>);

impl Checks {
    fn holds(&mut self, name: &str, ok: bool, detail: &str) {
        println!("{name}: {detail} {}", if ok { "met" } else { "MISSED" });
        if !ok {
            self.0.push(format!("{name}: {detail}"));
        }
    }
    fn at_most(&mut self, name: &str, value: f64, limit: f64) {
        self.holds(name, value <= limit, &format!("{value:.6e} (limit <= {limit:e})"));
    }
    fn finish(self) {
        assert!(self.0.is_empty(), "missed: {:?}", self.0);
    }
}

// ----------------------------------------------------------------------------------------------------------- the bar

const E: f64 = 2e11;
const RHO: f64 = 7850.0;
const RHO_BLOCK: f64 = 39250.0;
const A: f64 = 0.01;
const M: f64 = 78.5;
const T: f64 = 1e6;
const F: f64 = 1e4;
/// The cells of the section, unequal on purpose.
const Y: [f64; 4] = [0.0, 0.02, 0.05, 0.1];
const Z: [f64; 3] = [0.0, 0.04, 0.1];

/// `kL` of mode `n` (from 0) of the bar with the tip mass `M = rho A L`: `kL tan(kL) = 1`, by bisection.
fn root(n: usize) -> f64 {
    let (mut lo, mut hi) = (n as f64 * PI, (n as f64 + 0.5) * PI);
    for _ in 0..200 {
        let m = 0.5 * (lo + hi);
        // On (n pi, n pi + pi/2) the tangent rises from 0 to infinity.
        if m * m.tan() < 1.0 {
            lo = m;
        } else {
            hi = m;
        }
    }
    lo
}

fn wave_speed() -> f64 {
    (E / RHO).sqrt()
}

fn first_omega() -> f64 {
    root(0) * wave_speed()
}

fn centroid(mesh: &SolidMesh, e: usize) -> Vec3 {
    let ids = mesh.element_nodes(e);
    let mut c = [0.0; 3];
    for &n in ids {
        for i in 0..3 {
            c[i] += mesh.nodes()[n][i] / ids.len() as f64;
        }
    }
    c
}

/// The bar and its block as one mesh. An element takes a copy of its own (shared with the other elements that detach it) of
/// each node for which `detach(node, centroid)` holds.
fn mesh_with(tets: bool, detach: impl Fn(Vec3, Vec3) -> bool) -> SolidMesh {
    let (size, div) = ([1.2, 0.1, 0.1], [48, 3, 2]);
    let raw = if tets {
        tet_box([0.0; 3], size, [12, 3, 2]).unwrap()
    } else {
        hex_box([0.0; 3], size, div).unwrap()
    };
    let place = |p: &Vec3| {
        [
            p[0],
            Y[(p[1] / 0.1 * 3.0).round() as usize],
            Z[(p[2] / 0.1 * 2.0).round() as usize],
        ]
    };
    let mut nodes: Vec<Vec3> = raw.nodes().iter().map(place).collect();
    let n = nodes.len();
    let mut copy = vec![None; n];
    let mut conn = Vec::new();
    for e in 0..raw.n_elements() {
        let c = centroid(&raw, e);
        for &a in raw.element_nodes(e) {
            conn.push(if detach(nodes[a], c) {
                *copy[a].get_or_insert_with(|| {
                    nodes.push(nodes[a]);
                    nodes.len() - 1
                })
            } else {
                a
            });
        }
    }
    let mut mesh = SolidMesh::new(nodes).unwrap();
    mesh.add_block(raw.element_kind(0), conn).unwrap();
    for name in ["xmin", "xmax", "ymax", "zmax"] {
        let faces = raw.surface_set(name).unwrap().to_vec();
        let mut ids: Vec<usize> = faces.iter().flat_map(|&f| mesh.face_nodes(f)).collect();
        ids.sort_unstable();
        ids.dedup();
        mesh.add_surface_set(name, faces).unwrap();
        mesh.add_node_set(name, ids).unwrap();
    }
    let on_block = |mesh: &SolidMesh, name: &str| -> Vec<FaceRef> {
        let faces = mesh.surface_set(name).unwrap().iter().copied();
        faces.filter(|f| centroid(mesh, f.element)[0] > 1.0).collect()
    };
    let side = on_block(&mesh, "ymax");
    let mut two = on_block(&mesh, "zmax");
    two.extend(on_block(&mesh, "xmax"));
    mesh.add_surface_set("side", side).unwrap();
    mesh.add_surface_set("two", two).unwrap();
    for (name, lo, hi) in [
        ("bar", 0.0, 1.0),
        ("block", 1.0, 1.2),
        ("near", 1.0, 1.1),
        ("far", 1.1, 1.2),
        ("everything", 0.0, 1.2),
    ] {
        let x = |e: usize| centroid(&mesh, e)[0];
        let set = (0..mesh.n_elements()).filter(|&e| x(e) > lo && x(e) < hi).collect();
        mesh.add_element_set(name, set).unwrap();
    }
    if tets {
        mesh = upgrade_to_tet10(&mesh).unwrap().0;
    }
    mesh
}

fn whole() -> SolidMesh {
    mesh_with(false, |_, _| false)
}

fn at_tip(p: &Vec3) -> bool {
    (p[0] - 1.0).abs() < 1e-9
}

/// The bar alone, made here and not by the library: the elements left of x = 1 with their nodes in the old order, the
/// surface set `end` at x = 1.
fn bar_alone() -> SolidMesh {
    let mesh = whole();
    let elements = mesh.element_set("bar").unwrap();
    let mut number = vec![None; mesh.nodes().len()];
    let mut nodes = Vec::new();
    for (n, p) in mesh.nodes().iter().enumerate() {
        if p[0] < 1.0 + 1e-9 {
            number[n] = Some(nodes.len());
            nodes.push(*p);
        }
    }
    let ids = elements.iter().flat_map(|&e| mesh.element_nodes(e));
    let conn = ids.map(|&n| number[n].unwrap()).collect();
    let mut out = SolidMesh::new(nodes).unwrap();
    out.add_block(ElementKind::Hex8, conn).unwrap();
    let mut end = Vec::new();
    for element in 0..out.n_elements() {
        for face in 0..6 {
            let f = FaceRef { element, face };
            if out.face_nodes(f).iter().all(|&n| at_tip(&out.nodes()[n])) {
                end.push(f);
            }
        }
    }
    assert_eq!(end.len(), 6);
    out.add_surface_set("end", end).unwrap();
    let root = (0..out.nodes().len()).filter(|&n| out.nodes()[n][0] == 0.0).collect();
    out.add_node_set("xmin", root).unwrap();
    out.add_element_set("bar", (0..out.n_elements()).collect()).unwrap();
    out
}

// --------------------------------------------------------------------------------------------------------- the cases

const LOAD_ONLY: &str = "[load_only.tip]\nelement_set = \"block\"\n";
/// The one-dimensional bar: x at the root, y and z everywhere up to x = 1.
const BAR: &str = "[node_sets.line]\nbox_min = [-1.0, -1.0, -1.0]\nbox_max = [1.0001, 1.0, 1.0]\n\n\
                   [constraints.line]\nset = \"line\"\ncomponents = [\"y\", \"z\"]\n\n\
                   [constraints.root]\nset = \"xmin\"\ncomponents = [\"x\"]\n";
const CLAMPED: &str = "[constraints.root]\nset = \"xmin\"\ncomponents = [\"x\", \"y\", \"z\"]\n";
const PULL: &str = "[loads.pull]\nkind = \"traction\"\nset = \"xmax\"\ntraction = [1.0e6, 0.0, 0.0]\n";
const OBLIQUE: &str = "[loads.side]\nkind = \"traction\"\nset = \"side\"\ntraction = [1.0e6, 2.0e6, -3.0e6]\n";

fn material(name: &str, density: f64) -> String {
    format!(
        "[materials.{name}]\nelement_set = \"{name}\"\nyoungs_modulus = {E:?}\npoisson_ratio = 0.0\ndensity = {density:?}\n\n"
    )
}

fn text(parts: &[&str]) -> String {
    let (bar, block) = (material("bar", RHO), material("block", RHO_BLOCK));
    let mut out = format!("[mesh]\nsource = \"file\"\nfile = \"bar.rcfdmesh\"\n\n{bar}{block}");
    for p in parts {
        out.push_str(p);
        out.push('\n');
    }
    out.push_str("[output]\nvtu = \"result.vtu\"\n");
    out
}

/// A folder of its own with the mesh and the case; its output folder is empty.
fn folder(tag: &str, mesh: &SolidMesh, text: &str) -> (PathBuf, PathBuf) {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join("f1122").join(tag);
    let _ = std::fs::remove_dir_all(&dir);
    let out = dir.join("out");
    std::fs::create_dir_all(&out).unwrap();
    let native = NativeMesh {
        solid: Some(mesh.clone()),
        ..Default::default()
    };
    write_file(dir.join("bar.rcfdmesh"), &native).unwrap();
    std::fs::write(dir.join("case.toml"), text).unwrap();
    (dir.join("case.toml"), out)
}

fn run(tag: &str, mesh: &SolidMesh, text: &str) -> (PathBuf, Result<CaseRun, Vec<Diagnostic>>) {
    let (case, out) = folder(tag, mesh, text);
    let r = run_solid_case_any(&case, Some(&out));
    (out, r)
}

fn run_ok(tag: &str, text: &str) -> CaseRun {
    run(tag, &whole(), text).1.unwrap_or_else(|d| panic!("{tag}: {d:?}"))
}

fn built(tag: &str, mesh: &SolidMesh, text: &str) -> SolidModel {
    let (case, _) = folder(tag, mesh, text);
    let case = SolidCase::load(case).unwrap_or_else(|d| panic!("{tag}: {d:?}"));
    case.build().unwrap_or_else(|d| panic!("{tag}: {d:?}")).model
}

fn report(run: &CaseRun) -> &Value {
    match run {
        CaseRun::Solid(r) => &r.report,
        CaseRun::Intermediate(r) => &r.report,
        CaseRun::Dynamic(r) => &r.report,
        CaseRun::Advanced(r) => &r.report,
        _ => panic!("another run"),
    }
}

/// The largest error of the x displacements at x = L against `exact`, over `scale`.
fn tip_error(model: &SolidModel, u: &[f64], exact: f64, scale: f64) -> f64 {
    let dofs = model.dof_map();
    let tip = model.mesh().nodes().iter().enumerate().filter(|(_, p)| at_tip(p));
    let values: Vec<f64> = tip.map(|(n, _)| u[dofs.equation(n, 0).unwrap()]).collect();
    assert_eq!(values.len(), 12);
    values.iter().fold(0.0, |m, v| m.max((v - exact).abs() / scale.abs()))
}

// ------------------------------------------------------------------------------------------------------- closed forms

#[test]
fn s1_to_s3_the_static_tip_displacement() {
    let mut c = Checks(Vec::new());
    let l = 1.0;
    let g = 9.81;
    let w2 = 1e4;
    for (id, load, exact) in [
        ("S1 end traction", PULL, F * l / (E * A)),
        (
            "S2 gravity",
            "[loads.g]\nkind = \"gravity\"\nacceleration = [9.81, 0.0, 0.0]\n",
            RHO * g * l * l / (2.0 * E) + M * g * l / (E * A),
        ),
        (
            "S3 centrifugal",
            "[loads.c]\nkind = \"centrifugal\"\naxis = [0.0, 0.0, 1.0]\nspeed = 100.0\n",
            RHO * w2 * l * l * l / (3.0 * E) + M * w2 * l * l / (E * A),
        ),
    ] {
        let CaseRun::Solid(r) = run_ok(&id[..2], &text(&[LOAD_ONLY, BAR, load])) else {
            panic!("not a static run")
        };
        let SolidOutcome::Static { result, .. } = &r.outcome else {
            panic!("not a static run")
        };
        let e = tip_error(&r.setup.model, result.displacement_values(), exact, exact);
        println!("{id}: exact {exact:e} m");
        c.at_most(id, e, 1e-9);
    }
    c.finish();
}

const MODAL: &str = "[analysis]\ntype = \"modal\"\nmodes = 3\n";

#[test]
fn m1_m2_n1_the_first_frequency() {
    let mut c = Checks(Vec::new());
    let exact = first_omega() / (2.0 * PI);
    assert!((exact - 691.1418322461324).abs() < 1e-9, "{exact}");
    let f1 = report(&run_ok("M1", &text(&[LOAD_ONLY, BAR, MODAL])))["frequencies"][0]
        .as_f64()
        .unwrap();
    println!("M1: {f1} Hz, exact {exact} Hz");
    c.at_most("M1", (f1 / exact - 1.0).abs(), 1e-3);
    let bare = 0.25 * wave_speed();
    let n1 = (f1 / bare - 1.0).abs();
    c.holds(
        "N1",
        n1 >= 1e-3,
        &format!("{n1:.6e} (limit >= 1e-3), bar alone {bare} Hz"),
    );
    let pull = PULL.replace("1.0e6", "2.0e8");
    let run = run_ok(
        "M2",
        &text(&[LOAD_ONLY, BAR, &pull, "[prestressed_modal]\nmodes = 3\n"]),
    );
    let CaseRun::Intermediate(r) = &run else {
        panic!("not a run of ADR 0863")
    };
    let IntermediateOutcome::PrestressedModal(m) = &r.outcome else {
        panic!("not the pre-stressed modes")
    };
    let ratio = m.frequencies[0] / f1;
    c.at_most("M2", (ratio / (1.0f64 + 2e8 / E).sqrt() - 1.0).abs(), 1e-6);
    c.finish();
}

#[test]
fn h1_h2_t1_the_dynamic_tip_displacement() {
    let mut c = Checks(Vec::new());
    let omega = 0.5 * first_omega();
    let k = omega / wave_speed();
    let exact = F / (E * A * k / k.tan() - M * omega * omega);
    let t = text(&[
        LOAD_ONLY,
        BAR,
        PULL,
        &format!("[direct_harmonic]\nfrequencies = [{omega:?}]\n"),
    ]);
    let CaseRun::Advanced(r) = run_ok("H1", &t) else {
        panic!("not a run of ADR 0869")
    };
    let AdvancedOutcome::DirectHarmonic(s) = &r.outcome else {
        panic!("not the direct harmonic response")
    };
    c.at_most("H1", tip_error(&r.setup.model, &s.responses[0].re, exact, exact), 1e-3);
    let harmonic = format!("[harmonic]\nmodes = 8\nfrequencies = [{omega:?}]\n");
    let CaseRun::Dynamic(r) = run_ok("H2", &text(&[LOAD_ONLY, BAR, PULL, &harmonic])) else {
        panic!("not a run of ADR 0866")
    };
    let DynamicOutcome::Harmonic(s) = &r.outcome else {
        panic!("not the harmonic response")
    };
    c.at_most("H2", tip_error(&r.setup.model, &s.responses[0].re, exact, exact), 1e-3);

    let half = PI / first_omega();
    let mut u = 0.0;
    for n in 0..2000 {
        let q = root(n);
        let m = RHO * A * (0.5 - (2.0 * q).sin() / (4.0 * q)) + M * q.sin().powi(2);
        let w = q * wave_speed();
        u += q.sin().powi(2) * F / (m * w * w) * (1.0 - (w * half).cos());
    }
    let transient = format!("[transient]\ntime_step = {:?}\nsteps = 2000\n", half / 2000.0);
    let CaseRun::Dynamic(r) = run_ok("T1", &text(&[LOAD_ONLY, BAR, PULL, &transient])) else {
        panic!("not a run of ADR 0866")
    };
    let DynamicOutcome::Transient(h) = &r.outcome else {
        panic!("not the transient")
    };
    let u0 = F / (E * A);
    println!("T1: exact {} static displacements at t = {half:e} s", u / u0);
    c.at_most("T1", tip_error(&r.setup.model, &h.displacement, u, u0), 1e-3);
    c.finish();
}

// ------------------------------------------------------------------------------------------------- loads and masses

/// The force and the moment about the origin of a load vector.
fn resultants(model: &SolidModel, f: &[f64]) -> (Vec3, Vec3) {
    let dofs = model.dof_map();
    let (mut force, mut moment) = ([0.0; 3], [0.0; 3]);
    for (n, x) in model.mesh().nodes().iter().enumerate() {
        let v = [0, 1, 2].map(|c| f[dofs.equation(n, c).unwrap()]);
        let m = cross(*x, v);
        for c in 0..3 {
            force[c] += v[c];
            moment[c] += m[c];
        }
    }
    (force, moment)
}

/// Sums of forces at points: the resultant and the moment about the origin.
fn sum(forces: &[(Vec3, Vec3)]) -> (Vec3, Vec3) {
    let (mut force, mut moment) = ([0.0; 3], [0.0; 3]);
    for (x, v) in forces {
        let m = cross(*x, *v);
        for c in 0..3 {
            force[c] += v[c];
            moment[c] += m[c];
        }
    }
    (force, moment)
}

const SIDE: (Vec3, Vec3) = ([1.1, 0.1, 0.05], [2e4, 4e4, -6e4]);

#[test]
fn c1_c2_n2_the_loads_keep_their_force_and_moment() {
    let mut c = Checks(Vec::new());
    let p = 5e6;
    let pressure = "[loads.two]\nkind = \"pressure\"\nset = \"two\"\npressure = 5.0e6\n";
    let nodal = "[node_sets.corner]\nbox_min = [1.15, 0.09, -1.0]\nbox_max = [2.0, 1.0, 1.0]\n\n\
                 [loads.corner]\nkind = \"nodal_force\"\nset = \"corner\"\nforce = [100.0, -200.0, 300.0]\n";
    for (kind, tets) in [("hex8", false), ("tet10", true)] {
        let mesh = mesh_with(tets, |_, _| false);
        let corner: Vec<(Vec3, Vec3)> = mesh
            .nodes()
            .iter()
            .filter(|x| x[0] >= 1.15 && x[1] >= 0.09)
            .map(|x| (*x, [100.0, -200.0, 300.0]))
            .collect();
        for (name, load, by_hand) in [
            ("traction", OBLIQUE, sum(&[SIDE])),
            (
                "pressure",
                pressure,
                sum(&[
                    ([1.2, 0.05, 0.05], [-p * A, 0.0, 0.0]),
                    ([1.1, 0.05, 0.1], [0.0, 0.0, -p * 0.02]),
                ]),
            ),
            ("nodal force", nodal, sum(&corner)),
        ] {
            let model = built(
                &format!("C1_{kind}_{}", &name[..2]),
                &mesh,
                &text(&[LOAD_ONLY, CLAMPED, load]),
            );
            let (f, m) = resultants(&model, &nodal_load_vector(&model, &[]).unwrap());
            let size = norm(by_hand.0);
            c.at_most(
                &format!("C1 {kind} {name}, force"),
                norm(sub(f, by_hand.0)) / size,
                1e-12,
            );
            let e = norm(sub(m, by_hand.1)) / (size * 1.2);
            c.at_most(&format!("C1 {kind} {name}, moment"), e, 1e-12);
        }
    }
    // N2: the force alone, shared by the weights (it then acts at their centre, the middle of the section).
    let centre = [1.0, 0.05, 0.05];
    let (_, whole_moment) = sum(&[SIDE]);
    let (_, without) = sum(&[(centre, SIDE.1)]);
    let n2 = norm(sub(without, whole_moment)) / (norm(SIDE.1) * 1.2);
    c.holds("N2", n2 >= 1e-12, &format!("{n2:.6e} (limit >= 1e-12)"));

    let CaseRun::Solid(r) = run_ok("C2", &text(&[LOAD_ONLY, CLAMPED, OBLIQUE])) else {
        panic!("not a static run")
    };
    let SolidOutcome::Static { result, .. } = &r.outcome else {
        panic!("not a static run")
    };
    let (f, m) = resultants(&r.setup.model, result.reactions().unwrap());
    let minus = |v: Vec3| [-v[0], -v[1], -v[2]];
    let size = norm(SIDE.1);
    c.at_most("C2 force", norm(sub(minus(f), SIDE.1)) / size, 1e-8);
    c.at_most("C2 moment", norm(sub(minus(m), whole_moment)) / (size * 1.2), 1e-8);
    c.finish();
}

#[test]
fn p1_the_mass_is_on_the_shared_nodes() {
    let mut c = Checks(Vec::new());
    for (kind, tets, nodes) in [("hex8", false, 12), ("tet10", true, 35)] {
        let mesh = mesh_with(tets, |_, _| false);
        let model = built(&format!("P1_{kind}"), &mesh, &text(&[LOAD_ONLY, CLAMPED, PULL]));
        let masses = model.nodal_masses();
        let total: f64 = masses.iter().map(|m| m.1).sum();
        c.at_most(&format!("P1 {kind}, sum"), (total / M - 1.0).abs(), 1e-12);
        let x = model.mesh().nodes();
        let tip = x.iter().filter(|p| at_tip(p)).count();
        let ok = masses.iter().all(|(n, m)| at_tip(&x[*n]) && *m > 0.0);
        c.holds(
            &format!("P1 {kind}, nodes"),
            ok && masses.len() == nodes && tip == nodes,
            &format!(
                "{} masses, all positive at x = L: {ok}; {tip} nodes there",
                masses.len()
            ),
        );
        if !tets {
            // The tributary width of a grid line: half of each neighbouring cell.
            let width = |grid: &[f64], v: f64| {
                let i = grid.iter().position(|g| *g == v).unwrap();
                0.5 * (grid[(i + 1).min(grid.len() - 1)] - grid[i.max(1) - 1])
            };
            let worst = masses.iter().fold(0.0f64, |w, (n, m)| {
                let share = width(&Y, x[*n][1]) * width(&Z, x[*n][2]) / A;
                w.max((m / (share * M) - 1.0).abs())
            });
            c.at_most("P1 hex8, tributary shares", worst, 1e-12);
        }
    }
    c.finish();
}

// ------------------------------------------------------------------------------------------------------ no stiffness

#[test]
fn b1_the_buckling_factors_of_the_bar_alone() {
    let mut c = Checks(Vec::new());
    let push = PULL.replace("[1.0e6", "[-1.0e6");
    let t = text(&[LOAD_ONLY, CLAMPED, &push, "[buckling]\nfactors = 3\n"]);
    let CaseRun::Intermediate(r) = run_ok("B1", &t) else {
        panic!("not a run of ADR 0863")
    };
    let IntermediateOutcome::Buckling(b) = &r.outcome else {
        panic!("not a buckling run")
    };
    let mut m = SolidModel::new(bar_alone());
    m.add_material("bar", Material::isotropic_elastic(E, 0.0, RHO, 0.0).unwrap())
        .unwrap();
    for i in 0..3 {
        m.add_constraint(Constraint::displacement("xmin", i, 0.0)).unwrap();
    }
    m.add_load(Load::traction("end", [-T, 0.0, 0.0])).unwrap();
    let s = solve_static(&m, &StaticOptions::default()).unwrap();
    let lib = factors(&m, &Prestress::from_static(&m, &s).unwrap(), &BucklingOptions::new(3)).unwrap();
    println!("B1: {:?} against {:?}", b.factors, lib.factors);
    assert_eq!((b.factors.len(), lib.factors.len()), (3, 3));
    let worst = b.factors.iter().zip(&lib.factors);
    c.at_most("B1", worst.fold(0.0, |w, (x, y)| w.max((x / y - 1.0).abs())), 1e-8);
    c.finish();
}

#[test]
fn e1_a_block_without_mass_and_loads_gives_the_bytes_of_the_bar_alone() {
    let rest = "[node_sets.end]\nbox_min = [0.999, -1.0, -1.0]\nbox_max = [1.001, 1.0, 1.0]\n\n\
                [loads.end]\nkind = \"nodal_force\"\nset = \"end\"\nforce = [10.0, -20.0, 5.0]\n\n\
                [loads.g]\nkind = \"gravity\"\nacceleration = [0.0, 0.0, -9.81]\n";
    let block = material("block", RHO_BLOCK);
    let with = text(&[LOAD_ONLY, CLAMPED, rest]).replace(&block, &material("block", 0.0));
    let without = text(&[CLAMPED, rest]).replace(&block, "");
    let vtu = |tag: &str, mesh: &SolidMesh, t: &str| {
        let (out, r) = run(tag, mesh, t);
        r.unwrap_or_else(|d| panic!("{tag}: {d:?}"));
        std::fs::read(out.join("result.vtu")).unwrap()
    };
    let (a, b) = (vtu("E1_with", &whole(), &with), vtu("E1_alone", &bar_alone(), &without));
    println!("E1: {} and {} bytes, equal: {}", a.len(), b.len(), a == b);
    assert!(a == b);
}

// ---------------------------------------------------------------------------------------------------------- refusals

/// One refusal: the diagnostic at `path`, its line the one that holds `line`, its message holding `part`; no file written.
fn refused(c: &mut Checks, id: &str, mesh: &SolidMesh, t: &str, path: &str, line: &str, part: &str) {
    let (out, r) = run(&id.replace([' ', '.'], "_"), mesh, t);
    let files = std::fs::read_dir(out).unwrap().count();
    let Err(errs) = r else {
        c.holds(id, false, "not refused");
        return;
    };
    let expected = t.lines().position(|l| l == line).map(|i| i + 1);
    assert!(expected.is_some(), "{id}: no line '{line}'");
    let found = errs.iter().find(|d| d.path == path && d.message.contains(part));
    let ok = found.is_some_and(|d| d.line == expected) && files == 0;
    let shown = found.or(errs.first()).unwrap();
    c.holds(
        id,
        ok,
        &format!(
            "line {:?} (expected {expected:?}), {}: {}",
            shown.line, shown.path, shown.message
        ),
    );
}

#[test]
fn r1_a_region_without_a_deformable_neighbour() {
    let mut c = Checks(Vec::new());
    let key = "load_only.tip.element_set";
    let base = text(&[LOAD_ONLY, CLAMPED, PULL]);
    let share = "share no node with a deformable element";
    let line = "element_set = \"block\"";
    // The materials name the same sets, so the entry's own line is the last one that reads so.
    let own = |t: &str| t.replacen(line, "element_set = \"block\" # material", 1);
    let apart = mesh_with(false, |p, c| at_tip(&p) && c[0] > 1.0);
    refused(&mut c, "R1 apart", &apart, &own(&base), key, line, share);
    let stray = mesh_with(false, |p, c| (p[0] - 1.1).abs() < 1e-9 && c[0] > 1.1);
    refused(&mut c, "R1 stray piece", &stray, &own(&base), key, line, share);
    let two = "[load_only.near]\nelement_set = \"near\"\n\n[load_only.tip]\nelement_set = \"far\"\n";
    let t = text(&[two, CLAMPED, PULL]);
    refused(
        &mut c,
        "R1 behind another",
        &whole(),
        &t,
        key,
        "element_set = \"far\"",
        share,
    );
    let all = text(&["[load_only.tip]\nelement_set = \"everything\"\n", CLAMPED, PULL]);
    refused(
        &mut c,
        "R1 everything",
        &whole(),
        &all,
        key,
        "element_set = \"everything\"",
        share,
    );
    c.finish();
}

#[test]
fn r2_sets_that_lose_members_tables_and_a_line_of_nodes() {
    let mut c = Checks(Vec::new());
    let mesh = whole();
    let alone = "belong to load-only elements alone";
    for (table, entry, line) in [
        (
            "constraints",
            "[constraints.end]\nset = \"xmax\" # end\ncomponents = [\"x\"]\n",
            "set = \"xmax\" # end",
        ),
        (
            "linear_constraints",
            "[linear_constraints.end]\nset = \"xmax\" # end\ndirection = [1.0, 0.0, 0.0]\n",
            "set = \"xmax\" # end",
        ),
        (
            "rigid_sets",
            "[rigid_sets.end]\nset = \"xmax\" # end\nreference = [1.2, 0.0, 0.0]\n",
            "set = \"xmax\" # end",
        ),
        (
            "supports",
            "[supports.end]\nkind = \"foundation\"\nset = \"side\" # end\nstiffness = 1.0e9\n",
            "set = \"side\" # end",
        ),
    ] {
        let t = text(&[LOAD_ONLY, CLAMPED, PULL, entry]);
        refused(
            &mut c,
            &format!("R2 {table}"),
            &mesh,
            &t,
            &format!("{table}.end.set"),
            line,
            alone,
        );
    }
    for table in [
        "rotating",
        "cyclic",
        "cyclic_modal",
        "nonlinear",
        "time_stepping",
        "fatigue",
        "random_vibration",
        "radiated_sound",
        "reduction",
        "superelements",
    ] {
        let header = format!("[{table}]");
        let t = text(&[LOAD_ONLY, CLAMPED, PULL, &format!("{header}\n")]);
        let part = "is not available with [load_only]";
        refused(&mut c, &format!("R2 table {table}"), &mesh, &t, table, &header, part);
    }
    let edge = mesh_with(false, |p, c| at_tip(&p) && p[2] < 0.1 && c[0] > 1.0);
    let t = text(&[LOAD_ONLY, CLAMPED, OBLIQUE]);
    let line = "which lie on one line and cannot carry it";
    refused(
        &mut c,
        "R2 line of nodes",
        &edge,
        &t,
        "loads.side.set",
        "set = \"side\"",
        line,
    );
    c.finish();
}

/// R3; `thickness`: the shell block has one, which a native mesh file does not store (addendum 1).
fn key_refusals(thickness: bool) {
    let mut c = Checks(Vec::new());
    let mesh = whole();
    let key = "load_only.tip.element_set";
    let entry = |body: &str| text(&[&format!("[load_only.tip]\n{body}\n"), CLAMPED, PULL]);
    let mut check = |id: &str, mesh: &SolidMesh, t: &str, path: &str, line: &str, part: &str| {
        refused(&mut c, id, mesh, t, path, line, part);
    };
    let t = entry("element_set = \"far\"\nstiffness = 1.0");
    check(
        "R3 unknown key",
        &mesh,
        &t,
        "load_only.tip.stiffness",
        "stiffness = 1.0",
        "unknown setting",
    );
    check("R3 no set", &mesh, &entry(""), key, "[load_only.tip]", "required");
    check(
        "R3 a number",
        &mesh,
        &entry("element_set = 3"),
        key,
        "element_set = 3",
        "expected",
    );
    let t = entry("element_set = \"nose\"");
    check(
        "R3 unknown set",
        &mesh,
        &t,
        key,
        "element_set = \"nose\"",
        "does not exist",
    );
    let two = "[load_only.a]\nelement_set = \"near\"\n\n[load_only.tip]\nelement_set = \"block\" # tip\n";
    let t = text(&[two, CLAMPED, PULL]);
    check(
        "R3 twice",
        &mesh,
        &t,
        key,
        "element_set = \"block\" # tip",
        "is also in load_only.a",
    );
    let t = entry("element_set = \"far\"").replace(&material("block", RHO_BLOCK), &material("near", RHO_BLOCK));
    check(
        "R3 no material",
        &mesh,
        &t,
        key,
        "element_set = \"far\"",
        "needs one for its density",
    );
    let mut with_shell = mesh.clone();
    let ids = mesh.face_nodes(mesh.surface_set("xmax").unwrap()[0]);
    let b = with_shell.add_block(ElementKind::Shell4, ids).unwrap();
    if thickness {
        let property = BlockProperty::shell(0.001).unwrap();
        with_shell.set_block_property(b, property).unwrap();
    }
    with_shell.add_element_set("skin", vec![mesh.n_elements()]).unwrap();
    let t = entry("element_set = \"skin\"")
        + "\n[materials.skin]\nelement_set = \"skin\" # m\nyoungs_modulus = 1.0e9\npoisson_ratio = 0.0\n";
    check(
        "R3 a shell",
        &with_shell,
        &t,
        key,
        "element_set = \"skin\"",
        "a load-only set takes solid elements",
    );
    c.finish();
}

#[test]
#[ignore = "ADR 1282 addendum 1: record of a defective set-up, the mesh file stores no shell thickness"]
fn r3_the_key_itself() {
    key_refusals(true);
}

#[test]
fn r3_the_key_itself_corrected() {
    key_refusals(false);
}

// -------------------------------------------------------------------------------------------------------- the report

/// W1; `plain`: the tables of the case without the key.
fn reports(plain: &str) {
    let mut c = Checks(Vec::new());
    for (name, extra) in [
        ("static", ""),
        ("modal", MODAL),
        ("buckling", "[buckling]\nfactors = 1\n"),
        ("prestressed_modal", "[prestressed_modal]\nmodes = 1\n"),
        ("harmonic", "[harmonic]\nmodes = 2\nfrequencies = [100.0]\n"),
        ("transient", "[transient]\ntime_step = 1.0e-5\nsteps = 2\n"),
        ("direct_harmonic", "[direct_harmonic]\nfrequencies = [100.0]\n"),
    ] {
        let push = PULL.replace("[1.0e6", "[-1.0e6");
        let run = run_ok(&format!("W1_{name}"), &text(&[LOAD_ONLY, CLAMPED, &push, extra]));
        let r = report(&run);
        let tip = &r["load_only"]["sets"]["tip"];
        let mass = tip["mass"].as_f64().unwrap_or(f64::NAN);
        let ok = r["analysis"] == name
            && tip["element_set"] == "block"
            && tip["elements"] == 48
            && tip["parts"] == 1
            && tip["shared_nodes"] == 12
            && (mass / M - 1.0).abs() <= 1e-12
            && r["mesh"]["elements"] == 240;
        c.holds(&format!("W1 {name}"), ok, &format!("{}", r["load_only"]["sets"]));
    }
    let run = run_ok("W1_without", &text(&[CLAMPED, PULL, plain]));
    let none = report(&run).get("load_only").is_none() && report(&run)["mesh"]["elements"] == 288;
    c.holds("W1 without the key", none, &format!("no load_only: {none}"));
    c.finish();
}

#[test]
#[ignore = "ADR 1282 addendum 1: record of a defective set-up, the static report refuses nodes of two materials"]
fn w1_the_report_of_every_analysis() {
    reports("");
}

#[test]
fn w1_the_report_of_every_analysis_corrected() {
    reports(MODAL);
}
