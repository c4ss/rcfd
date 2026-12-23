//! F-1327 (ADR 1398): cases whose motion turns a rotor sector backwards. M3: the same motion as an expression and as a solved
//! rotor. A1: a sector with `sector_as_annulus = true` against the full annulus. N1: a named pair, and k-omega SST. K1: the check
//! and the run agree. K2, K3, T1: a motion that gets too fast late in the run is a warning. Limits as registered in ADR 1398 before this file existed; every number is printed before its assertion.

use rcfd_api::case::Case;
use rcfd_api::rules::check_case;
use rcfd_api::sim::Simulation;
use rcfd_api::validate_case::{validate, Input};
use rcfd_core::vec3::{self, Vec3};
use rcfd_fv::FvGeometry;
use rcfd_io::native_mesh::{write_file, NativeMesh};
use rcfd_mesh::gen::{annulus_3d_sector, Grading};
use rcfd_mesh::{Mesh, PatchKind};
use std::f64::consts::TAU;
use std::path::{Path, PathBuf};

fn met(id: &str, ok: bool, what: String) -> bool {
    println!("{id}: {what} -> {}", if ok { "met" } else { "MISSED" });
    ok
}

/// NaN counts as infinite.
fn worst(m: &mut f64, x: f64) {
    *m = if x.is_nan() { f64::INFINITY } else { m.max(x) };
}

// ---------------------------------------------------------------- the case files

const BDF2: &str = "time_scheme = \"bdf2\"\nalgorithm = \"pimple\"\nn_outer = 3\n";
const EULER: &str = "time_scheme = \"euler\"\nalgorithm = \"pimple\"\nn_outer = 3\n";

/// The mesh of the sector of 60 degrees, or of the annulus of six of them.
fn mesh(sector: bool) -> String {
    let (generator, n) = if sector {
        ("annulus_3d_sector_cylindrical_interface\"\nsector_angle = 60.0", 1)
    } else {
        ("annulus_3d_cylindrical_interface\"", 6)
    };
    format!(
        "[mesh]\ngenerator = \"{generator}\nnx = {}\nnx_right = {}\nny = 8\nny_right = 8\nnz = 1\nnz_right = 1\nr_in = 1.0\nr_interface = 1.5\nr_out = 2.0\nlz = 0.1\n",
        24 * n,
        20 * n
    )
}

/// The flow between a turning wall and a wall at rest, with six waves around (the start of ADR 1357).
fn start() -> String {
    let q = "((R^2 - 1) * (4 - R^2))";
    let ur = format!("(0.09 * {q}^2 / R * cos(6 * T))");
    let ut = format!("(2 * (4 / (3 * R) - R / 3) - 0.06 * {q} * R * (5 - 2 * R^2) * sin(6 * T))");
    let sub = |e: String| {
        e.replace('R', "sqrt((x / 1 [m])^2 + (y / 1 [m])^2)")
            .replace('T', "atan2(y / 1 [m], x / 1 [m])")
    };
    format!(
        "velocity_expression_x = \"{}\"\nvelocity_expression_y = \"{}\"\n",
        sub(format!("1 [m/s] * ({ur} * cos(T) - {ut} * sin(T))")),
        sub(format!("1 [m/s] * ({ur} * sin(T) + {ut} * cos(T))"))
    )
}

/// The flow, the walls and the solver; `more` in `[solver]`.
fn flow(more: &str, dt: f64, end: f64, model: &str) -> String {
    let wall = |n: &str, v: &str| format!("[boundaries.{n}]\nvelocity = \"{v}\"\n");
    format!(
        "[physics]\nnu = 0.01\n[initial]\n{}{model}{}{}{}{}[solver]\n{more}convection = \"central\"\nnon_orthogonal_correctors = 2\ncomponent_diagonal = \"corrected\"\nmomentum_rel_tol = 1e-13\npressure_rel_tol = 1e-13\npressure_abs_tol = 1e-16\nmomentum_max_iter = 5000\npressure_max_iter = 5000\ndt = {dt:?}\nend_time = {end:?}\n",
        start(),
        wall("inner", "fixed"),
        wall("outer", "fixed"),
        wall("zmin", "symmetry"),
        wall("zmax", "symmetry"),
    )
}

/// `[mesh.sliding]` with the lines `keys` and `[motions.rotor]` with the lines `how`.
fn moved(keys: &str, how: &str) -> String {
    format!(
        "[mesh.sliding]\nmotion = \"rotor\"\n{keys}[motions.rotor]\nregion = \"rotor\"\naxis = [0.0, 0.0, 1.0]\n{how}"
    )
}

fn by_angle(expression: &str) -> String {
    format!("kind = \"prescribed\"\nangle_expression = \"{expression}\"\n")
}

/// A rotor too heavy for the fluid, at `speed` with the constant `acceleration`.
fn heavy(speed: f64, acceleration: f64) -> String {
    let torque = acceleration * 1e12;
    format!("kind = \"solved\"\ninertia = 1e12\ninitial = {{ angular_velocity = {speed:?} }}\n[connectors.drive]\ntype = \"constant\"\na = \"rotor.rotation\"\nvalue = {torque:?}\n")
}

fn build(text: &str, dir: &Path) -> Simulation {
    let case = Case::parse_toml_in(text, dir).unwrap_or_else(|d| panic!("{d:#?}\n{text}"));
    Simulation::new(&case).unwrap_or_else(|d| panic!("{d:#?}\n{text}"))
}

/// The images after each of the `steps` steps.
fn march(s: &mut Simulation, steps: usize) -> Vec<i64> {
    let mut out = Vec::new();
    for _ in 0..steps {
        s.step();
        assert!(s.failure().is_none(), "{:?}", s.failure());
        out.push(s.monitors.last("sliding_image").unwrap() as i64);
    }
    out
}

fn span(images: &[i64]) -> [i64; 2] {
    [*images.iter().min().unwrap(), *images.iter().max().unwrap()]
}

// ---------------------------------------------------------------- M3

#[test]
fn m3_a_reversal_as_an_expression_and_as_a_solved_motion() {
    let expression = "(3.4 * t / 1 [s]) - 2.5 * (t / 1 [s])^2";
    let run = |how: &str| {
        let more = format!("{EULER}periodic_partner = \"implicit\"\n");
        let text = mesh(true) + &moved("rotor_walls = \"rest\"\n", how) + &flow(&more, 0.02, 10.0, "");
        let mut s = build(&text, Path::new("."));
        let images = march(&mut s, 100);
        (s.velocity().values.clone(), images)
    };
    let (a, ia) = run(&by_angle(expression));
    let (b, ib) = run(&heavy(3.4, -5.0));
    assert_eq!(ia, ib, "M3: the images");
    assert_eq!(span(&ia), [-3, 1], "M3: over image changes in both directions");
    let (mut d, mut top) = (0.0, 0.0);
    for (u, v) in a.iter().zip(&b) {
        worst(&mut d, vec3::norm(vec3::sub(*u, *v)));
        worst(&mut top, vec3::norm(*u));
    }
    assert!(met("M3", d / top <= 1e-8, format!("velocity {:.2e} (1e-8)", d / top)));
}

// ---------------------------------------------------------------- A1

fn turned(x: Vec3, a: f64) -> Vec3 {
    let (s, c) = a.sin_cos();
    [c * x[0] - s * x[1], s * x[0] + c * x[1], x[2]]
}

/// The largest difference in velocity between the sector `a` and its six images on the annulus `b`, whose cells match.
fn gap(a: &Simulation, b: &Simulation) -> f64 {
    let geom = |s: &Simulation| -> std::sync::Arc<FvGeometry> { s.pimple_solver().unwrap().geom.clone() };
    let (ga, gb) = (geom(a), geom(b));
    let (ua, ub) = (&a.velocity().values, &b.velocity().values);
    let cb = gb.mesh.cell_centres();
    let mut most = 0.0;
    for (c, x) in ga.mesh.cell_centres().iter().enumerate() {
        for i in 0..6 {
            let angle = i as f64 * TAU / 6.0;
            let y = turned(*x, angle);
            let far = |d: usize| vec3::norm(vec3::sub(cb[d], y));
            let d = (0..cb.len()).min_by(|p, q| far(*p).total_cmp(&far(*q))).unwrap();
            assert!(far(d) <= 1e-9, "A1: the cells do not match");
            worst(&mut most, vec3::norm(vec3::sub(turned(ua[c], angle), ub[d])));
        }
    }
    most
}

#[test]
fn a1_the_sector_that_turns_backwards_is_the_annulus() {
    let runs = [
        ("Euler, backwards", EULER, by_angle("-2 * t / 1 [s]"), 2.0, [-1, 0]),
        (
            "Euler, back and forth",
            EULER,
            by_angle("-1.15 * sin(3.5 * t / 1 [s])"),
            4.025,
            [-1, 0],
        ),
        // BDF2 is not available with an expression: the same kind of motion solved
        ("BDF2, back and forth", BDF2, heavy(-5.0, 11.0), 5.0, [-1, 0]),
    ];
    let mut ok = true;
    for (what, scheme, how, speed, images) in &runs {
        let sector = {
            let more = format!("{scheme}periodic_partner = \"implicit\"\n");
            mesh(true) + &moved("sector_as_annulus = true\n", how) + &flow(&more, 0.01, 10.0, "")
        };
        let annulus = mesh(false) + &moved("", how) + &flow(scheme, 0.01, 10.0, "");
        let (mut a, mut b) = (build(&sector, Path::new(".")), build(&annulus, Path::new(".")));
        let (mut d, mut seen) = (0.0, Vec::new());
        for _ in 0..60 {
            seen.extend(march(&mut a, 1));
            b.step();
            assert!(b.failure().is_none(), "{:?}", b.failure());
            worst(&mut d, gap(&a, &b) / speed);
        }
        assert_eq!(span(&seen), *images, "{what}: the images");
        ok &= met(
            "A1",
            d <= 1e-8,
            format!("{what}: velocity {d:.2e} (1e-8), images {images:?}, last {}", seen[59]),
        );
    }
    assert!(ok);
}

// ---------------------------------------------------------------- N1

/// The generator's two blocks in one file, not joined, with the rotor's cells as the zone `rotor`.
fn two_blocks(path: &Path) {
    let angle = 60.0_f64.to_radians();
    let a = annulus_3d_sector(24, 8, 1, 1.0, 1.5, 0.1, angle, Grading::Uniform).unwrap();
    let b = annulus_3d_sector(20, 8, 1, 1.5, 2.0, 0.1, angle, Grading::Uniform).unwrap();
    let blocks = [(&a, 0, 0), (&b, a.n_points(), a.n_cells())];
    let points = a.points().iter().chain(b.points()).copied().collect();
    let (mut faces, mut owner, mut neighbour) = (Vec::new(), Vec::new(), Vec::new());
    for (m, dp, dc) in blocks {
        for f in 0..m.n_internal_faces() {
            faces.push(m.face_points(f).iter().map(|q| q + dp).collect::<Vec<usize>>());
            owner.push(m.owner()[f] + dc);
            neighbour.push(m.neighbour()[f] + dc);
        }
    }
    let mut patches = Vec::new();
    for (name, of) in [
        ("inner", ["inner", ""]),
        ("rotor_side", ["outer", ""]),
        ("stator_side", ["", "inner"]),
        ("outer", ["", "outer"]),
        ("zmin", ["zmin"; 2]),
        ("zmax", ["zmax"; 2]),
        ("theta_min", ["theta_min"; 2]),
        ("theta_max", ["theta_max"; 2]),
    ] {
        let before = faces.len();
        for ((m, dp, dc), p) in blocks.into_iter().zip(of).filter(|x| !x.1.is_empty()) {
            for f in m.patch(p).unwrap().faces() {
                faces.push(m.face_points(f).iter().map(|q| q + dp).collect());
                owner.push(m.owner()[f] + dc);
            }
        }
        let kind = if name.starts_with("theta") {
            PatchKind::Generic
        } else {
            PatchKind::Wall
        };
        patches.push((name.to_string(), kind, faces.len() - before));
    }
    let mut m = Mesh::from_face_lists(points, faces, owner, neighbour, patches).unwrap();
    m.add_cell_zone("rotor", (0..a.n_cells()).collect()).unwrap();
    let file = NativeMesh {
        mesh: Some(m),
        ..Default::default()
    };
    write_file(path, &file).unwrap();
}

/// The named pair `stage` of the file's two blocks.
fn named(keys: &str, how: &str) -> String {
    format!(
        "[mesh]\nsource = \"file\"\nfile = \"blocks.rcfdmesh\"\n[mesh.periodic_pairs.seam]\na = \"theta_min\"\nb = \"theta_max\"\ntype = \"rotational\"\norigin = [0.0, 0.0, 0.0]\naxis = [0.0, 0.0, 1.0]\nangle = 60.0\n[mesh.interfaces.stage]\nrotor_zone = \"rotor\"\nrotor_patch = \"rotor_side\"\nstator_patch = \"stator_side\"\norigin = [0.0, 0.0, 0.0]\naxis = [0.0, 0.0, 1.0]\n{}",
        moved(&format!("interface = \"stage\"\n{keys}"), how)
    )
}

fn folder(tag: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!("rcfd_f1327_{}_{tag}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    two_blocks(&d.join("blocks.rcfdmesh"));
    d
}

#[test]
fn n1_a_named_pair_and_a_turbulent_run_turn_backwards() {
    let dir = folder("n1");
    let how = by_angle("-2 [rad/s] * t");
    let after = |text: String, steps: usize| {
        let mut s = build(&text, &dir);
        let images = march(&mut s, steps);
        let bits: Vec<u64> = s
            .velocity()
            .values
            .iter()
            .flatten()
            .chain(s.flux())
            .map(|x| x.to_bits())
            .collect();
        (bits, images)
    };
    let rest = flow(EULER, 0.02, 10.0, "");
    let (a, ia) = after(mesh(true) + &moved("", &how) + &rest, 60);
    let (b, ib) = after(named("", &how) + &rest, 60);
    assert_eq!(span(&ia), [-2, 0]);
    let differing = a.iter().zip(&b).filter(|(x, y)| x != y).count();
    let mut ok = met(
        "N1",
        a.len() == b.len() && differing == 0 && ia == ib,
        format!("named pair and generator: {differing} of {} values differ (0)", a.len()),
    );
    let sst =
        "[turbulence]\nmodel = \"k_omega_sst\"\nk_initial = 0.01\nomega_initial = 5.0\nwall_omega = \"automatic\"\n";
    let (c, ic) = after(mesh(true) + &moved("", &how) + &flow(EULER, 0.02, 10.0, sst), 60);
    let finite = c.iter().all(|x| f64::from_bits(*x).is_finite());
    ok &= met(
        "N1",
        finite && ic == ia,
        format!("k-omega SST: 60 steps, finite: {finite}"),
    );
    let _ = std::fs::remove_dir_all(&dir);
    assert!(ok);
}

// ---------------------------------------------------------------- K1

/// The paths of the errors of the check.
fn check(text: &str, dir: &Path) -> Vec<String> {
    let input = Input {
        text,
        is_json: false,
        solid: false,
        base_dir: dir,
        root: dir,
        confine: &|_: &str, _: &str| -> Result<(), String> { Ok(()) },
    };
    let found = validate(&input).diagnostics;
    let errors = found.iter().filter(|x| x["severity"] == "error");
    errors
        .map(|x| x["path"].as_str().unwrap_or_default().to_string())
        .collect()
}

/// How the run ends: refused at a path before its first step, stopped, or done; and the steps it was asked for.
fn end_of(text: &str, dir: &Path) -> (String, usize) {
    let made = Case::parse_toml_in(text, dir).and_then(|c| Simulation::new(&c));
    match made {
        Err(d) => (format!("refused at {}", d.first().map_or("", |x| &x.path)), 0),
        Ok(mut s) => {
            let mut steps = 0;
            while !s.is_done() && s.failure().is_none() {
                s.step();
                steps += 1;
            }
            let end = s.failure().map_or("done".into(), |e| format!("stopped: {e}"));
            (end, steps)
        }
    }
}

#[test]
fn k1_the_check_and_the_run_agree() {
    let dir = folder("k1");
    let rest = flow(EULER, 0.02, 0.1, "");
    let by_motion = |how: &str| mesh(true) + &moved("", how) + &rest;
    let speed = |v: &str| format!("kind = \"prescribed\"\nangular_velocity = {v}\n");
    let light = |v: &str| format!("kind = \"solved\"\ninertia = 0.1\ninitial = {{ angular_velocity = {v} }}\n");
    let key = |v: &str| mesh(true) + &format!("[mesh.sliding]\nangular_velocity = {v}\n") + &rest;
    let planar = |v: &str| {
        format!("[mesh]\ngenerator = \"box_2d\"\nnx = 20\nny = 16\nlx = 1.0\nly = 1.0\nperiodic_x = true\n[mesh.sliding]\n[mesh.sliding.planar]\nslide_velocity = {v}\n[physics]\nnu = 0.01\n[boundaries.ymin]\nvelocity = \"fixed\"\n[boundaries.ymax]\nvelocity = \"fixed\"\n[solver]\nalgorithm = \"piso\"\ndt = 0.02\nend_time = 0.1\n")
    };
    let (angle, constant) = ("motions.rotor.angle_expression", "motions.rotor.angular_velocity");
    let rows: Vec<(&str, String, &str)> = vec![
        ("an expression backwards", by_motion(&by_angle("-2 [rad/s] * t")), ""),
        ("backwards by rounding", by_motion(&by_angle("-5e-162 * t / 1 [s]")), ""),
        (
            "one pitch a step backwards",
            by_motion(&by_angle("-52 [rad/s] * t")),
            "",
        ),
        ("solved, from -1e-6 rad/s", by_motion(&light("-1e-6")), ""),
        ("solved, from -3 rad/s", by_motion(&light("-3.0")), ""),
        (
            "solved and implicit, from -3 rad/s",
            by_motion(&(light("-3.0") + "coupling = { scheme = \"implicit\" }\n")),
            "",
        ),
        (
            "the named pair backwards",
            named("", &by_angle("-2 [rad/s] * t")) + &rest,
            "",
        ),
        (
            "two pitches a step backwards",
            by_motion(&by_angle("-120 [rad/s] * t")),
            angle,
        ),
        (
            "two pitches a step forwards",
            by_motion(&by_angle("120 [rad/s] * t")),
            angle,
        ),
        (
            "a jump late in the run",
            by_motion(&by_angle("-60 * max(0, t / 1 [s] - 0.05)")),
            "",
        ),
        (
            "a larger jump late in the run",
            by_motion(&by_angle("-200 * max(0, t / 1 [s] - 0.05)")),
            "later motions.rotor.angle_expression",
        ),
        (
            "an angle that is not finite",
            by_motion(&by_angle("sqrt(0.05 - t / 1 [s])")),
            "later motions.rotor.angle_expression",
        ),
        (
            "a constant speed, 1.5 pitches a step",
            by_motion(&speed("78.5")),
            "later motions.rotor.angular_velocity",
        ),
        (
            "the key, 1.5 pitches a step",
            key("78.5"),
            "later mesh.sliding.angular_velocity",
        ),
        (
            "the planar slider, 1.5 periods a step",
            planar("75.0"),
            "later mesh.sliding.planar.slide_velocity",
        ),
        (
            "the named pair, two pitches a step",
            named("", &by_angle("-120 [rad/s] * t")) + &rest,
            angle,
        ),
        (
            "a constant speed, two pitches a step",
            by_motion(&speed("120.0")),
            constant,
        ),
        ("a constant negative speed", by_motion(&speed("-2.0")), constant),
        (
            "the key, two pitches a step",
            key("120.0"),
            "mesh.sliding.angular_velocity",
        ),
        (
            "the key, a negative speed",
            key("-2.0"),
            "mesh.sliding.angular_velocity",
        ),
        ("the planar slider", planar("1.0"), ""),
        (
            "forwards to 1e-13 below a pitch",
            by_motion(&by_angle("min(t / 0.04 [s], 1) * (pi / 3 - 1e-13)")),
            "",
        ),
        (
            "backwards to 1e-13 below a pitch",
            by_motion(&by_angle("-min(t / 0.04 [s], 1) * (pi / 3 - 1e-13)")),
            "",
        ),
        (
            "the planar slider to 1e-13 below a period",
            planar("9.999999999999"),
            "",
        ),
        (
            "the planar slider, two periods a step",
            planar("120.0"),
            "mesh.sliding.planar.slide_velocity",
        ),
        (
            "the planar slider backwards",
            planar("-1.0"),
            "mesh.sliding.planar.slide_velocity",
        ),
    ];
    let mut ok = true;
    for (what, text, path) in rows {
        let (found, (end, steps)) = (check(&text, &dir), end_of(&text, &dir));
        let good = if let Some(key) = path.strip_prefix("later ") {
            // K4 (amendment 7): no error, a warning, and a run that stops at the step that the warning names
            let warned = late(&text);
            println!("K4: {what}: {warned:?}");
            let named = |m: &str| number_after(m, "at step ") as usize;
            found.is_empty()
                && end.starts_with("stopped: ")
                && steps > 1
                && matches!(&warned[..], [[at, m]] if at == key && named(m) == steps)
        } else if path.is_empty() {
            found.is_empty() && end == "done"
        } else {
            found.iter().any(|x| x == path) && end == format!("refused at {path}")
        };
        ok &= met("K1", good, format!("{what}: check {found:?}, run {end}"));
    }
    let _ = std::fs::remove_dir_all(&dir);
    assert!(ok);
}

// ---------------------------------------------------------------- K2, K3, T1 (ADR 1398 amendment 5)

/// The paths and messages of the warnings `SV307` of a case that has no error.
fn late(text: &str) -> Vec<[String; 2]> {
    let case = Case::parse_toml(text).unwrap_or_else(|d| panic!("{d:#?}\n{text}"));
    let found = check_case(&case, None).into_iter().filter(|d| d.id == "SV307");
    found.map(|d| [d.path, d.message]).collect()
}

/// The number that follows `before` in `text`.
fn number_after(text: &str, before: &str) -> f64 {
    let rest = text
        .split_once(before)
        .unwrap_or_else(|| panic!("no '{before}' in: {text}"))
        .1;
    let word = rest.split([' ', ',', ':']).next().unwrap();
    word.trim_end_matches('.')
        .parse()
        .unwrap_or_else(|_| panic!("'{word}' in: {text}"))
}

#[test]
fn k2_a_motion_that_gets_too_fast_late_is_named_before_the_run() {
    let text = |dt: f64, end: f64| {
        let how = by_angle("-2000 * max(0, t / 1 [s] - 1.0005)");
        mesh(true) + &moved("", &how) + &flow(EULER, dt, end, "")
    };
    let found = late(&text(1e-3, 1.2));
    println!("K2: {found:?}");
    let [path, message] = &found[0];
    let (step, t) = (
        number_after(message, "at step ") as usize,
        number_after(message, "at t = "),
    );
    let (end, dt) = (
        number_after(message, "solver.end_time to "),
        number_after(message, "solver.dt to "),
    );
    let mut s = build(&text(1e-3, 1.2), Path::new("."));
    let mut steps = 0;
    while !s.is_done() && s.failure().is_none() {
        s.step();
        steps += 1;
    }
    let said = s.failure().unwrap_or("done").to_string();
    println!("K2: the run ends at its step {steps}: {said}");
    let mut ok = met(
        "K2",
        found.len() == 1 && path == "motions.rotor.angle_expression",
        format!("{} warning at {path}", found.len()),
    );
    ok &= met(
        "K2",
        step == steps && step > 1000 && said.contains(&format!("{t}")),
        format!("step {step} and t = {t} named"),
    );
    ok &= met(
        "K2",
        late(&text(1e-3, end)).is_empty(),
        format!("no warning with end_time = {end}"),
    );
    ok &= met(
        "K2",
        late(&text(dt, 1.2)).is_empty(),
        format!("no warning with dt = {dt}"),
    );
    assert!(ok);
}

#[test]
fn k3_who_is_warned() {
    let text = |e: &str, dt: f64, end: f64| mesh(true) + &moved("", &by_angle(e)) + &flow(EULER, dt, end, "");
    let smooth = "0.2 - 5 * max(0, 0.2 - t / 1 [s])^2 + 5 * max(0, t / 1 [s] - 0.4)^2";
    let found = late(&text(smooth, 0.005, 1000.0));
    println!("K3: {found:?}");
    let one = found.len() == 1
        && found[0][0] == "motions.rotor.angle_expression"
        && number_after(&found[0][1], "at step ") > 1000.0;
    let mut ok = met("K3", one, "the case of the two tests".into());
    for e in [
        "-2 [rad/s] * t",
        "2 [rad/s] * t",
        "-5e-162 * t / 1 [s]",
        "-52 [rad/s] * t",
    ] {
        ok &= met(
            "K3",
            late(&text(e, 0.02, 0.1)).is_empty(),
            format!("no warning for {e}"),
        );
    }
    assert!(ok);
}

#[test]
fn t1_the_look_ahead_is_quick() {
    let text = |how: &str, end: f64| mesh(true) + &moved("", how) + &flow(EULER, 0.005, end, "");
    let least = |f: &dyn Fn()| {
        let time = |_| {
            let t = std::time::Instant::now();
            f();
            t.elapsed().as_secs_f64()
        };
        (0..5).map(time).fold(f64::INFINITY, f64::min)
    };
    let wave = by_angle("2 * sin(3 * t / 1 [s]) + 0.1 * exp(-t / 1 [s])");
    let constant = "kind = \"prescribed\"\nangular_velocity = 1.0\n".to_string();
    let mut ok = true;
    for (what, how) in [("an expression", wave), ("a constant speed", constant)] {
        let (long, short) = (text(&how, 1e6), text(&how, 0.005));
        let parse = |x: &str| least(&|| drop(Case::parse_toml(x).unwrap()));
        let errors = parse(&long) - parse(&short);
        let (a, b) = (Case::parse_toml(&long).unwrap(), Case::parse_toml(&short).unwrap());
        let warnings = least(&|| drop(check_case(&a, None))) - least(&|| drop(check_case(&b, None)));
        ok &= met(
            "T1",
            errors.max(warnings) <= 0.1,
            format!("{what}: errors {errors:.4} s, warnings {warnings:.4} s (0.1)"),
        );
    }
    assert!(ok);
}
