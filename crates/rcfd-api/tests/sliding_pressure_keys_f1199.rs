//! F-1199 (ADR 1154): the case keys `[mesh.sliding.pressure]` (`conservative_non_orth_flux`, `turning_walls`) on ADR
//! 0637's sliding annulus pair. Checks K1, E1 (the keys and their refusals), M1, X0, N1 (mass and continuity with two
//! non-orthogonal correctors), L1, N2 (the tree run equals the library run bit for bit), B1, B2, I1 (the defaults). The
//! limits are those registered in ADR 1154 before this code ran; each test prints its numbers, then asserts.

use rcfd_api::case::Case;
use rcfd_api::sim::Simulation;
use rcfd_core::settings::{Kind, Schema};
use rcfd_core::vec3::{self, Vec3};
use rcfd_fv::pimple::PimpleSolver;
use rcfd_fv::sliding::{rotating_wall_conditions, sliding_step, turning_surface_gradients};
use rcfd_mesh::gen::{annulus_3d, Grading};
use rcfd_mesh::sliding::{SlidingInterface, SlidingMesh};

/// `dt` = the rotor pitch over 8 (ADR 0637).
const DT: f64 = 0.00545415391248228;
/// 6 rotor pitches.
const STEPS: usize = 48;
const U0: f64 = 1.0;
const R_OUT: f64 = 2.0;

/// RT of ADR 1154: TP and TS of ADR 0637 with two correctors; `@PRESSURE@`, `@OUTER@`, `@GEN@` replaced.
const RT: &str = r#"[mesh]
generator = "@GEN@"
nx = 144
ny = 8
nz = 1
nx_right = 120
ny_right = 8
nz_right = 1
r_in = 1.0
r_interface = 1.5
r_out = 2.0
lz = 0.1

[mesh.sliding]
angular_velocity = 1.0
rotor_walls = "rotating"
@PRESSURE@
[physics]
nu = 0.01

[initial]
velocity_expression_x = "-1 [1/s] * y"
velocity_expression_y = "1 [1/s] * x"

[boundaries.inner]
velocity = "fixed"

[boundaries.outer]
@OUTER@

[boundaries.zmin]
velocity = "symmetry"

[boundaries.zmax]
velocity = "symmetry"

[solver]
algorithm = "piso"
convection = "central"
non_orthogonal_correctors = 2
momentum_rel_tol = 1e-13
pressure_rel_tol = 1e-13
pressure_abs_tol = 1e-16
momentum_max_iter = 5000
pressure_max_iter = 5000
dt = 0.00545415391248228
end_time = 1.0
"#;

const TURNING: &str = "velocity = \"moving_wall\"\nwall_rotation_rate = 1.0\nwall_velocity_projection = \"tangential\"";
const KEYS: &str = "[mesh.sliding.pressure]\nconservative_non_orth_flux = true\nturning_walls = [\"outer\"]\n";
const DEFAULTS: &str = "[mesh.sliding.pressure]\nconservative_non_orth_flux = false\nturning_walls = []\n";
const FLUX_ONLY: &str = "[mesh.sliding.pressure]\nconservative_non_orth_flux = true\n";

fn rt_with(pressure: &str, outer: &str, generator: &str) -> String {
    RT.replace("@PRESSURE@", pressure)
        .replace("@OUTER@", outer)
        .replace("@GEN@", generator)
}

fn rt(pressure: &str) -> String {
    rt_with(pressure, TURNING, "annulus_3d_cylindrical_interface")
}

fn case(t: &str) -> Case {
    Case::parse_toml(t).unwrap_or_else(|e| panic!("{e:?}\n{t}"))
}

fn sim_of(t: &str) -> Simulation {
    Simulation::new(&case(t)).unwrap_or_else(|e| panic!("{e:?}"))
}

fn last(sim: &Simulation, name: &str) -> f64 {
    *sim.monitors
        .get(name)
        .unwrap_or_else(|| panic!("no monitor {name}"))
        .y
        .last()
        .unwrap()
}

/// Every step: the net interface flux over `U0 A_I`, the continuity, the interface non-orthogonality.
fn run_tree(sim: &mut Simulation, steps: usize) -> (f64, f64, f64) {
    let (mut net, mut cont, mut q) = (0.0f64, 0.0f64, 0.0f64);
    for _ in 0..steps {
        sim.step();
        assert!(sim.failure().is_none(), "{:?}", sim.failure());
        let m = &sim.geom.mesh;
        let area: f64 = sim
            .sliding_interface_faces()
            .unwrap()
            .iter()
            .map(|&f| m.face_area(f))
            .sum();
        net = net.max(last(sim, "sliding_interface_flux").abs() / (U0 * area));
        cont = cont.max(last(sim, "continuity"));
        q = q.max(last(sim, "sliding_non_orthogonality"));
    }
    (net, cont, q)
}

fn zoned(mut m: SlidingMesh) -> SlidingMesh {
    let n = m.n_rotor_cells();
    m.mesh.add_cell_zone("rotor", (0..n).collect()).unwrap();
    m
}

/// RL: ADR 0216's loop with the two library features, on the solver of a tree simulation of RT0 that the tree never steps.
fn library_loop(s: &mut PimpleSolver, steps: usize) {
    s.settings.conservative_non_orth_flux = true;
    let a = annulus_3d(144, 8, 1, 1.0, 1.5, 0.1, 0.0, Grading::Uniform).unwrap();
    let b = annulus_3d(120, 8, 1, 1.5, 2.0, 0.1, 0.0, Grading::Uniform).unwrap();
    let sc = SlidingInterface::cylindrical(a, "outer", b, "inner", [0.0; 3], [0.0, 0.0, 1.0], 1e-8).unwrap();
    let mut cur = zoned(sc.mesh_at(0.0).unwrap());
    for _ in 0..steps {
        let new = zoned(sc.mesh_at(s.time + DT).unwrap());
        let st = sliding_step(&s.geom, &cur, &new, &s.phi, &s.u.values, DT).unwrap();
        let g = s.geom.clone();
        let mut dpdn = rotating_wall_conditions(&mut s.u, &st, &g, &["inner".to_string()], 1.0, DT).unwrap();
        turning_surface_gradients(
            &mut dpdn,
            &st.geom,
            &["outer".to_string()],
            [0.0; 3],
            [0.0, 0.0, 1.0],
            1.0,
        )
        .unwrap();
        s.step_sliding(DT, st, dpdn).unwrap();
        cur = new;
    }
}

/// Whether `u`, `p`, `phi` of two solvers are equal bit for bit, and the largest velocity difference.
fn same_bits(a: &PimpleSolver, b: &PimpleSolver) -> (bool, f64) {
    let bits = |x: &[f64], y: &[f64]| x.len() == y.len() && x.iter().zip(y).all(|(p, q)| p.to_bits() == q.to_bits());
    let flat = |u: &[Vec3]| u.iter().flatten().copied().collect::<Vec<f64>>();
    let du =
        a.u.values
            .iter()
            .zip(&b.u.values)
            .map(|(x, y)| vec3::norm(vec3::sub(*x, *y)))
            .fold(0.0, f64::max);
    let same = bits(&flat(&a.u.values), &flat(&b.u.values)) && bits(&a.p.values, &b.p.values) && bits(&a.phi, &b.phi);
    (same, du)
}

/// Printed only: the largest rigid-rotation error over the rotor cells and over the stator cells, over `Omega r_out`.
fn rigid_errors(s: &PimpleSolver) -> (f64, f64) {
    let cc = s.geom.mesh.cell_centres();
    let n_rotor = 144 * 8;
    let (mut r, mut st) = (0.0f64, 0.0f64);
    for (c, u) in s.u.values.iter().enumerate() {
        let exact = [-cc[c][1], cc[c][0], 0.0];
        let e = vec3::norm(vec3::sub(*u, exact)) / R_OUT;
        if c < n_rotor {
            r = r.max(e);
        } else {
            st = st.max(e);
        }
    }
    (r, st)
}

fn messages(r: Result<Simulation, Vec<rcfd_api::case::Diagnostic>>) -> String {
    match r {
        Ok(_) => "accepted".into(),
        Err(d) => d
            .iter()
            .map(|x| format!("{}: {}", x.path, x.message))
            .collect::<Vec<_>>()
            .join("; "),
    }
}

#[test]
fn k_the_keys_are_read() {
    let on = sim_of(&rt(KEYS));
    let off = sim_of(&rt(""));
    let (a, b) = (
        on.pimple_solver().unwrap().settings.conservative_non_orth_flux,
        off.pimple_solver().unwrap().settings.conservative_non_orth_flux,
    );
    let typo = Case::parse_toml(&rt("[mesh.sliding.pressure]\nturning_wall = [\"outer\"]\n"));
    let typo_msg = match &typo {
        Err(d) => d.iter().map(ToString::to_string).collect::<Vec<_>>().join("; "),
        Ok(_) => "parsed".into(),
    };
    println!("K1: RT+ setting {a}, RT0 setting {b}; unknown key: {typo_msg}");
    assert!(a && !b && typo.is_err() && typo_msg.contains("sliding"));
}

/// E1 as registered: KNOWN MISS (ADR 1154 amendment 2). Local run at 06a2e2272: the three tree refusals located; the
/// sector case is refused located at parse (`mesh.sliding.pressure`), where this test's helper panics. Run with `--ignored`.
#[test]
#[ignore]
fn e_refusals_are_located_known_miss() {
    let cases = [
        (
            "a name that is not a patch",
            rt("[mesh.sliding.pressure]\nturning_walls = [\"nope\"]\n"),
        ),
        (
            "rotor faces",
            rt("[mesh.sliding.pressure]\nturning_walls = [\"inner\"]\n"),
        ),
        (
            "outer fixed",
            rt_with(KEYS, "velocity = \"fixed\"", "annulus_3d_cylindrical_interface"),
        ),
        (
            "sector generator",
            rt_with(KEYS, TURNING, "annulus_3d_sector_cylindrical_interface"),
        ),
    ];
    let mut ok = true;
    for (what, t) in &cases {
        let m = messages(Simulation::new(&case(t)));
        let hit = m.contains("mesh.sliding.pressure");
        println!("E1 {what}: {m} -> {}", if hit { "located" } else { "NOT LOCATED" });
        ok &= hit;
    }
    assert!(ok);
}

/// E1c of ADR 1154 amendment 2: the four cases of E1, the refusal read where it is made (parse, else `Simulation::new`).
#[test]
fn e_refusals_are_located_where_made() {
    let cases = [
        (
            "a name that is not a patch",
            rt("[mesh.sliding.pressure]\nturning_walls = [\"nope\"]\n"),
        ),
        (
            "rotor faces",
            rt("[mesh.sliding.pressure]\nturning_walls = [\"inner\"]\n"),
        ),
        (
            "outer fixed",
            rt_with(KEYS, "velocity = \"fixed\"", "annulus_3d_cylindrical_interface"),
        ),
        (
            "sector generator",
            rt_with(KEYS, TURNING, "annulus_3d_sector_cylindrical_interface"),
        ),
    ];
    let mut ok = true;
    for (what, t) in &cases {
        let m = messages(Case::parse_toml(t).and_then(|c| Simulation::new(&c)));
        let hit = m.contains("mesh.sliding.pressure");
        println!("E1c {what}: {m} -> {}", if hit { "located" } else { "NOT LOCATED" });
        ok &= hit;
    }
    assert!(ok);
}

#[test]
fn m_rt_mass_and_continuity_with_the_keys() {
    let mut on = sim_of(&rt(KEYS));
    let (net, cont, q) = run_tree(&mut on, STEPS);
    let angle = last(&on, "sliding_angle");
    let (er, es) = rigid_errors(on.pimple_solver().unwrap());
    println!("M1: RT+ every step net interface flux {net:.3e} (1e-10), continuity {cont:.3e} (1e-9)");
    println!(
        "X0: worst interface non-orthogonality {q:.2} deg (70); final angle {angle:.6} rad (>= {:.6})",
        2.0 * std::f64::consts::PI / 120.0
    );
    println!("RT+ rigid-rotation error: rotor {er:.3e}, stator {es:.3e}");
    let mut off = sim_of(&rt(""));
    let (net0, cont0, _) = run_tree(&mut off, STEPS);
    let (er0, es0) = rigid_errors(off.pimple_solver().unwrap());
    println!("N1: RT0 largest continuity {cont0:.3e} (> 1e-9); net interface flux {net0:.3e}");
    println!("RT0 rigid-rotation error: rotor {er0:.3e}, stator {es0:.3e}");
    assert!(net <= 1e-10 && cont <= 1e-9, "M1");
    assert!(q <= 70.0 && angle >= 2.0 * std::f64::consts::PI / 120.0, "X0");
    assert!(cont0 > 1e-9, "N1");
}

#[test]
fn l_tree_equals_library_bit_for_bit() {
    let mut tree = sim_of(&rt(KEYS));
    run_tree(&mut tree, STEPS);
    let mut lib = sim_of(&rt(""));
    library_loop(lib.pimple_solver_mut().unwrap(), STEPS);
    let (same, du) = same_bits(tree.pimple_solver().unwrap(), lib.pimple_solver().unwrap());
    println!("L1: RT+ against RL after {STEPS} steps: u, p, phi equal bit for bit {same} (largest |du| {du:.3e})");
    let mut flux_only = sim_of(&rt(FLUX_ONLY));
    run_tree(&mut flux_only, STEPS);
    let (same_f, du_f) = same_bits(flux_only.pimple_solver().unwrap(), lib.pimple_solver().unwrap());
    let (er, es) = rigid_errors(flux_only.pimple_solver().unwrap());
    println!("N2: RTf against RL: equal {same_f} (largest |du| {du_f:.3e}); RTf rigid-rotation error rotor {er:.3e}, stator {es:.3e}");
    assert!(same, "L1");
    assert!(du_f > 0.0, "N2");
}

#[test]
fn b_keys_omitted_at_their_defaults() {
    let c0 = case(&rt(""));
    let cd = case(&rt(DEFAULTS));
    let c1 = case(&rt(KEYS));
    let json0 = c0.tree.to_json();
    let toml0 = c0.to_toml();
    let absent = json0.pointer("/mesh/sliding/pressure").is_none()
        && !toml0.contains("conservative_non_orth_flux")
        && !toml0.contains("turning_walls");
    let (h0, hd, h1) = (c0.tree.content_hash(), cd.tree.content_hash(), c1.tree.content_hash());
    println!("B1: RT0 without the table {absent}; hashes RT0 {h0:#018x}, RTd {hd:#018x}, RT+ {h1:#018x}");
    let mut a = sim_of(&rt(""));
    let mut d = sim_of(&rt(DEFAULTS));
    run_tree(&mut a, 5);
    run_tree(&mut d, 5);
    let (same, du) = same_bits(a.pimple_solver().unwrap(), d.pimple_solver().unwrap());
    println!("B2: RTd against RT0 after 5 steps equal bit for bit {same} (largest |du| {du:.3e})");
    assert!(absent && h0 == hd && h1 != h0, "B1");
    assert!(same, "B2");
}

/// Leaf keys below `s` as `capabilities.spec.ts` names them (`*` named entries, `[]` object items).
fn leaves(s: &Schema, path: &str, out: &mut Vec<String>) {
    match &s.kind {
        Kind::Object(f) if !f.is_empty() => {
            for x in f.iter().filter(|x| !matches!(x.schema.kind, Kind::Command(_))) {
                leaves(&x.schema, &format!("{path}.{}", x.name), out);
            }
        }
        Kind::Named(item) => leaves(item, &format!("{path}.*"), out),
        Kind::List(item) if matches!(item.kind, Kind::Object(_)) => leaves(item, &format!("{path}.[]"), out),
        _ => out.push(path.to_string()),
    }
}

#[test]
fn i_inventory_rows_of_mesh_sliding() {
    let mut node = rcfd_api::schema::case_schema();
    for seg in ["mesh", "sliding"] {
        let Kind::Object(f) = node.kind else {
            panic!("no object at {seg}")
        };
        node = f.into_iter().find(|x| x.name == seg).unwrap().schema;
    }
    let mut keys = Vec::new();
    leaves(&node, "mesh.sliding", &mut keys);
    let text = std::fs::read_to_string(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../apps/studio-web/capabilities/inventory.json"
    ))
    .unwrap();
    let inv: serde_json::Value = serde_json::from_str(&text).unwrap();
    let rows: Vec<String> = inv["capabilities"]
        .as_array()
        .unwrap()
        .iter()
        .filter_map(|c| c["id"].as_str())
        .filter_map(|id| id.strip_prefix("case:mesh.sliding."))
        .map(|k| format!("mesh.sliding.{k}"))
        .collect();
    let gone: Vec<&String> = rows.iter().filter(|r| !keys.contains(r)).collect();
    let new: Vec<&String> = keys.iter().filter(|k| !rows.contains(k)).collect();
    let allowed = [
        "mesh.sliding.pressure.conservative_non_orth_flux",
        "mesh.sliding.pressure.turning_walls",
    ];
    println!("I1: schema keys {keys:?}; rows not in the schema {gone:?}; keys without a row {new:?}");
    assert!(gone.is_empty() && new.iter().all(|k| allowed.contains(&k.as_str())));
}

// ADR 1154 addendum 4: the keys on a named interface pair (F-1031). F-1031's `two_blocks`, copied: the generator's two
// blocks in one mesh, patches `inner`, `rotor_side`, `stator_side`, `outer`, `zmin`, `zmax`, zone `rotor`.
fn two_blocks(a: &rcfd_mesh::Mesh, b: &rcfd_mesh::Mesh) -> rcfd_mesh::Mesh {
    let (npa, nca) = (a.n_points(), a.n_cells());
    let mut points = a.points().to_vec();
    points.extend_from_slice(b.points());
    let (mut faces, mut owner, mut neighbour) = (Vec::new(), Vec::new(), Vec::new());
    for (m, dp, dc) in [(a, 0, 0), (b, npa, nca)] {
        for f in 0..m.n_internal_faces() {
            faces.push(m.face_points(f).iter().map(|q| q + dp).collect::<Vec<usize>>());
            owner.push(m.owner()[f] + dc);
            neighbour.push(m.neighbour()[f] + dc);
        }
    }
    type Part<'a> = (&'a rcfd_mesh::Mesh, &'a str, usize, usize);
    let parts: [(&str, Vec<Part>); 6] = [
        ("inner", vec![(a, "inner", 0, 0)]),
        ("rotor_side", vec![(a, "outer", 0, 0)]),
        ("stator_side", vec![(b, "inner", npa, nca)]),
        ("outer", vec![(b, "outer", npa, nca)]),
        ("zmin", vec![(a, "zmin", 0, 0), (b, "zmin", npa, nca)]),
        ("zmax", vec![(a, "zmax", 0, 0), (b, "zmax", npa, nca)]),
    ];
    let mut patches = Vec::new();
    for (name, list) in parts {
        let mut size = 0;
        let kind = list[0].0.patch(list[0].1).unwrap().kind.clone();
        for (m, p, dp, dc) in list {
            for f in m.patch(p).unwrap().faces() {
                faces.push(m.face_points(f).iter().map(|q| q + dp).collect());
                owner.push(m.owner()[f] + dc);
                size += 1;
            }
        }
        patches.push((name.to_string(), kind, size));
    }
    let mut out = rcfd_mesh::Mesh::from_face_lists(points, faces, owner, neighbour, patches).unwrap();
    out.add_cell_zone("rotor", (0..nca).collect()).unwrap();
    out
}

/// RT with `pressure` on F-1031's file of the generator's blocks through `interface = "stage"`.
fn rt_named(file: &std::path::Path, pressure: &str) -> String {
    let t = rt(pressure);
    let rest = &t[t.index("\n[mesh.sliding]").unwrap()..];
    let mesh = format!(
        "[mesh]\nsource = \"file\"\nfile = \"{}\"\n\n[mesh.interfaces.stage]\nrotor_zone = \"rotor\"\nrotor_patch = \"rotor_side\"\nstator_patch = \"stator_side\"\norigin = [0.0, 0.0, 0.0]\naxis = [0.0, 0.0, 1.0]\n",
        file.to_string_lossy().replace('\\', "/")
    );
    format!("{mesh}{rest}").replace(
        "rotor_walls = \"rotating\"\n",
        "rotor_walls = \"rotating\"\ninterface = \"stage\"\n",
    )
}

fn fields(sim: &Simulation) -> Vec<Vec<f64>> {
    let mut out: Vec<Vec<f64>> = ["ux", "uy", "uz", "p"].iter().map(|f| sim.field(f).unwrap()).collect();
    out.push(sim.flux().to_vec());
    out
}

#[test]
fn np_the_keys_on_a_named_pair() {
    let dir = std::env::temp_dir().join(format!("rcfd_f1199_np_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let a = annulus_3d(144, 8, 1, 1.0, 1.5, 0.1, 0.0, Grading::Uniform).unwrap();
    let b = annulus_3d(120, 8, 1, 1.5, 2.0, 0.1, 0.0, Grading::Uniform).unwrap();
    let file = dir.join("f.rcfdmesh");
    rcfd_io::native_mesh::write_file(
        &file,
        &rcfd_io::native_mesh::NativeMesh {
            mesh: Some(two_blocks(&a, &b)),
            ..Default::default()
        },
    )
    .unwrap();
    let steps = 10;
    let mut named = sim_of(&rt_named(&file, KEYS));
    let on = named.pimple_solver().unwrap().settings.conservative_non_orth_flux;
    println!("NP1: the named pair with the keys accepted, setting {on}");
    let (net, cont, _) = run_tree(&mut named, steps);
    println!("NP3: named pair every step net interface flux {net:.3e} (1e-10), continuity {cont:.3e} (1e-9)");
    let mut gen = sim_of(&rt(KEYS));
    run_tree(&mut gen, steps);
    let (fk, fg) = (fields(&named), fields(&gen));
    let mut np2 = true;
    for (i, name) in ["ux", "uy", "uz", "p", "flux"].iter().enumerate() {
        assert_eq!(fk[i].len(), fg[i].len());
        let d = fk[i]
            .iter()
            .zip(&fg[i])
            .map(|(x, y)| (x - y).abs())
            .fold(0.0f64, f64::max);
        let s = fg[i].iter().map(|x| x.abs()).fold(0.0f64, f64::max);
        let r = if s > 0.0 { d / s } else { d };
        println!("NP2: {name} relative difference {r:.3e} (1e-12)");
        np2 &= r <= 1e-12;
    }
    let mut flux_only = sim_of(&rt_named(&file, FLUX_ONLY));
    run_tree(&mut flux_only, steps);
    let differ = fields(&flux_only)[0]
        .iter()
        .zip(&fk[0])
        .any(|(x, y)| x.to_bits() != y.to_bits());
    println!("NP4: named flux-only against named RT+, some ux bit differs {differ}");
    let _ = std::fs::remove_dir_all(&dir);
    assert!(on, "NP1");
    assert!(np2, "NP2");
    assert!(net <= 1e-10 && cont <= 1e-9, "NP3");
    assert!(differ, "NP4");
}
