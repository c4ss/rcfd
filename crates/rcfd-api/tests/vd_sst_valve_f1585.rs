//! F-1585 (ADR 1774, amendments 2 and 3): k-omega SST in a gas on a moving mesh, from a case file. Rows V1 to V4 (a round valve that
//! opens slowly, against the same valve held still), O1 (a flat valve that opens, shuts and opens again) and R1 (what stays
//! refused). Limits as registered; every test prints its numbers before its assertion. No measured valve is compared (V5).

use rcfd_api::case::{Case, Diagnostic};
use rcfd_api::sim::Simulation;
use rcfd_core::vec3::{self, Vec3};
use rcfd_mesh::mesh::BoundarySpec;
use rcfd_mesh::{Mesh, PatchKind};
use std::collections::HashMap;
use std::f64::consts::PI;
use std::path::{Path, PathBuf};

const GAMMA: f64 = 1.4;
const GAS: f64 = 287.0;
const CP: f64 = GAMMA * GAS / (GAMMA - 1.0);
const P_IN: f64 = 102_500.0;
const P_OUT: f64 = 100_000.0;
const T_IN: f64 = 300.0;

struct Folder(PathBuf);

impl Folder {
    fn new(name: &str) -> Folder {
        let dir = std::env::temp_dir().join(format!("rcfd_f1585_{name}_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        Folder(dir)
    }

    fn write(&self, file: &str, mesh: Mesh) {
        let native = rcfd_io::native_mesh::NativeMesh {
            mesh: Some(mesh),
            ..Default::default()
        };
        rcfd_io::native_mesh::write_file(self.0.join(file), &native).unwrap();
    }
}

impl Drop for Folder {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn start(text: &str, dir: &Path) -> Result<Simulation, Vec<Diagnostic>> {
    Simulation::new(&Case::parse_toml_in(text, dir)?)
}

fn step(sim: &mut Simulation) {
    sim.step();
    assert_eq!(sim.failure(), None);
}

fn report(sim: &Simulation, name: &str) -> f64 {
    let (_, value) = sim.report_values().into_iter().find(|(n, _)| n == name).unwrap();
    value.unwrap().value
}

/// Cells between the lines `at`, `n` in each part, each the factor `grow` larger than the one before.
fn lines(at: &[f64], parts: &[(usize, f64)]) -> Vec<f64> {
    let mut out = vec![at[0]];
    for (w, &(n, grow)) in at.windows(2).zip(parts) {
        let sizes: Vec<f64> = (0..n).map(|i| grow.powi(i as i32)).collect();
        let (whole, mut done) = (sizes.iter().sum::<f64>(), 0.0);
        for s in &sizes {
            done += s;
            out.push(w[0] + (w[1] - w[0]) * done / whole);
        }
        *out.last_mut().unwrap() = w[1];
    }
    out
}

/// A mesh of the cells between the lines `x`, `y` and `z` that `solid(i, j)` leaves; `place` puts its points. `outside` names the
/// patch of a face towards a cell `(i, j)` that is not there, `ends` the patches at both ends of `z`.
fn block_mesh(
    [x, y, z]: [&[f64]; 3],
    outside: impl Fn(f64, f64) -> Option<&'static str>,
    ends: [(&'static str, PatchKind); 2],
    names: &[&'static str],
    place: impl Fn(Vec3) -> Vec3,
) -> Mesh {
    let mid = |v: &[f64], i: isize| match i {
        i if i < 0 => v[0] - 1.0,
        i if i as usize + 1 >= v.len() => v[v.len() - 1] + 1.0,
        i => 0.5 * (v[i as usize] + v[i as usize + 1]),
    };
    let mut faces: Vec<Vec<Vec<usize>>> = vec![Vec::new(); names.len()];
    let mut sides: [Vec<Vec<usize>>; 2] = [Vec::new(), Vec::new()];
    // points at the same place are one point (the axis of a round mesh)
    let (mut points, mut ids): (Vec<Vec3>, HashMap<[i64; 3], usize>) = Default::default();
    let mut id = |p: Vec3| {
        let key = p.map(|v| (v * 1e10).round() as i64);
        *ids.entry(key).or_insert_with(|| {
            points.push(p);
            points.len() - 1
        })
    };
    let mut cells = Vec::new();
    for k in 0..z.len() - 1 {
        for j in 0..y.len() as isize - 1 {
            for i in 0..x.len() as isize - 1 {
                if outside(mid(x, i), mid(y, j)).is_some() {
                    continue;
                }
                let corners = [(0, 0), (1, 0), (1, 1), (0, 1)];
                let [front, back] =
                    [0, 1].map(|e| corners.map(|(a, b)| id(place([x[i as usize + a], y[j as usize + b], z[k + e]]))));
                let clean = |mut f: Vec<usize>| {
                    f.dedup();
                    if f.len() > 1 && f.first() == f.last() {
                        f.pop();
                    }
                    f
                };
                let mut cell = vec![clean(front.to_vec()), clean(back.to_vec())];
                for (e, last) in [(0, k == 0), (1, k + 2 == z.len())] {
                    if last {
                        sides[e].push(cell[e].clone());
                    }
                }
                for (e, (a, b)) in [(0, -1), (1, 0), (0, 1), (-1, 0)].into_iter().enumerate() {
                    let m = (e + 1) % 4;
                    let face = clean(vec![front[e], front[m], back[m], back[e]]);
                    if face.len() < 3 {
                        continue;
                    }
                    if let Some(p) = outside(mid(x, i + a), mid(y, j + b)) {
                        faces[names.iter().position(|n| *n == p).unwrap()].push(face.clone());
                    }
                    cell.push(face);
                }
                cells.push(cell);
            }
        }
    }
    let kind = |n: &str| match n {
        "plate" | "seat" | "body" | "disc" => PatchKind::Wall,
        _ => PatchKind::Generic,
    };
    let mut patches: Vec<BoundarySpec> = names
        .iter()
        .zip(faces)
        .map(|(n, faces)| BoundarySpec {
            name: n.to_string(),
            kind: kind(n),
            faces,
        })
        .collect();
    for ((name, kind), faces) in ends.into_iter().zip(sides) {
        patches.push(BoundarySpec {
            name: name.into(),
            kind,
            faces,
        });
    }
    Mesh::from_cell_faces(points, &cells, &patches).unwrap()
}

const LIMITED: &str = "convection = \"linear_upwind\"\nlinear_upwind_limiter = \"barth_jespersen\"\n";
const UPWIND: &str = "convection = \"upwind\"\n";

/// The text of a case of gas through a valve; `patches` are the boundaries besides.
fn case_text(
    scheme: &str,
    [dt, end]: [f64; 2],
    [k, omega]: [f64; 2],
    [inlet, outlet]: [&str; 2],
    patches: &str,
    more: &str,
) -> String {
    format!(
        r#"
[mesh]
source = "file"
file = "first.rcfdmesh"
[fluid]
density = "ideal_gas"
mode = "compressible"
gas_constant = {GAS}
gamma = {GAMMA}
viscosity = 1.8e-5
prandtl = 0.71
reference_pressure = {P_OUT}
inner_iterations = 100
inner_tolerance = 1e-8
[energy]
enabled = true
relax = 1.0
[turbulence]
model = "k_omega_sst"
k_initial = {k}
omega_initial = {omega}
[initial]
temperature = {T_IN}
pressure = {P_OUT}
[boundaries.{inlet}]
inlet = "stagnation"
total_pressure_value = {P_IN}
temperature_value = {T_IN}
turbulence_spec = "values"
k_value = {k}
omega_value = {omega}
[boundaries.{outlet}]
velocity = "zero_gradient"
pressure = "fixed"
pressure_value = {P_OUT}
{patches}[solver]
algorithm = "pimple"
time_scheme = "euler"
{scheme}dt = {dt}
end_time = {end}
alpha_u = 0.9
alpha_p = 1.0
momentum_rel_tol = 1e-6
pressure_rel_tol = 1e-6
pressure_max_iter = 5000
[dynamic_mesh]
enabled = true
deformation = "smoothing"
{more}
[reports.mass]
type = "volume_integral"
field = "rho"
[reports.flow_in]
type = "mass_flow"
patch = "{inlet}"
[reports.flow_out]
type = "mass_flow"
patch = "{outlet}"
"#
    )
}

fn walls(names: &[&str]) -> String {
    let wall = |n: &&str| format!("[boundaries.{n}]\nvelocity = \"fixed\"\n");
    names.iter().map(wall).collect()
}

fn planes(names: &[&str]) -> String {
    let plane = |n: &&str| format!("[boundaries.{n}]\nvelocity = \"symmetry\"\n");
    names.iter().map(plane).collect()
}

/// Change of the mass over a step less what came in and went out, over the mass. The reports give the flow out of the volume.
struct MassBalance {
    mass: f64,
    last: f64,
    worst: f64,
}

impl MassBalance {
    fn new(sim: &Simulation) -> Self {
        MassBalance {
            mass: report(sim, "mass"),
            last: 0.0,
            worst: 0.0,
        }
    }

    fn step(&mut self, sim: &Simulation, dt: f64) {
        let mass = report(sim, "mass");
        let out = report(sim, "flow_in") + report(sim, "flow_out");
        let off = ((mass - self.mass + dt * out) / mass).abs();
        self.last = off;
        self.worst = if off.is_nan() {
            f64::INFINITY
        } else {
            self.worst.max(off)
        };
        self.mass = mass;
    }
}

// ---- V1 to V4 -----------------------------------------------------------------------------------------------------------

const PORT: f64 = 0.012;
const FIRST: f64 = 0.003;
const FLOW_K: f64 = 6.0;
const FLOW_OMEGA: f64 = 1.5e4;

/// A quarter of the round valve at the lift `lift`: a port of radius 12 mm and length 20 mm opens into a chamber of 35 mm radius and
/// 40 mm depth; a disc of 15 mm radius, 3 mm thick, stands below, without a stem. `x` is the radius, `y` the height above
/// the edge of the port. `fine` divides the cells.
fn round_valve(lift: f64, fine: f64) -> Mesh {
    let (rim, chamber, thick, depth, length) = (0.015, 0.035, 0.003, 0.040, 0.020);
    let n = |k: usize| (k as f64 * fine).round() as usize;
    let even = |k: usize| (n(k), 1.0);
    let grown = |k: usize, g: f64| (n(k), g.powf(1.0 / fine));
    let r = lines(
        &[0.0, 0.003, PORT, rim, chamber],
        &[even(4), even(16), even(7), grown(16, 1.12)],
    );
    let y = lines(
        &[-depth, -lift - thick, -lift, 0.0, length],
        &[grown(20, 1.0 / 1.08), even(5), even(14), grown(16, 1.08)],
    );
    let turn = lines(&[0.0, PI / 2.0], &[even(12)]);
    let outside = |r: f64, y: f64| {
        if y > length {
            Some("inlet")
        } else if y < -depth {
            Some("outlet")
        } else if r < 0.0 {
            Some("axis")
        } else if (y > 0.0 && r > PORT) || r > chamber {
            Some("body")
        } else if y < -lift && y > -lift - thick && r < rim {
            Some("disc")
        } else {
            None
        }
    };
    block_mesh(
        [&r, &y, &turn],
        outside,
        [("side_a", PatchKind::Generic), ("side_b", PatchKind::Generic)],
        &["inlet", "outlet", "body", "disc"],
        |[r, y, t]| {
            // the planes are met exactly
            let (s, c) = if t == 0.0 {
                (0.0, 1.0)
            } else if t == PI / 2.0 {
                (1.0, 0.0)
            } else {
                t.sin_cos()
            };
            [r * c, r * s, y]
        },
    )
}

/// Discharge coefficient on the curtain area and on the area of the port, for a quarter that passes `flow` (kg/s).
fn discharge(flow: f64, lift: f64) -> [f64; 2] {
    let x = P_OUT / P_IN;
    let g = P_IN / (GAS * T_IN).sqrt()
        * (2.0 * GAMMA / (GAMMA - 1.0) * (x.powf(2.0 / GAMMA) - x.powf((GAMMA + 1.0) / GAMMA))).sqrt();
    [2.0 * PI * PORT * lift, PI * PORT * PORT].map(|a| flow / (0.25 * a * g))
}

struct Valve {
    /// `(time, lift, flow in)` of every step.
    history: Vec<[f64; 3]>,
    /// Of the cells beside the walls: smallest, mean and largest y+, and the parts of the area below 30 and above 300.
    y_plus: [f64; 5],
    mass_off: f64,
}

/// Lift between two meshes of the round valve: further, a cell beside the edge of the port folds.
const LIFT_STEP: f64 = 6e-4;

/// Writes the meshes on the way of the disc, `way(t)` (m, only downwards) beyond `first` up to the time `end`, and gives the
/// tables of the case that name them.
fn meshes_on_the_way(dir: &Folder, first: f64, way: &dyn Fn(f64) -> f64, end: f64) -> String {
    let mut tables = String::new();
    for i in 1.. {
        let lift = LIFT_STEP * i as f64;
        if lift > way(end) - 0.2 * LIFT_STEP {
            return tables;
        }
        let (mut a, mut b) = (0.0, end);
        for _ in 0..200 {
            let m = 0.5 * (a + b);
            if way(m) < lift {
                a = m;
            } else {
                b = m;
            }
        }
        dir.write(&format!("m{i}.rcfdmesh"), round_valve(first + way(b), 1.0));
        tables += &format!("[dynamic_mesh.meshes.m{i}]\nfile = \"m{i}.rcfdmesh\"\ntime = {b:?}\n");
    }
    tables
}

/// The motion of the disc and the later meshes.
fn motion(text: &str, meshes: &str) -> String {
    format!(
        "[dynamic_mesh.smoothing]\nmethod = \"laplacian\"\n[dynamic_mesh.wall_motions.disc]\npatches = [\"disc\"]\ndisplacement_expression_z = \"-({text})\"\n{meshes}"
    )
}

/// Runs the valve; `closing` (m, positive downwards beyond the lift of the mesh file) as an expression of the case and as a function.
fn run_valve(
    name: &str,
    scheme: &str,
    mesh: Mesh,
    first: f64,
    way: Option<(String, &dyn Fn(f64) -> f64)>,
    end: f64,
) -> Valve {
    let dir = Folder::new(name);
    let cells = mesh.n_cells();
    dir.write("first.rcfdmesh", mesh);
    let (text, lift): (String, &dyn Fn(f64) -> f64) = match &way {
        Some((text, f)) => (text.clone(), f),
        None => ("0 [m]".into(), &|_| 0.0),
    };
    let meshes = if way.is_some() {
        meshes_on_the_way(&dir, first, lift, end)
    } else {
        String::new()
    };
    let more = motion(&text, &meshes);
    let patches = walls(&["body", "disc"]) + &planes(&["side_a", "side_b"]);
    let text = case_text(
        scheme,
        [1e-4, end],
        [FLOW_K, FLOW_OMEGA],
        ["inlet", "outlet"],
        &patches,
        &more,
    );
    // a valve that starts at its full lift gets the pressure over 5 ms: the finer mesh does not bear it at once
    let ramp = "total_pressure_expression = \"100000 [Pa] + 2500 [Pa] * min(t / 5e-3 [s], 1)\"";
    let text = if way.is_none() {
        text.replace(&format!("total_pressure_value = {P_IN}"), ramp)
    } else {
        text
    };
    let var = |n: &str, d: &str| std::env::var(n).unwrap_or(d.into());
    let text = if std::env::var("V_KEEP").is_ok() { text.replace("[energy]", "convective_diagonal = \"kept\"\n[energy]") } else { text };
    let text = text
        .replace("inner_tolerance = 1e-8", &format!("inner_tolerance = {}", var("V_IN", "1e-8")))
        .replace("pressure_rel_tol = 1e-6", &format!("pressure_rel_tol = {}", var("V_P", "1e-6")))
        .replace("inner_iterations = 100", &format!("inner_iterations = {}", var("V_MAX", "100")));
    let mut sim = start(&text, &dir.0).unwrap_or_else(|e| panic!("{name}: {e:?}"));
    let mut balance = MassBalance::new(&sim);
    let (mut history, mut time, mut passes) = (Vec::new(), 0.0, 0.0);
    while !sim.is_done() {
        step(&mut sim);
        passes += sim.monitors.get("inner_iterations").unwrap().y.last().unwrap();
        balance.step(&sim, sim.time() - time);
        time = sim.time();
        history.push([time, first + lift(time), -report(&sim, "flow_in")]);
        if std::env::var("V_SAY").is_ok() {
            println!("V2STEP {} passes {} off {:.2e}", history.len(), sim.monitors.get("inner_iterations").unwrap().y.last().unwrap(), balance.last);
        }
        if history.len() % 25 == 0 {
            let [t, l, q] = history[history.len() - 1];
            println!(
                "{name}: t {t:.4} s, lift {:.3} mm, flow {q:.5e} kg/s, Cd {:.4?}, {:.0} passes per step, mass {:.1e}",
                1e3 * l,
                discharge(q, l),
                passes / 25.0,
                balance.worst
            );
            passes = 0.0;
        }
    }
    let y = sim.field("y_plus").unwrap();
    let g = &sim.geom;
    let faces = ["body", "disc"]
        .into_iter()
        .flat_map(|p| g.mesh.patch(p).unwrap().faces());
    let of: Vec<(f64, f64)> = faces
        .map(|f| (y[g.mesh.owner()[f]], vec3::norm(g.mesh.face_area_vectors()[f])))
        .collect();
    let area: f64 = of.iter().map(|w| w.1).sum();
    let part = |test: &dyn Fn(f64) -> f64| of.iter().map(|w| test(w.0) * w.1).sum::<f64>() / area;
    let y_plus = [
        of.iter().map(|w| w.0).fold(f64::MAX, f64::min),
        part(&|y| y),
        of.iter().map(|w| w.0).fold(0.0, f64::max),
        part(&|y| f64::from(u8::from(y < 30.0))),
        part(&|y| f64::from(u8::from(y > 300.0))),
    ];
    println!(
        "{name}: {cells} cells; V2 mass balance {:.1e} (limit 1e-10); V4 y+ {:.0} to {:.0}, mean {:.0}, below 30 on {:.1} % of the wall, above 300 on {:.1} % (limit 5)",
        balance.worst,
        y_plus[0],
        y_plus[2],
        y_plus[1],
        100.0 * y_plus[3],
        100.0 * y_plus[4]
    );
    Valve {
        history,
        y_plus,
        mass_off: balance.worst,
    }
}

/// Mean flow of the last 10 ms, and by how much of it the flow still changes there.
fn at_rest(v: &Valve) -> (f64, f64) {
    let end = v.history.last().unwrap()[0];
    let last: Vec<f64> = v.history.iter().filter(|h| h[0] > end - 0.01).map(|h| h[2]).collect();
    let mean = last.iter().sum::<f64>() / last.len() as f64;
    let (lo, hi) = last
        .iter()
        .fold((f64::MAX, f64::MIN), |(a, b), &q| (a.min(q), b.max(q)));
    (mean, (hi - lo) / mean)
}

const LIFTS: [f64; 3] = [0.004, 0.006, 0.008];

/// The runs take hours. With `F1585_RESULTS` set to a folder, `runs_by_name` stores what a run gives there, and the tests that
/// judge read it in place of running again.
fn stored(name: &str) -> Option<PathBuf> {
    let dir = PathBuf::from(std::env::var_os("F1585_RESULTS")?);
    Some(dir.join(format!("{name}.txt")))
}

fn store(name: &str, v: &Valve) {
    let row = |r: &[f64]| r.iter().map(|x| format!("{x:?}")).collect::<Vec<_>>().join(" ");
    let mut text = row(&v.y_plus) + "\n" + &row(&[v.mass_off]) + "\n";
    for h in &v.history {
        text += &(row(h) + "\n");
    }
    std::fs::write(stored(name).expect("F1585_RESULTS is not set"), text).unwrap();
}

fn load(name: &str) -> Option<Valve> {
    let file = stored(name).filter(|f| f.exists())?;
    println!("{name}: read from {}", file.display());
    let text = std::fs::read_to_string(file).unwrap();
    let mut rows = text
        .lines()
        .map(|l| l.split(' ').map(|x| x.parse().unwrap()).collect::<Vec<f64>>());
    Some(Valve {
        y_plus: rows.next().unwrap().try_into().unwrap(),
        mass_off: rows.next().unwrap()[0],
        history: rows.map(|h| h.try_into().unwrap()).collect(),
    })
}

/// The stored run `name`, or the run itself: `opening_<scheme>`, `held_<mm>_<scheme>` or `mesh_<mm>_<fine>`.
fn valve(name: &str) -> Valve {
    if let Some(v) = load(name) {
        return v;
    }
    let parts: Vec<&str> = name.split('_').collect();
    let scheme = |s: &str| match s {
        "limited" => LIMITED,
        "upwind" => UPWIND,
        _ => panic!("no run {name}"),
    };
    match parts[..] {
        ["opening", s] => opening(name, scheme(s)),
        ["held", mm, s] => held(name, scheme(s), 1e-3 * mm.parse::<f64>().unwrap()),
        ["mesh", mm, fine] => {
            let lift = 1e-3 * mm.parse::<f64>().unwrap();
            run_valve(
                name,
                LIMITED,
                round_valve(lift, fine.parse().unwrap()),
                lift,
                None,
                0.025,
            )
        }
        _ => panic!("no run {name}"),
    }
}

/// Runs those named in `F1585_RUNS` (with commas between) side by side and stores them.
#[test]
#[ignore = "a helper of the long runs, see `stored`"]
fn runs_by_name() {
    let names = std::env::var("F1585_RUNS").expect("F1585_RUNS is not set");
    std::thread::scope(|s| {
        for name in names.split(',') {
            s.spawn(move || store(name, &valve(name)));
        }
    });
}

/// Held still: the disc goes from 3 mm to `lift` in 5 ms and stays for 40 ms.
fn held(name: &str, scheme: &str, lift: f64) -> Valve {
    let way = lift - FIRST;
    let text = format!("0.5 * {way} [m] * (1 - cos({} [1/s] * min(t, 5e-3 [s])))", PI / 5e-3);
    let f = move |t: f64| 0.5 * way * (1.0 - (PI * t.min(5e-3) / 5e-3).cos());
    run_valve(name, scheme, round_valve(FIRST, 1.0), FIRST, Some((text, &f)), 0.045)
}

/// The valve that opens: 30 ms at 3 mm, then 3 to 9 mm in 80 ms.
fn opening(name: &str, scheme: &str) -> Valve {
    let text = format!("3e-3 [m] * (1 - cos({} [1/s] * max(t - 0.03 [s], 0 [s])))", PI / 0.08);
    let f = |t: f64| 3e-3 * (1.0 - (PI * (t - 0.03).max(0.0) / 0.08).cos());
    run_valve(name, scheme, round_valve(FIRST, 1.0), FIRST, Some((text, &f)), 0.11)
}

/// V1, V2 and V4: the worst of the flow, the mass, how much the flow at rest still changes, and the part of the wall above y+ 300.
fn opening_against_rest(scheme: &str) -> [f64; 4] {
    let (opening, still) = std::thread::scope(|s| {
        let still = LIFTS.map(|l| s.spawn(move || valve(&format!("held_{:.0}_{scheme}", 1e3 * l))));
        (valve(&format!("opening_{scheme}")), still.map(|h| h.join().unwrap()))
    });
    let (mut worst, mut mass, mut steady, mut high) = (0.0_f64, opening.mass_off, 0.0_f64, opening.y_plus[4]);
    for (lift, still) in LIFTS.into_iter().zip(&still) {
        let i = opening.history.iter().position(|h| h[1] >= lift).unwrap();
        let ([_, a, p], [_, b, q]) = (opening.history[i - 1], opening.history[i]);
        let flow = p + (q - p) * (lift - a) / (b - a);
        let (rest, change) = at_rest(still);
        let off = (flow / rest - 1.0).abs();
        println!(
            "V1 lift {:.0} mm: opening {flow:.5e}, at rest {rest:.5e} kg/s (still changing by {:.2} %, limit 0.5); off by {:.2} % (limit 3); Cd on the curtain and on the port {:.4?}",
            1e3 * lift,
            100.0 * change,
            100.0 * off,
            discharge(rest, lift)
        );
        worst = if off.is_nan() { f64::INFINITY } else { worst.max(off) };
        steady = steady.max(change);
        mass = mass.max(still.mass_off);
        high = high.max(still.y_plus[4]);
    }
    println!("V1 worst {worst:.4} (limit 0.03); V2 worst {mass:.1e} (limit 1e-10); V4 worst part above 300: {high:.3} (limit 0.05)");
    [worst, mass, steady, high]
}

#[test]
#[ignore = "heavy: 2450 steps of a round valve, hours in release"]
fn v1_a_valve_that_opens_slowly_passes_the_flow_of_the_valve_at_rest() {
    let [flow, mass, steady, high] = opening_against_rest("limited");
    assert!(steady <= 5e-3, "the valve at rest has no steady flow: {steady}");
    assert!(flow <= 0.03, "{flow}");
    assert!(high <= 0.05, "{high}");
    assert!(mass <= 1e-10, "{mass}");
}

/// The same with first-order convection, reported.
#[test]
#[ignore = "heavy: 2450 steps of a round valve, hours in release"]
fn v1_the_same_with_first_order_convection_reported() {
    let numbers = opening_against_rest("upwind");
    println!("V1 upwind, reported (flow, mass, still changing, above 300): {numbers:?}");
    assert!(numbers.iter().all(|v| v.is_finite()));
}

/// V0: the meshes of the round valve carry the disc from 3 to 9 mm. Without a pressure difference, in large steps with few
/// passes, since only the points matter here.
#[test]
fn v0_the_meshes_of_the_round_valve_carry_the_disc() {
    let dir = Folder::new("follow");
    let mesh = round_valve(FIRST, 1.0);
    let cells = mesh.n_cells();
    dir.write("first.rcfdmesh", mesh);
    let end = 0.06;
    let meshes = meshes_on_the_way(&dir, FIRST, &|t| 6e-3 * t / end, end);
    let more = motion(&format!("6e-3 [m] * t / {end} [s]"), &meshes);
    let patches = walls(&["body", "disc"]) + &planes(&["side_a", "side_b"]);
    let text = case_text(
        UPWIND,
        [1e-3, end],
        [FLOW_K, FLOW_OMEGA],
        ["inlet", "outlet"],
        &patches,
        &more,
    )
    .replace("inner_iterations = 100", "inner_iterations = 3")
    .replace("total_pressure_value = 102500", "total_pressure_value = 100000");
    let mut sim = start(&text, &dir.0).unwrap_or_else(|e| panic!("{e:?}"));
    while !sim.is_done() {
        step(&mut sim);
    }
    let changes = sim.monitors.get("mesh_volume_step").unwrap().y.len();
    let worst = sim
        .monitors
        .get("worst_cell_ratio")
        .unwrap()
        .y
        .iter()
        .cloned()
        .fold(1.0, f64::min);
    println!("V0 {cells} cells, {changes} changes of mesh, worst cell at {worst:.3} of its first size (limit 0.1)");
    assert_eq!(changes, 9);
    assert!(worst >= 0.1, "{worst}");
}

/// V3, reported: Cd at rest on a mesh made at that lift, and on one with cells smaller by 1.5. One lift per run of the test.
fn mesh_error(lift: f64) {
    let cd = [1.0, 1.5].map(|fine| {
        let name = format!("mesh_{:.0}_{fine}", 1e3 * lift);
        let (flow, change) = at_rest(&valve(&name));
        let cd = discharge(flow, lift);
        println!("V3 {name}: Cd {cd:.4?}, still changing by {:.2} %", 100.0 * change);
        cd[0]
    });
    println!(
        "V3 lift {:.0} mm: {:.2} % between the meshes (reported)",
        1e3 * lift,
        100.0 * (cd[1] / cd[0] - 1.0)
    );
    assert!(cd.iter().all(|c| c.is_finite()));
}

#[test]
#[ignore = "heavy: 97000 cells in two runs, hours in release"]
fn v3_mesh_error_of_the_discharge_coefficient_at_4_mm() {
    mesh_error(0.004);
}

#[test]
#[ignore = "heavy: 97000 cells in two runs, hours in release"]
fn v3_mesh_error_of_the_discharge_coefficient_at_6_mm() {
    mesh_error(0.006);
}

#[test]
#[ignore = "heavy: 97000 cells in two runs, hours in release"]
fn v3_mesh_error_of_the_discharge_coefficient_at_8_mm() {
    mesh_error(0.008);
}

// ---- O1 -----------------------------------------------------------------------------------------------------------------

/// The flat valve in units of 10 mm: smallest gap, lift, height of the seat, depth; one stroke and the time shut (s).
const UNIT: f64 = 0.01;
const GAP: f64 = 0.04;
const LIFT: f64 = 0.4;
const SEAT: f64 = 1.2;
const DEPTH: f64 = 0.1;
const STROKE: f64 = 0.012;
const SHUT: f64 = 0.003;

fn flat_gap(t: f64) -> f64 {
    let part = |t: f64| (PI * t / STROKE).sin().powi(2);
    GAP + LIFT * (part(t.min(STROKE)) + part((t - STROKE - SHUT).max(0.0)))
}

/// Two chambers with a plate over a seat; with `shut` the gap is filled, half of it by the plate and half by the seat.
fn flat_valve(gap: f64, shut: bool, x: [usize; 4], y: [usize; 5]) -> Mesh {
    let roof = SEAT + gap;
    let even = |n: usize| (n, 1.0);
    let x = lines(&[0.0, 1.0, 1.5, 2.0, 3.0], &x.map(even));
    let y = lines(&[0.0, 1.0, SEAT, roof, roof + 0.2, 3.0], &y.map(even));
    let within = |v: f64, a: f64, b: f64| a < v && v < b;
    let outside = |x: f64, y: f64| {
        if y < 0.0 {
            Some("bottom")
        } else if y > 3.0 {
            Some("top")
        } else if !within(x, 0.0, 3.0) {
            Some("side")
        } else if x > 1.0 && within(y, 1.0, SEAT) {
            Some("seat")
        } else if x < 1.5 && within(y, roof, roof + 0.2) {
            Some("plate")
        } else if shut && within(x, 1.0, 1.5) && within(y, SEAT, roof) {
            Some(if x < 1.25 { "plate" } else { "seat" })
        } else {
            None
        }
    };
    block_mesh(
        [&x, &y, &[0.0, DEPTH]],
        outside,
        [("front", PatchKind::Empty), ("back", PatchKind::Empty)],
        &["bottom", "top", "side", "plate", "seat"],
        |p| p.map(|v| v * UNIT),
    )
}

/// The times of change: name, time, 1 for the one that shuts and 2 for the one that opens.
fn plan() -> Vec<(String, f64, u8)> {
    let gaps = [0.05, 0.07, 0.12, 0.22, 0.34];
    let rise = |g: f64| STROKE / PI * ((g - GAP) / LIFT).sqrt().asin();
    let mut out = Vec::new();
    for (from, up, down) in [(0.0, 'a', 'b'), (STROKE + SHUT, 'c', 'd')] {
        if from > 0.0 {
            out.push(("shut".to_string(), STROKE, 1));
            out.push(("again".to_string(), from, 2));
        }
        out.extend((gaps.iter().enumerate()).map(|(i, &g)| (format!("{up}{i}"), from + rise(g), 0)));
        out.extend((gaps.iter().rev().enumerate()).map(|(i, &g)| (format!("{down}{i}"), from + STROKE - rise(g), 0)));
    }
    out
}

/// Runs the flat valve: largest mass error of a step, energy that is not accounted for over the work of the plate.
fn flat_valve_run(name: &str, scheme: &str) -> [f64; 2] {
    let dir = Folder::new(name);
    let few = ([10, 6, 5, 8], [8, 3, 4, 3, 14]);
    let many = ([9, 7, 5, 8], [8, 3, 8, 3, 12]);
    dir.write("first.rcfdmesh", flat_valve(GAP, false, few.0, few.1));
    let mut more = format!(
        "[dynamic_mesh.wall_motions.plate]\npatches = [\"plate\"]\ndisplacement_expression_y = \"{} [m] * (sin({w} [1/s] * min(t, {STROKE} [s]))^2 + sin({w} [1/s] * max(t - {from} [s], 0 [s]))^2)\"\n",
        LIFT * UNIT,
        w = PI / STROKE,
        from = STROKE + SHUT,
    );
    for (mesh, time, kind) in plan() {
        let (x, y) = if mesh != "again" && mesh.starts_with(['a', 'c']) {
            many
        } else {
            few
        };
        dir.write(&format!("{mesh}.rcfdmesh"), flat_valve(flat_gap(time), kind == 1, x, y));
        more += &format!("[dynamic_mesh.meshes.{mesh}]\nfile = \"{mesh}.rcfdmesh\"\ntime = {time:?}\n");
        if kind > 0 {
            let word = if kind == 1 { "closes" } else { "opens" };
            let volume = 0.5 * GAP * DEPTH * UNIT.powi(3);
            more += &format!("{word} = [\"plate\", \"seat\"]\ngap_volume = {volume:?}\n");
        }
    }
    let end = 2.0 * STROKE + SHUT;
    let patches = walls(&["plate", "seat"]) + &planes(&["side"]);
    let text = case_text(scheme, [2e-5, end], [1.0, 5000.0], ["bottom", "top"], &patches, &more);
    let mut sim = start(&text, &dir.0).unwrap_or_else(|e| panic!("{name}: {e:?}"));

    let inside = |sim: &Simulation| {
        let (rho, t) = (sim.field("rho").unwrap(), sim.field("T").unwrap());
        let u = &sim.velocity().values;
        let vol = sim.geom.mesh.cell_volumes();
        (0..vol.len())
            .map(|c| vol[c] * rho[c] * (CP / GAMMA * t[c] + 0.5 * vec3::dot(u[c], u[c])))
            .sum::<f64>()
    };
    let (mut balance, mut energy) = (MassBalance::new(&sim), inside(&sim));
    let (mut time, mut left, mut work, mut stuck) = (0.0, 0.0, 0.0, 0);
    while !sim.is_done() {
        step(&mut sim);
        let dt = sim.time() - time;
        balance.step(&sim, dt);
        let g = &sim.geom;
        let [rho, t, p, nut] = ["rho", "T", "p_abs", "nut"].map(|n| sim.field(n).unwrap());
        let (u, phi) = (&sim.velocity().values, sim.flux());
        let faces = |n: &str| g.mesh.patch(n).unwrap().faces();
        let total = |c: usize| CP * t[c] + 0.5 * vec3::dot(u[c], u[c]);
        let mut out = 0.0;
        for f in faces("bottom").chain(faces("top")) {
            let (c, i) = (g.mesh.owner()[f], f - g.n_internal);
            let inlet = faces("bottom").contains(&f);
            out += phi[f] * if inlet && phi[f] < 0.0 { CP * T_IN } else { total(c) };
            if inlet {
                // heat conducted through the inlet, whose temperature is 300 K less that of the speed
                let gamma = CP * (1.8e-5 / 0.71 + rho[c] * nut[c] / 0.9);
                let wall = T_IN - 0.5 * vec3::dot(u[c], u[c]) / CP;
                out += gamma * (t[c] - wall) / g.dn[i] * vec3::norm(g.mesh.face_area_vectors()[f]);
            }
        }
        let rise = UNIT * (flat_gap(sim.time()) - flat_gap(time));
        let push: f64 = faces("plate")
            .map(|f| p[g.mesh.owner()[f]] * g.mesh.face_area_vectors()[f][1])
            .sum();
        let now = inside(&sim);
        left += now - energy + dt * out + push * rise;
        work += (push * rise).abs();
        energy = now;
        time = sim.time();
        stuck += usize::from(*sim.monitors.get("inner_iterations").unwrap().y.last().unwrap() >= 100.0);
        // in two spaces from the time it shuts until it opens
        let spaces = *sim.monitors.get("mesh_spaces").unwrap().y.last().unwrap();
        let shut = time > STROKE + 1e-9 && time < STROKE + SHUT + 1e-9;
        assert_eq!(spaces, if shut { 2.0 } else { 1.0 }, "{name}: O1c at {time}");
    }
    let off = [balance.worst, (left / work).abs()];
    println!(
        "O1 {name}: mass {:.1e} (limit 1e-10), energy {:.2e} J of {work:.2e} J of work, {:.2} % (limit 1); {stuck} steps ended at 100 passes",
        off[0],
        left,
        100.0 * off[1]
    );
    off
}

#[test]
#[cfg_attr(debug_assertions, ignore = "heavy: 1358 steps, run in release")]
fn o1_a_flat_valve_opens_shuts_and_opens_again() {
    let [mass, energy] = flat_valve_run("upwind", UPWIND);
    assert!(mass <= 1e-10, "{mass}");
    assert!(energy <= 0.01, "{energy}");
}

/// O1d, reported.
#[test]
#[cfg_attr(debug_assertions, ignore = "heavy: 1358 steps, run in release")]
fn o1_the_same_with_the_limiter_reported() {
    let off = flat_valve_run("limited", LIMITED);
    assert!(off.iter().all(|v| v.is_finite()));
}

// ---- R1 -----------------------------------------------------------------------------------------------------------------

/// Every other model on a moving mesh with a gas, and turbulence with a species, are refused at their key.
#[test]
fn r1_other_models_and_species_stay_refused() {
    let dir = Folder::new("refused");
    dir.write("first.rcfdmesh", flat_valve(GAP, false, [4, 3, 3, 3], [4, 2, 3, 2, 4]));
    let patches = walls(&["plate", "seat"]) + &planes(&["side"]);
    let more =
        "[dynamic_mesh.wall_motions.plate]\npatches = [\"plate\"]\ndisplacement_expression_y = \"0.01 [m/s] * t\"\n";
    let good = case_text(UPWIND, [2e-5, 1e-3], [1.0, 5000.0], ["bottom", "top"], &patches, more);
    if let Err(e) = start(&good, &dir.0) {
        panic!("the case that the others are made from is refused: {e:?}");
    }
    let mut missed = Vec::new();
    let mut refused = |what: &str, text: &str, key: &str| {
        let e = start(text, &dir.0).err().unwrap_or_default();
        let hit = e.iter().find(|d| d.path == key);
        println!("R1 {what}: {:?}", hit.map(|d| &d.message));
        if hit.is_none() {
            missed.push(format!("{what}: {e:?}"));
        }
    };
    for model in [
        "k_epsilon",
        "spalart_allmaras",
        "smagorinsky",
        "wale",
        "mixing_length",
        "rsm",
        "plugin",
        "k_omega_wilcox",
    ] {
        refused(model, &good.replace("k_omega_sst", model), "turbulence.model");
    }
    let species = format!("{good}[scalars.c]\ndiffusivity = 1e-5\ninitial = 0.5\n");
    refused("a species", &species, "scalars");
    assert!(missed.is_empty(), "{missed:#?}");
}

/// Run only: the mass balance of the first 5 ms, the disc on its way from 3 to 8 mm or still at 8 mm.
#[test]
fn v2_trial() {
    let scheme = if std::env::var("V_UP").is_ok() { UPWIND } else { LIMITED };
    let v = if std::env::var("V_STILL").is_ok() {
        run_valve("v2_still", scheme, round_valve(8e-3, 1.0), 8e-3, None, 0.005)
    } else {
        let f = |t: f64| 2.5e-3 * (1.0 - (PI * t / 5e-3).cos());
        let text = format!("2.5e-3 [m] * (1 - cos({} [1/s] * t))", PI / 5e-3);
        run_valve("v2_moving", scheme, round_valve(FIRST, 1.0), FIRST, Some((text, &f)), 0.005)
    };
    println!("V2TRIAL worst {:.2e}", v.mass_off);
}
