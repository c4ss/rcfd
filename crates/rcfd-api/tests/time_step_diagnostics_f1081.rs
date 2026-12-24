//! F-1081, ADR 1480: the time-step diagnostics TS of `validate_case`. F1 each code on its seeds with the step that meets the
//! limit, F2 the seeds 5 % below and above that step, F3 the clean neighbours; A1 to A3 the estimate of the fluid's inertia
//! against closed forms and ADR 1274's bound; G1, G2 what a run does on both sides of TS104; M1 the solid case's mode; S1 the
//! shipped cases. Each test prints its rows with `met` or `MISSED` before its one assertion. The case texts are templates, so
//! `rules_w19c` does not read them.

use rcfd_api::case::Case;
use rcfd_api::sim::Simulation;
use rcfd_api::solid_case::{run_solid_case_any, CaseRun};
use rcfd_api::validate_case::{validate, Input};
use rcfd_io::native_mesh::{write_file, NativeMesh};
use rcfd_mesh::gen::{annulus_3d, Grading};
use serde_json::Value;
use std::f64::consts::{PI, TAU};
use std::path::{Path, PathBuf};

/// ADR 1274's annulus (R1 = 1, R2 = 2, L = 0.1, rho = nu = 1), its mesh, sliding table and solver keys left open.
const TURNING: &str = r#"[mesh]
@MESH@
nz = 1
nz_right = 1
r_in = 1.0
r_interface = 1.5
r_out = 2.0
lz = 0.1

[mesh.sliding]
@SLIDING@

[physics]
nu = 1.0

@INITIAL@[boundaries.inner]
velocity = "fixed"

[boundaries.outer]
velocity = "fixed"

[boundaries.zmin]
velocity = "symmetry"

[boundaries.zmax]
velocity = "symmetry"

[solver]
convection = "central"
component_diagonal = "corrected"
end_time = 10.0
dt = @DT@
@SOLVER@
"#;

/// A channel of 1 x 0.2, one cell of 0.05 deep, whose side `xmin` is moved by the motion `piston`.
const CHANNEL: &str = r#"[mesh]
generator = "box_2d"
nx = 20
ny = 2
lx = 1.0
ly = 0.2

[physics]
nu = 0.01

[boundaries.xmin]
velocity = "fixed"

[boundaries.xmax]
velocity = "zero_gradient"
pressure = "fixed"

[boundaries.ymin]
velocity = "symmetry"

[boundaries.ymax]
velocity = "symmetry"

[solver]
algorithm = "piso"
convection = "central"
dt = @DT@
end_time = 10.0

[dynamic_mesh]
enabled = true
moving_patches = ["xmin"]
fixed_patches = ["xmax"]
deformation = "smoothing"
region_motion = "piston"
"#;

/// The annulus of the mesh file `ring.rcfdmesh`, whose inner wall is moved by the motion `rotor`.
const RING: &str = r#"[mesh]
source = "file"
file = "ring.rcfdmesh"

[physics]
nu = 1e-3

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
dt = @DT@
end_time = 10.0

[dynamic_mesh]
enabled = true
moving_patches = ["inner"]
fixed_patches = ["outer"]
deformation = "smoothing"
region_motion = "rotor"
"#;

/// The Couette field of the inner wall at 1 rad/s, `(-1/3 + (4/3)/r^2) (-y, x)`, from which ADR 1274's runs start.
const COUETTE: &str = r#"[initial]
velocity_expression_x = "-(-0.3333333333333333 [1/s] + 1.3333333333333333 [m^2/s] / (x^2 + y^2)) * y"
velocity_expression_y = "(-0.3333333333333333 [1/s] + 1.3333333333333333 [m^2/s] / (x^2 + y^2)) * x"

"#;

const PISO: &str = "algorithm = \"piso\"";
const ANNULUS: &str = "generator = \"annulus_3d_cylindrical_interface\"\nnx = 48\nnx_right = 40\nny = 4\nny_right = 4";
/// ADR 1274's mesh, whose wall cells resolve the layer that a step of 0.005 moves.
const FINE: &str = "generator = \"annulus_3d_cylindrical_interface\"\nnx = 144\nnx_right = 120\nny = 16\nny_right = 8";

fn turning_on(mesh: &str, sliding: &str, solver: &str, tables: &str) -> String {
    let t = TURNING.replace("@MESH@", mesh).replace("@SLIDING@", sliding);
    t.replace("@SOLVER@", solver) + tables
}

/// ADR 1274's annulus turned by the motion `rotor`.
fn fine(tables: &str) -> String {
    turning_on(FINE, "motion = \"rotor\"", PISO, tables)
}

/// The annulus turned by the motion `rotor`.
fn turning(tables: &str) -> String {
    turning_on(ANNULUS, "motion = \"rotor\"", PISO, tables)
}

/// `[motions.rotor]`, a solved rotation about z, with `more` lines.
fn rotor(inertia: f64, more: &str) -> String {
    format!("\n[motions.rotor]\nregion = \"rotor\"\nkind = \"solved\"\naxis = [0.0, 0.0, 1.0]\ninertia = {inertia:?}\n{more}\n")
}

fn piston(mass: f64, more: &str) -> String {
    format!("\n[motions.piston]\nkind = \"solved\"\ndofs = [\"translation\"]\naxis = [1.0, 0.0, 0.0]\ninertia = {mass:?}\n{more}\n")
}

fn starts(speed: f64) -> String {
    format!("initial = {{ angular_velocity = {speed:?} }}")
}

/// `[connectors.<name>]` of `kind` on the rotation of the rotor.
fn on(name: &str, kind: &str, more: &str) -> String {
    format!("\n[connectors.{name}]\ntype = \"{kind}\"\na = \"rotor.rotation\"\n{more}\n")
}

const TABLE: &str = "against = \"speed\"\npoints = [[0.0, 100.0], [50.0, 0.0]]";

fn folder(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("rcfd-f1081-{name}-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let ring = annulus_3d(96, 40, 1, 1.0, 2.0, 0.1, 0.0, Grading::Uniform).unwrap();
    let native = NativeMesh {
        mesh: Some(ring),
        ..Default::default()
    };
    write_file(dir.join("ring.rcfdmesh"), &native).unwrap();
    std::fs::write(dir.join("bar.toml"), bar("modal")).unwrap();
    dir
}

/// A heavy bar clamped at one end, a static or a modal case.
fn bar(analysis: &str) -> String {
    format!(
        "[mesh]\nelement = \"hex8\"\norigin = [0.5, 0.0, 0.0]\nlengths = [0.5, 0.1, 0.08]\ndivisions = [8, 2, 2]\n\n\
         [materials.steel]\nyoungs_modulus = 2.1e11\npoisson_ratio = 0.3\ndensity = 7.85e5\n\n\
         [constraints.c]\nset = \"xmin\"\ncomponents = [\"x\", \"y\", \"z\"]\n\n[analysis]\ntype = \"{analysis}\"\n"
    )
}

fn dt(text: &str, dt: f64) -> String {
    text.replace("@INITIAL@", "").replace("@DT@", &format!("{dt:?}"))
}

fn diagnostics(dir: &Path, text: &str) -> Vec<Value> {
    let input = Input {
        text,
        is_json: false,
        solid: false,
        base_dir: dir,
        root: dir,
        confine: &|_, _| Ok(()),
    };
    validate(&input).diagnostics
}

/// The TS diagnostics and the errors.
fn ts(dir: &Path, text: &str) -> Vec<Value> {
    let is = |d: &Value| d["severity"] == "error" || d["code"].as_str().is_some_and(|c| c.starts_with("TS"));
    diagnostics(dir, text).into_iter().filter(is).collect()
}

fn codes(d: &[Value]) -> Vec<String> {
    let s = |d: &Value, k: &str| d[k].as_str().unwrap_or_default().to_string();
    d.iter()
        .map(|d| format!("{} at {}", s(d, "code"), s(d, "path")))
        .collect()
}

struct Rows(&'static str, usize, usize);

impl Rows {
    fn row(&mut self, what: &str, met: bool, shown: String) {
        println!("{} {what}: {}: {shown}", self.0, if met { "met" } else { "MISSED" });
        self.1 += usize::from(met);
        self.2 += 1;
    }
    fn end(self, dir: &Path) {
        let _ = std::fs::remove_dir_all(dir);
        println!("{}: {} of {}", self.0, self.1, self.2);
        assert_eq!(self.1, self.2, "{}", self.0);
    }
}

// ---- the seeds ----

/// A seed: its name, the case without its step, the step, the code, its path, the step that meets the limit and the
/// tolerance of that number (`None`: no step does).
type Seed = (
    &'static str,
    String,
    f64,
    &'static str,
    &'static str,
    Option<(f64, f64)>,
);

/// The speed at which the table of `TABLE` balances the friction of the inner wall, by the estimate of ADR 1480.
fn balance() -> f64 {
    let friction = 0.664 * TAU * 0.1;
    let net = |w: f64| 100.0 - 2.0 * w - friction * w.powf(1.5);
    let (mut a, mut b) = (0.0, 50.0);
    for _ in 0..100 {
        let m = 0.5 * (a + b);
        if net(m) > 0.0 {
            a = m;
        } else {
            b = m;
        }
    }
    a
}

/// The step of 5 degrees at `speed`.
fn five(speed: f64) -> f64 {
    5f64.to_radians() / speed
}

/// The step of 20 steps per period at `omega`.
fn twenty(omega: f64) -> f64 {
    TAU / 20.0 / omega
}

fn seeds(dir: &Path) -> Vec<Seed> {
    let at = "solver.dt";
    let spring = |k: f64, more: &str| format!("stiffness = {k:?}\n{more}");
    let motor = "\n[motions.motor]\nkind = \"solved\"\naxis = [0.0, 0.0, 1.0]\ninertia = 1.0\n";
    let spin = "\n[motions.rotor]\nregion = \"rotor\"\nkind = \"prescribed\"\naxis = [0.0, 0.0, 1.0]\nangular_velocity = 20.0\n";
    let ring = "\n[motions.rotor]\nkind = \"solved\"\naxis = [0.0, 0.0, 1.0]\ninertia = 100.0\ninitial = { angular_velocity = 20.0 }\n";
    let linked = "\n[motions.rotor]\nregion = \"rotor\"\nkind = \"solved\"\naxis = [0.0, 0.0, 1.0]\n\n[motions.rotor.inertia_from]\nsolid_case = \"bar.toml\"\nset = \"all\"\n";
    let mode = 1.0 / (20.0 * modal(dir));
    // the friction of 144 chords, their centres at cos(pi/144)
    let s = 288.0 * (PI / 144.0).sin() * (PI / 144.0).cos().powi(2) * 0.1;
    let fast = |n: usize, solver: &str| {
        let mesh =
            format!("generator = \"annulus_3d_cylindrical_interface\"\nnx = {n}\nnx_right = {n}\nny = 4\nny_right = 4");
        turning_on(&mesh, "angular_velocity = 1.0", solver, "")
    };
    vec![
        (
            "the initial speed",
            turning(&rotor(100.0, &starts(20.0))),
            0.005,
            "TS101",
            at,
            Some((five(20.0), 1e-9)),
        ),
        (
            "the bound of a limit",
            turning(&(rotor(100.0, &starts(1.0)) + &on("cut", "limit", "max = 20.0"))),
            0.005,
            "TS101",
            at,
            Some((five(20.0), 1e-9)),
        ),
        (
            "the balance of a table",
            turning(&(rotor(100.0, &starts(1.0)) + &on("drive", "table", TABLE))),
            0.005,
            "TS101",
            at,
            Some((five(balance()), 5e-3)),
        ),
        (
            "a prescribed speed",
            turning(spin),
            0.005,
            "TS101",
            at,
            Some((five(20.0), 1e-9)),
        ),
        (
            "a dynamic mesh",
            format!("{RING}{ring}"),
            0.005,
            "TS101",
            at,
            Some((five(20.0), 1e-9)),
        ),
        (
            "a spring to ground",
            turning(&(rotor(100.0, &starts(1.0)) + &on("shaft", "spring", &spring(6.4e5, "")))),
            0.005,
            "TS102",
            at,
            Some((twenty(80.0), 1e-9)),
        ),
        (
            "a spring between two",
            turning(
                &(rotor(100.0, &starts(1.0))
                    + motor
                    + &on("shaft", "spring", &spring(6400.0, "b = \"motor.rotation\""))),
            ),
            0.005,
            "TS102",
            at,
            Some((twenty((6400.0f64 * 1.01).sqrt()), 1e-9)),
        ),
        (
            "two springs",
            turning(
                &(rotor(100.0, &starts(1.0))
                    + &on("one", "spring", &spring(2.5e5, ""))
                    + &on("two", "spring", &spring(2.5e5, ""))),
            ),
            0.005,
            "TS103",
            at,
            Some((twenty(5000f64.sqrt()), 1e-3)),
        ),
        (
            "the solid case",
            turning(linked),
            0.005,
            "TS103",
            at,
            Some((mode, 1e-6)),
        ),
        (
            "a light rotor",
            fine(&rotor(0.025, &starts(1.0))),
            0.005,
            "TS104",
            "motions.rotor.coupling.scheme",
            Some((2.0 * 0.025 * 0.025 / (s * s), 1e-6)),
        ),
        (
            "a light piston",
            format!("{CHANNEL}{}", piston(0.0025, "")),
            0.005,
            "TS104",
            "dynamic_mesh.region_coupling.scheme",
            None,
        ),
        (
            "piso",
            fast(600, PISO),
            0.07,
            "TS105",
            "solver.n_correctors",
            Some((6.2 * TAU / 600.0, 5e-3)),
        ),
        (
            "three outer iterations",
            fast(720, "algorithm = \"pimple\"\nn_outer = 3"),
            0.075,
            "TS105",
            "solver.n_correctors",
            Some((8.2 * TAU / 720.0, 5e-3)),
        ),
        (
            "two outer iterations",
            fast(600, "algorithm = \"pimple\"\nn_outer = 2"),
            0.06,
            "TS105",
            "solver.n_correctors",
            Some((5.0 * TAU / 600.0, 5e-3)),
        ),
        (
            "twenty outer iterations",
            fast(600, "algorithm = \"pimple\"\nn_outer = 20"),
            0.06,
            "TS105",
            "solver.n_correctors",
            Some((5.0 * TAU / 600.0, 5e-3)),
        ),
    ]
}

#[test]
fn f1_each_code_fires_on_its_seed() {
    let dir = folder("f1");
    let mut rows = Rows("F1", 0, 0);
    for (name, text, step, code, path, limit) in seeds(&dir) {
        let d = ts(&dir, &dt(&text, step));
        let one = codes(&d) == [format!("{code} at {path}")];
        let found = d.first().cloned().unwrap_or_default();
        let near = match limit {
            Some((want, tol)) => found["dt_limit"]
                .as_f64()
                .is_some_and(|x| (x / want - 1.0).abs() <= tol),
            None => found["dt_limit"].is_null(),
        };
        let words = |k: &str| found[k].as_str().is_some_and(|s| !s.is_empty());
        let met = one && near && found["severity"] == "warning" && words("message") && words("suggestion");
        rows.row(
            name,
            met,
            format!(
                "{:?}, dt_limit {} (want {limit:?}): {} | {}",
                codes(&d),
                found["dt_limit"],
                found["message"],
                found["suggestion"]
            ),
        );
    }
    rows.end(&dir);
}

#[test]
fn f2_five_percent_on_either_side_of_the_step() {
    let dir = folder("f2");
    let mut rows = Rows("F2", 0, 0);
    for (name, text, step, code, ..) in seeds(&dir) {
        let first = ts(&dir, &dt(&text, step));
        let Some(limit) = first
            .iter()
            .find(|d| d["code"] == code)
            .and_then(|d| d["dt_limit"].as_f64())
        else {
            continue;
        };
        let has = |x: f64| ts(&dir, &dt(&text, x * limit)).iter().any(|d| d["code"] == code);
        let (below, above) = (has(0.95), has(1.05));
        rows.row(
            name,
            !below && above,
            format!("{code} at 0.95 of {limit:.4e}: {below}, at 1.05: {above}"),
        );
    }
    assert_eq!(rows.2, 14, "the seeds with a step");
    rows.end(&dir);
}

/// The channel without its dynamic mesh, with `pimple`.
fn still_with_pimple() -> String {
    let still = CHANNEL.split("[dynamic_mesh]").next().unwrap();
    still.replace("algorithm = \"piso\"", "algorithm = \"pimple\"\nn_outer = 3")
}

#[test]
fn f3_the_clean_neighbours() {
    let dir = folder("f3");
    let light = |more: &str| rotor(0.025, &format!("{}\n{more}", starts(1.0)));
    let many = "generator = \"annulus_3d_cylindrical_interface\"\nnx = 600\nnx_right = 600\nny = 4\nny_right = 4";
    let fast = |solver: &str| turning_on(many, "angular_velocity = 1.0", solver, "");
    let own = still_with_pimple();
    let frame = "\n[sources.frame]\ntype = \"rotating_frame\"\nmotion = \"spin\"\nzone = \"all\"\n\n[motions.spin]\nkind = \"solved\"\naxis = [0.0, 0.0, 1.0]\ninertia = 1e-6\ninitial = { angular_velocity = 20.0 }\n";
    let still = CHANNEL.split("[dynamic_mesh]").next().unwrap();
    let steady = still
        .replace("algorithm = \"piso\"", "algorithm = \"simple\"")
        .replace("dt = @DT@\nend_time = 10.0\n", "");
    let floor = turning(&rotor(1.0, &starts(1.0))).replace(
        "[boundaries.zmin]\nvelocity = \"symmetry\"",
        "[boundaries.zmin]\nvelocity = \"fixed\"",
    );
    let cases: Vec<(&str, String, f64)> = vec![
        ("a wall of rotor and stator", floor, 0.005),
        ("implicit", fine(&light("coupling = { scheme = \"implicit\" }")), 0.005),
        (
            "strong",
            format!(
                "{CHANNEL}\n[dynamic_mesh.region_coupling]\nscheme = \"strong\"\n{}",
                piston(0.0025, "")
            ),
            0.005,
        ),
        (
            "a motion that nothing names",
            format!(
                "{still}{}\n[connectors.k]\ntype = \"spring\"\na = \"piston.translation\"\nstiffness = 1e9\n",
                piston(1.0, "")
            ),
            0.005,
        ),
        ("a steady case", steady + &piston(1.0, ""), 0.005),
        ("three correctors", fast("algorithm = \"piso\"\nn_correctors = 3"), 0.07),
        (
            "five outer iterations",
            fast("algorithm = \"pimple\"\nn_outer = 5"),
            0.06,
        ),
        ("bdf2", fast("algorithm = \"piso\"\ntime_scheme = \"bdf2\""), 0.07),
        (
            "a Courant number that is held",
            fast("algorithm = \"piso\"\nmax_courant = 0.9"),
            0.07,
        ),
        ("a frame", format!("{own}{frame}"), 0.005),
    ];
    let mut rows = Rows("F3", 0, 0);
    for (name, text, step) in cases {
        let all = diagnostics(&dir, &dt(&text, step));
        let ts: Vec<Value> = all
            .iter()
            .filter(|d| d["code"].as_str().is_some_and(|c| c.starts_with("TS")))
            .cloned()
            .collect();
        let errors: Vec<&Value> = all.iter().filter(|d| d["severity"] == "error").collect();
        // the frame has no wall that turns (VC120 or none); every other case must load, or its silence says nothing
        rows.row(
            name,
            ts.is_empty() && errors.is_empty(),
            format!("{:?}; errors {errors:?}", codes(&ts)),
        );
    }
    rows.end(&dir);
}

// ---- the estimate of the fluid's inertia ----

/// The TS104 of a case that must have one.
fn ts104(dir: &Path, text: &str) -> Value {
    let d = ts(dir, text);
    d.iter()
        .find(|d| d["code"] == "TS104")
        .cloned()
        .unwrap_or_else(|| panic!("no TS104: {d:?}"))
}

#[test]
fn a_the_inertia_of_the_fluid() {
    let dir = folder("a");
    let mut rows = Rows("A", 0, 0);
    let column = ts104(&dir, &dt(&format!("{CHANNEL}{}", piston(0.0025, "")), 0.005))["added_inertia"]
        .as_f64()
        .unwrap();
    // rho L A
    let want = 0.01;
    rows.row(
        "A1 the column",
        (column / want - 1.0).abs() <= 0.02,
        format!("{column:.8} against {want}"),
    );

    let sideways =
        "\n[motions.rotor]\nkind = \"solved\"\ndofs = [\"translation\"]\naxis = [1.0, 0.0, 0.0]\ninertia = 0.001\n";
    let moved = ts104(&dir, &dt(&format!("{RING}{sideways}"), 0.005))["added_inertia"]
        .as_f64()
        .unwrap();
    let want = PI * 0.1 * (4.0 + 1.0) / (4.0 - 1.0);
    rows.row(
        "A2 the cylinder",
        (moved / want - 1.0).abs() <= 0.05,
        format!("{moved:.6} against {want:.6}"),
    );

    let light = rotor(0.01, &starts(1.0));
    let whole = ts104(&dir, &dt(&fine(&light), 0.005));
    let sector = "generator = \"annulus_3d_sector_cylindrical_interface\"\nnx = 36\nnx_right = 30\nny = 16\nny_right = 8\nsector_angle = 90.0";
    let part = ts104(
        &dir,
        &dt(&turning_on(sector, "motion = \"rotor\"", PISO, &light), 0.005),
    );
    let of = |v: &Value| v["friction_inertia"].as_f64().unwrap();
    let ratio = of(&whole) / 0.0338 - 1.0;
    rows.row(
        "A3 the bound",
        (-0.2..=0.0).contains(&ratio),
        format!("{:.6} against 0.0338: {ratio:.4}", of(&whole)),
    );
    let same = of(&part) / of(&whole) - 1.0;
    rows.row("A3 the sector", same.abs() <= 1e-6, format!("{same:e}"));
    rows.end(&dir);
}

// ---- what a run does ----

/// The largest speed of the one motion within 40 steps over its start speed (infinite where the run stops before).
fn growth(dir: &Path, text: &str, start: f64) -> f64 {
    let c = Case::parse_toml_in(text, dir).unwrap_or_else(|d| panic!("{d:?}"));
    let mut s = Simulation::new(&c).unwrap_or_else(|d| panic!("{d:?}"));
    let n = s.run(40);
    let speeds = &s.motion_histories()[0].speed;
    let largest = speeds.iter().fold(
        0.0f64,
        |m, x| if x.is_finite() { m.max(x.abs()) } else { f64::INFINITY },
    );
    println!("  {n} steps, largest speed {largest:e}, {:?}", s.failure());
    largest / start
}

#[test]
fn g_the_runs_on_both_sides_of_the_bound() {
    let dir = folder("g");
    let mut rows = Rows("G", 0, 0);
    // ADR 1274's mesh, and one whose wall cells are thicker than the layer of a step
    let on = |mesh: &str, i: f64| {
        turning_on(
            mesh,
            "motion = \"rotor\"",
            &format!("{PISO}\nnon_orthogonal_correctors = 6"),
            &rotor(i, &starts(1.0)),
        )
        .replace("@INITIAL@", COUETTE)
    };
    let coarse = |i: f64| on(ANNULUS, i);
    let cases = [
        ("G3 0.003", dt(&coarse(0.003), 0.001), 1.0, true, 10.0),
        ("G3 0.009", dt(&coarse(0.009), 0.001), 1.0, false, 1.0),
        ("G1 0.025", dt(&on(FINE, 0.025), 0.005), 1.0, true, 10.0),
        ("G1 0.042", dt(&on(FINE, 0.042), 0.005), 1.0, false, 1.0),
        (
            "G2 0.4",
            dt(
                &format!("{CHANNEL}{}", piston(0.4 * 0.01, "initial = { velocity = 0.01 }")),
                0.005,
            ),
            0.01,
            true,
            10.0,
        ),
        (
            "G2 0.7",
            dt(
                &format!("{CHANNEL}{}", piston(0.7 * 0.01, "initial = { velocity = 0.01 }")),
                0.005,
            ),
            0.01,
            false,
            1.05,
        ),
    ];
    for (name, text, start, warned, limit) in cases {
        let warns = ts(&dir, &text).iter().any(|d| d["code"] == "TS104");
        let g = growth(&dir, &text, start);
        let met = warns == warned && if warned { g >= limit } else { g <= limit };
        rows.row(name, met, format!("TS104 {warns}, growth {g:e}"));
    }
    rows.end(&dir);
}

// ---- the solid case ----

/// The lowest frequency of `bar.toml`, Hz, by its own modal run.
fn modal(dir: &Path) -> f64 {
    let run = run_solid_case_any(dir.join("bar.toml"), None).unwrap_or_else(|d| panic!("{d:?}"));
    let CaseRun::Solid(run) = run else {
        panic!("bar.toml is a plain case");
    };
    run.report["frequencies"][0].as_f64().expect("a frequency")
}

#[test]
fn m1_the_mode_of_the_linked_solid_case() {
    let dir = folder("m1");
    let mut rows = Rows("M1", 0, 0);
    let want = modal(&dir);
    let linked = "\n[motions.rotor]\nregion = \"rotor\"\nkind = \"solved\"\naxis = [0.0, 0.0, 1.0]\n\n[motions.rotor.inertia_from]\nsolid_case = \"bar.toml\"\nset = \"all\"\n";
    for analysis in ["modal", "static"] {
        std::fs::write(dir.join("bar.toml"), bar(analysis)).unwrap();
        let d = ts(&dir, &dt(&turning(linked), 0.005));
        let hz = d.first().and_then(|d| d["frequency_hz"].as_f64()).unwrap_or(f64::NAN);
        rows.row(
            analysis,
            (hz / want - 1.0).abs() <= 1e-6,
            format!("{hz:.9} Hz against {want:.9}, {:?}", codes(&d)),
        );
    }
    rows.end(&dir);
}

// ---- the shipped cases ----

fn files(dir: &Path, out: &mut Vec<PathBuf>) {
    for e in std::fs::read_dir(dir).into_iter().flatten().flatten() {
        let p = e.path();
        if p.is_dir() {
            files(&p, out);
        } else if p.extension().is_some_and(|x| x == "toml") {
            out.push(p);
        }
    }
}

#[test]
fn s1_the_shipped_cases_are_silent() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let mut all = Vec::new();
    for d in ["cases", "bench", "examples"] {
        files(&root.join(d), &mut all);
    }
    let (mut looked, mut given) = (0, Vec::new());
    for p in all {
        let text = std::fs::read_to_string(&p).unwrap();
        if !["[mesh.sliding", "[dynamic_mesh", "[motions"]
            .iter()
            .any(|t| text.contains(t))
        {
            continue;
        }
        looked += 1;
        let d = ts(p.parent().unwrap(), &text);
        println!("S1 {}: {:?}", p.display(), codes(&d));
        given.extend(codes(&d).into_iter().filter(|c| c.starts_with("TS")));
    }
    println!("S1: {looked} cases");
    assert!(looked > 0 && given.is_empty(), "{given:?}");
}
