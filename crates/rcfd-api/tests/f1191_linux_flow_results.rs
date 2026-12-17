//! ADR 1142 (F-1191): why three flow results differ on Linux. Histories, digests and last-bit perturbations of the paths
//! of `naca0012_17_degrees_steady_f884.rs` (FT-G, FT-T: the cases KG-a17 and KT-a17 on the coarse O-grid) and of
//! `f885_kept_gradient_lag.rs` (SR: 20 steps of the check H path), printed on Windows and on Linux from the same commit
//! and compared by `docs/investigations/f1191-linux-flow-results/compare.py`. The case builders are copied from those
//! two files; nothing of them is changed. Two fast tests (F1, F2); the measuring runs are ignored records.

use rcfd_api::case::Case;
use rcfd_api::sim::Simulation;
use rcfd_core::vec3::Vec3;
use std::f64::consts::PI;
use std::path::{Path, PathBuf};

// ---------------------------------------------------------------- digest, bits, output folder

/// FNV-1a, 64 bits, over the little-endian bytes of the bits of each value, in order.
fn digest(parts: &[&[f64]]) -> u64 {
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    for p in parts {
        for v in p.iter() {
            for b in v.to_bits().to_le_bytes() {
                h ^= u64::from(b);
                h = h.wrapping_mul(0x0000_0100_0000_01b3);
            }
        }
    }
    h
}

fn hx(v: f64) -> String {
    format!("{:016x}", v.to_bits())
}

fn flat(v: &[Vec3]) -> Vec<f64> {
    v.iter().flat_map(|p| p.iter().copied()).collect()
}

fn out_dir() -> PathBuf {
    let d = std::env::var("F1191_OUT").map_or_else(|_| PathBuf::from(env!("CARGO_TARGET_TMPDIR")), PathBuf::from);
    std::fs::create_dir_all(&d).unwrap();
    d
}

fn write_points(name: &str, pts: &[Vec3]) {
    let text: String = pts
        .iter()
        .map(|p| format!("{} {} {}\n", hx(p[0]), hx(p[1]), hx(p[2])))
        .collect();
    let path = out_dir().join(format!("points_{name}_{}.hex", std::env::consts::OS));
    std::fs::write(&path, text).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
}

/// `v` moved by `ulps` units in the last place (bits plus `ulps`; `v` positive).
fn moved(v: f64, ulps: i64) -> f64 {
    assert!(v > 0.0);
    f64::from_bits((v.to_bits() as i64 + ulps) as u64)
}

fn field(s: &Simulation, name: &str) -> Vec<f64> {
    s.field(name).unwrap_or_else(|e| panic!("{name}: {e:?}"))
}

/// The digests printed before the first iteration: the mesh points, the cell volumes, the wall distance, the fields.
fn print_stage(tag: &str, s: &Simulation, fields: &[&str]) {
    let mesh = &s.geom.mesh;
    let fs: Vec<Vec<f64>> = fields.iter().map(|f| field(s, f)).collect();
    let refs: Vec<&[f64]> = fs.iter().map(Vec::as_slice).collect();
    println!(
        "F1191 {tag} STAGE points {:016x} volumes {:016x} wall_distance {:016x} fields {:016x} cells {} threads {}",
        digest(&[&flat(mesh.points())]),
        digest(&[mesh.cell_volumes()]),
        digest(&[&field(s, "wall_distance")]),
        digest(&refs),
        mesh.n_cells(),
        std::thread::available_parallelism().map_or(0, usize::from),
    );
}

// ---------------------------------------------------------------- the f884 path (copied from the f884 file)

/// ADR 0770: the recorded `cl_eff` after 600 iterations of FT-G and FT-T (Windows).
const R_G: f64 = 0.0571143866;
const R_T: f64 = 0.6849084672;
/// ADR 0770, row FT-x: the tolerance of the existing fast tests.
const FT_TOL: f64 = 0.018;
const FT_STEPS: usize = 600;
const LONG_STEPS: usize = 2400;
/// V1: the ten printed digits of the record.
const V1_TOL: f64 = 1e-9;
/// The rule of c4 (ADR 1142): the existing FT-U's bound and ADR 0167 D5's ranges.
const DIVERGED: f64 = 100.0;
const D5_CL: f64 = 0.005;
const D5_CD: f64 = 0.0005;
const INITIAL: &str = "[initial]\nvelocity = [1.0, 0.0, 0.0]\n";

fn repo() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("..").join("..")
}

fn read(p: &Path) -> String {
    std::fs::read_to_string(p)
        .unwrap_or_else(|e| panic!("{}: {e}", p.display()))
        .replace("\r\n", "\n")
}

/// The text of the fast case `id` as the f884 file builds it, with `steps` iterations and the x component of the
/// initial velocity moved by `ulps` units in the last place.
fn fast_text(id: &str, steps: usize, ulps: i64) -> String {
    let mesh = repo()
        .join("example-projects/wind-tunnel/meshes/naca0012-ogrid")
        .canonicalize()
        .unwrap();
    let mesh = mesh.to_string_lossy().replace('\\', "/");
    let mesh = mesh.strip_prefix("//?/").unwrap_or(&mesh).to_string();
    let mut text = read(&repo().join(format!("docs/investigations/f884-naca0012-17-steady/cases/{id}.toml")));
    for (from, to) in [
        (
            "file = \"../meshes/M1w-far500\"\n".to_string(),
            format!("file = \"{mesh}\"\n"),
        ),
        (
            "max_iterations = 8000\n".to_string(),
            format!("max_iterations = {steps}\n"),
        ),
        (
            "min_iterations = 8000 ".to_string(),
            format!("min_iterations = {steps} "),
        ),
        (
            INITIAL.to_string(),
            format!("[initial]\nvelocity = [{:?}, 0.0, 0.0]\n", moved(1.0, ulps)),
        ),
    ] {
        assert_eq!(text.matches(&from).count(), 1, "{from:?}");
        text = text.replace(&from, &to);
    }
    text
}

fn sim_of(text: &str) -> Simulation {
    let case = Case::parse_toml(text).unwrap_or_else(|e| panic!("{e:?}"));
    let errs = case.semantic_errors();
    assert!(errs.is_empty(), "{errs:?}");
    Simulation::new(&case).unwrap_or_else(|e| panic!("{e:?}"))
}

fn report(s: &Simulation, name: &str) -> f64 {
    s.step_report_values()
        .into_iter()
        .find(|(n, _)| n == name)
        .unwrap_or_else(|| panic!("the report {name}"))
        .1
}

/// One arm of an f884 case: `(cl_eff, cd_eff)` after every iteration. With `digests` the three field digests are
/// printed at iterations 1 to 600.
fn f884_arm(id: &str, arm: &str, ulps: i64, steps: usize, digests: bool) -> Vec<(f64, f64)> {
    let tag = format!("{id} {arm}");
    let mut s = sim_of(&fast_text(id, steps, ulps));
    print_stage(&tag, &s, &["ux", "uy", "p", "nut", "nuTilda"]);
    println!("F1191 {tag} INITIAL ux[0] {}", hx(field(&s, "ux")[0]));
    if digests {
        write_points(id, s.geom.mesh.points());
    }
    let mut hist = Vec::with_capacity(steps);
    for k in 1..=steps {
        let st = s.step();
        let (cl, cd) = (report(&s, "cl_eff"), report(&s, "cd_eff"));
        hist.push((cl, cd));
        if digests && k <= FT_STEPS {
            println!(
                "F1191 {tag} {k} c {} d {} r {:.3e} {:.3e} {:.3e} U {:016x} P {:016x} N {:016x}",
                hx(cl),
                hx(cd),
                st.res_u,
                st.res_p,
                st.continuity,
                digest(&[&field(&s, "ux"), &field(&s, "uy")]),
                digest(&[&field(&s, "p")]),
                digest(&[&field(&s, "nut"), &field(&s, "nuTilda")]),
            );
        } else {
            println!("F1191 {tag} {k} c {} d {}", hx(cl), hx(cd));
        }
        if s.failure().is_some() || !cl.is_finite() {
            println!("F1191 {tag} STOP at {k}: failure {:?}, cl_eff {cl}", s.failure());
            break;
        }
    }
    hist
}

/// The class of an arm by the rule of c4 over the last 600 iterations (ADR 1142).
fn class(hist: &[(f64, f64)], steps: usize) -> String {
    let (cl, _) = hist[hist.len() - 1];
    if hist.len() < steps || !cl.is_finite() || cl.abs() > DIVERGED {
        return format!("diverged (stopped at {} of {steps}, cl_eff {cl})", hist.len());
    }
    let w = &hist[hist.len() - FT_STEPS..];
    let stat = |f: &dyn Fn(&(f64, f64)) -> f64| {
        let v: Vec<f64> = w.iter().map(f).collect();
        let lo = v.iter().copied().fold(f64::INFINITY, f64::min);
        let hi = v.iter().copied().fold(f64::NEG_INFINITY, f64::max);
        (v.iter().sum::<f64>() / v.len() as f64, lo, hi)
    };
    let (ml, lol, hil) = stat(&|x| x.0);
    let (md, lod, hid) = stat(&|x| x.1);
    let steady = hil - lol <= D5_CL && hid - lod <= D5_CD;
    format!(
        "{} (window of the last {FT_STEPS}: cl_eff mean {ml:.6} min {lol:.6} max {hil:.6} range {:.3e}; cd_eff mean {md:.6} min {lod:.6} max {hid:.6} range {:.3e}; last cl_eff {cl:.10})",
        if steady { "steady" } else { "not steady" },
        hil - lol,
        hid - lod
    )
}

/// The three arms of an f884 case: base and plus to 2400 iterations, minus to 600; V1 on Windows.
fn f884_histories(id: &str, recorded: f64) {
    let base = f884_arm(id, "base", 0, LONG_STEPS, true);
    let plus = f884_arm(id, "plus", 1, LONG_STEPS, false);
    let minus = f884_arm(id, "minus", -1, FT_STEPS, false);
    let at = |h: &[(f64, f64)]| h.get(FT_STEPS - 1).map_or(f64::NAN, |x| x.0);
    let (b, p, m) = (at(&base), at(&plus), at(&minus));
    println!(
        "F1191 {id} RESULT os {}: cl_eff at {FT_STEPS}: base {b:.10} (recorded {recorded}, difference {:.3e}), plus {p:.10} ({:+.6e} from base), minus {m:.10} ({:+.6e} from base); tolerance of the existing test {FT_TOL}",
        std::env::consts::OS,
        b - recorded,
        p - b,
        m - b
    );
    println!("F1191 {id} CLASS base at {LONG_STEPS}: {}", class(&base, LONG_STEPS));
    println!("F1191 {id} CLASS plus at {LONG_STEPS}: {}", class(&plus, LONG_STEPS));
    if cfg!(windows) {
        assert!(
            (b - recorded).abs() <= V1_TOL,
            "V1 {id}: cl_eff {b} against the recorded {recorded}"
        );
    }
}

#[test]
#[ignore = "record, ADR 1142 (about 4 minutes): cargo test -p rcfd-api --release --test f1191_linux_flow_results -- --ignored --nocapture --test-threads=1"]
fn f1191_kg_histories_record() {
    f884_histories("KG-a17", R_G);
}

#[test]
#[ignore = "record, ADR 1142 (about 4 minutes): cargo test -p rcfd-api --release --test f1191_linux_flow_results -- --ignored --nocapture --test-threads=1"]
fn f1191_kt_histories_record() {
    f884_histories("KT-a17", R_T);
}

#[test]
#[ignore = "record, ADR 1142 (half a minute): the base arm of KG-a17, 600 iterations with their digests"]
fn f1191_i600_kg_record() {
    f884_arm("KG-a17", "i600", 0, FT_STEPS, true);
}

#[test]
#[ignore = "record, ADR 1142 (half a minute): the base arm of KT-a17, 600 iterations with their digests"]
fn f1191_i600_kt_record() {
    f884_arm("KT-a17", "i600", 0, FT_STEPS, true);
}

// ---------------------------------------------------------------- the SR path (copied from the f885 file)

const N_BLADES: f64 = 9.0;
const R_HUB: f64 = 0.124;
const R_DUCT: f64 = 0.250;
const RPM: f64 = 1486.0;
const RHO: f64 = 1.2;
const Q_DESIGN: f64 = 1.4032;
const H_DT: f64 = 4.605e-5;
const SITE: [usize; 6] = [7, 57, 107, 157, 621, 1235];
/// ADR 0824, row SR: the relative tolerance and the steps of the short run.
const REC_TOL: f64 = 1e-6;
const SHORT: usize = 20;

fn omega() -> f64 {
    RPM * 2.0 * PI / 60.0
}

fn annulus_area() -> f64 {
    PI * (R_DUCT * R_DUCT - R_HUB * R_HUB)
}

fn change(a: &[Vec3], b: &[Vec3]) -> f64 {
    a.iter().zip(b).fold(0.0f64, |m, (x, y)| {
        m.max(((y[0] - x[0]).powi(2) + (y[1] - x[1]).powi(2) + (y[2] - x[2]).powi(2)).sqrt())
    })
}

fn rel(a: f64, b: f64) -> f64 {
    if a == b {
        0.0
    } else {
        (a - b).abs() / a.abs().max(b.abs())
    }
}

fn sections() -> Vec<Vec<f64>> {
    let path =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../../validation-data/reference/w34d_fan01_cad_sections.csv");
    let text = std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
    let rows: Vec<Vec<f64>> = text
        .lines()
        .filter(|l| !l.starts_with('#') && !l.starts_with("r_mm"))
        .map(|l| {
            l.split(',')
                .take(8)
                .map(|v| v.trim().parse::<f64>().unwrap())
                .collect::<Vec<f64>>()
        })
        .filter(|r| r[0] != 247.0)
        .collect();
    assert_eq!(rows.len(), 16);
    rows
}

fn list(rows: &[Vec<f64>], f: impl Fn(&[f64]) -> f64) -> String {
    let v: Vec<String> = rows.iter().map(|s| format!("{:?}", f(s))).collect();
    format!("[{}]", v.join(", "))
}

/// `h_text` of the f885 file at `H_DT`, with the axial component of the initial velocity moved by `ulps` units in the
/// last place (the inlet keeps `u_in`).
fn h_text(ulps: i64) -> String {
    let dt = H_DT;
    let rows = sections();
    let (x0, t0) = (rows[0][6], rows[0][7]);
    let ref_speed = (Q_DESIGN / annulus_area()).hypot(omega() * 0.186);
    let (n_up, n_chord, n_down, n_side, n_nose, n_span, n_gap) = (8, 17, 8, 11, 4, 15, 7);
    let mesh = format!(
        "[mesh]\ngenerator = \"axial_fan_sector\"\n[mesh.fan]\nn_blades = 9\nr_hub = 0.124\nr_tip = 0.2475\ntip_clearance = 0.0025\naxial_extent = 0.4\nz_le_root = 0.1\nfamily = \"naca4\"\n\
station_radius = {}\nstation_chord = {}\nstation_stagger = {}\nstation_camber = {}\nstation_camber_pos = {}\nstation_thickness = {}\nstation_sweep = {}\nstation_lean = {}\n\
topology = \"c_grid\"\nc_grid_construction = \"camber_seam_h\"\nn_up = {n_up}\nn_chord = {n_chord}\nn_down = {n_down}\nn_side = {n_side}\nn_nose = {n_nose}\nn_core = 1\nfront_gap = 0.3\nn_span = {n_span}\nn_gap = {n_gap}\nn_bl = 2\ngrowth = 1.2\n\
first_cell_height = 0.0\ny_plus = 30.0\nref_speed = {ref_speed:?}\nnu = 1.5e-5\n",
        list(&rows, |s| s[0] * 1e-3),
        list(&rows, |s| s[1] * 1e-3),
        list(&rows, |s| s[2]),
        list(&rows, |s| s[3]),
        list(&rows, |s| s[4]),
        list(&rows, |s| s[5]),
        list(&rows, |s| (s[6] - x0) * 1e-3),
        list(&rows, |s| s[0] * 1e-3 * (s[7] - t0).to_radians()),
    );
    let w = omega();
    let u_in = Q_DESIGN / annulus_area();
    let u_init = moved(u_in, ulps);
    let k = 1.5 * (0.01 * u_in) * (0.01 * u_in);
    let om = k.sqrt() / (0.09f64.powf(0.25) * 0.0176);
    let casing = format!(
        "velocity = \"moving_wall\"\nwall_rotation_rate = {:?}\nwall_velocity_projection = \"tangential\"\nturbulence = \"wall\"\n",
        -w
    );
    let rel = format!("velocity_expression_x = \"{w:?} [1/s] * y\"\nvelocity_expression_y = \"-{w:?} [1/s] * x\"\n");
    format!(
        r#"{mesh}
[physics]
nu = 1.5e-5
rho = {RHO:?}
[turbulence]
model = "k_omega_sst"
[turbulence.periodic_seam]
diffusivity = "pair"
[initial]
velocity = [0.0, 0.0, {u_init:?}]
{rel}[boundaries.inlet]
velocity = "fixed"
velocity_value = [0.0, 0.0, {u_in:?}]
{rel}turbulence = "inlet"
turbulence_spec = "values"
k_value = {k:?}
omega_value = {om:?}
[boundaries.outlet]
velocity = "zero_gradient"
pressure = "fixed"
[boundaries.hub]
velocity = "fixed"
[boundaries.shroud]
{casing}[sources.frame]
type = "rotating_frame"
rotation_axis = [0.0, 0.0, 1.0]
angular_velocity = {w:?}
centrifugal = true
[boundaries.blade]
velocity = "fixed"
[solver]
algorithm = "pimple"
n_outer = 5
time_scheme = "bdf2"
dt = {dt:?}
end_time = 0.2532
convection = "linear_upwind"
linear_upwind_limiter = "barth_jespersen"
[reports.m_blade]
type = "moment"
patch = "blade"
direction = [0.0, 0.0, 1.0]
[reports.m_hub]
type = "moment"
patch = "hub"
direction = [0.0, 0.0, 1.0]
[reports.m_in]
type = "mass_flow"
patch = "inlet"
[reports.m_out]
type = "mass_flow"
patch = "outlet"
[reports.p_in]
type = "area_average"
patch = "inlet"
field = "p"
[reports.p_out]
type = "area_average"
patch = "outlet"
field = "p"
"#
    )
}

/// One arm of SR: per step the 19 values the existing test compares (`run_h` of the f885 file with `record`).
fn sr_arm(arm: &str, ulps: i64) -> Vec<[f64; 19]> {
    let tag = format!("SR {arm}");
    let mut sim = sim_of(&h_text(ulps));
    assert_eq!(sim.geom.mesh.n_cells(), 13627);
    {
        let s = &mut sim.pimple_solver_mut().expect("pimple").settings;
        s.outer_pressure_tolerance = Some(-1.0);
        s.outer_velocity_record = true;
        s.alpha_free_face_flux = true;
        s.outer_frozen_limiter = true;
        s.outer_frozen_convection_gradient = true;
        s.outer_frozen_convection_gradient_extrapolated_boundary = true;
    }
    print_stage(&tag, &sim, &["ux", "uy", "uz", "p", "k", "omega"]);
    if ulps == 0 {
        write_points("SR", sim.geom.mesh.points());
    }
    let u_in = Q_DESIGN / annulus_area();
    let mut rows = Vec::with_capacity(SHORT);
    let mut prev: Vec<Vec3> = sim.velocity().values.clone();
    for k in 1..=SHORT {
        let st = sim.step();
        let u = &sim.velocity().values;
        let speed = |c: usize| (u[c][0] * u[c][0] + u[c][1] * u[c][1] + u[c][2] * u[c][2]).sqrt();
        let mut v = [0.0; 19];
        for (i, &c) in SITE.iter().enumerate() {
            v[i] = speed(c);
        }
        v[6] = SITE.iter().map(|&c| u[c][2]).fold(f64::INFINITY, f64::min);
        let du_step = change(&prev, u);
        prev.clone_from(u);
        let mon = |name: &str| sim.monitors.last(name).unwrap_or(f64::NAN);
        v[7] = -N_BLADES * (mon("m_blade") + mon("m_hub"));
        v[8] = RHO * (mon("p_out") - (mon("p_in") + 0.5 * u_in * u_in));
        let ps = sim.pimple_solver().expect("pimple");
        let r = ps.outer_record.last().expect("outer record");
        assert_eq!((r.step, r.used, r.met), (k, 5, false), "outer record of step {k}");
        (v[9], v[10]) = (r.ratio, r.first);
        (v[11], v[12]) = (st.res_u, st.continuity);
        let d = ps.outer_velocity.last().expect("velocity record");
        assert_eq!((d.step, d.change.len()), (k, 5), "velocity record of step {k}");
        v[13..18].copy_from_slice(&d.change[..5]);
        v[18] = du_step;
        let bits: Vec<String> = v.iter().map(|x| hx(*x)).collect();
        println!(
            "F1191 {tag} {k} v {} U {:016x} P {:016x} K {:016x}",
            bits.join(" "),
            digest(&[&field(&sim, "ux"), &field(&sim, "uy"), &field(&sim, "uz")]),
            digest(&[&field(&sim, "p")]),
            digest(&[&field(&sim, "k"), &field(&sim, "omega")]),
        );
        assert!(sim.failure().is_none(), "{:?}", sim.failure());
        rows.push(v);
    }
    rows
}

/// The largest relative difference of the 19 compared values over the steps.
fn worst(a: &[[f64; 19]], b: &[[f64; 19]]) -> f64 {
    a.iter().zip(b).fold(0.0f64, |m, (x, y)| {
        x.iter().zip(y).fold(m, |m, (p, q)| m.max(rel(*p, *q)))
    })
}

/// The first 20 rows of the committed `H_dt.csv` in the order of the slots of `sr_arm`.
fn sr_record() -> Vec<[f64; 19]> {
    let path = repo().join("docs/investigations/f885-kept-gradient-lag/H_dt.csv");
    read(&path)
        .lines()
        .filter(|l| !l.starts_with('#') && !l.starts_with("step"))
        .take(SHORT)
        .map(|l| {
            let c: Vec<f64> = l.split(',').map(|x| x.trim().parse::<f64>().unwrap()).collect();
            assert_eq!(c.len(), 21, "{l}");
            let mut v = [0.0; 19];
            // columns 2 to 20: the six speeds, wz_min, torque, dp, ratio, first, res_u, continuity, d1 to d5, du_step
            v.copy_from_slice(&c[2..21]);
            v
        })
        .collect()
}

#[test]
#[ignore = "record, ADR 1142 (about 2 minutes): the SR path, base, plus and minus, 20 steps each"]
fn f1191_sr_histories_record() {
    let rec = sr_record();
    assert_eq!(rec.len(), SHORT);
    let base = sr_arm("base", 0);
    let plus = sr_arm("plus", 1);
    let minus = sr_arm("minus", -1);
    let (wb, wp, wm) = (worst(&base, &rec), worst(&plus, &base), worst(&minus, &base));
    for k in 0..SHORT {
        println!(
            "F1191 SR GROWTH step {}: base against the record {:.3e}, plus against base {:.3e}, minus against base {:.3e}",
            k + 1,
            worst(&base[k..=k], &rec[k..=k]),
            worst(&plus[k..=k], &base[k..=k]),
            worst(&minus[k..=k], &base[k..=k])
        );
    }
    println!(
        "F1191 SR RESULT os {}: largest relative difference over {SHORT} steps: base against the committed H_dt.csv {wb:.3e}, plus against base {wp:.3e}, minus against base {wm:.3e}; tolerance of the existing test {REC_TOL:e}",
        std::env::consts::OS
    );
    if cfg!(windows) {
        assert!(wb <= REC_TOL, "V1 SR: {wb}");
    }
}

// ---------------------------------------------------------------- P: the table of the maths functions

#[test]
#[ignore = "record, ADR 1142 (a second): the bits of the maths functions at fixed arguments"]
fn f1191_maths_probe_record() {
    const N: usize = 4096;
    let xs: Vec<f64> = (0..N)
        .map(|i| 2.0f64.powi(-40) * 2.0f64.powi(41).powf(i as f64 / N as f64))
        .collect();
    // the arguments themselves come from powf: they are printed, and compare.py counts a function only where the
    // arguments agree
    let lin: Vec<f64> = (0..N).map(|i| -20.0 + 40.0 * i as f64 / N as f64).collect();
    let deg: Vec<f64> = (0..N).map(|i| (i as f64 * 90.0 / N as f64).to_radians()).collect();
    let table: Vec<(&str, &[f64], Vec<f64>)> = vec![
        ("powf_sixth", &xs, xs.iter().map(|x| x.powf(1.0 / 6.0)).collect()),
        ("ln", &xs, xs.iter().map(|x| x.ln()).collect()),
        ("exp", &lin, lin.iter().map(|x| x.exp()).collect()),
        ("sin", &deg, deg.iter().map(|x| x.sin_cos().0).collect()),
        ("cos", &deg, deg.iter().map(|x| x.sin_cos().1).collect()),
        ("tanh", &lin, lin.iter().map(|x| x.tanh()).collect()),
        ("cbrt", &xs, xs.iter().map(|x| x.cbrt()).collect()),
        ("atan2", &xs, xs.iter().map(|x| x.atan2(1.0)).collect()),
        ("hypot", &xs, xs.iter().map(|x| x.hypot(1.0)).collect()),
        ("powi6", &xs, xs.iter().map(|x| x.powi(6)).collect()),
        ("sqrt", &xs, xs.iter().map(|x| x.sqrt()).collect()),
    ];
    for (name, arg, val) in &table {
        println!(
            "F1191 P {name} DIGEST arguments {:016x} values {:016x}",
            digest(&[arg]),
            digest(&[val])
        );
        for (i, (a, v)) in arg.iter().zip(val).enumerate() {
            println!("F1191 P {name} {i} {} {}", hx(*a), hx(*v));
        }
    }
    let a = (-17.0f64).to_radians();
    let (s, c) = a.sin_cos();
    println!("F1191 P rotation angle {} sin {} cos {}", hx(a), hx(s), hx(c));
    println!(
        "F1191 P constants 1/6 {} 0.09^0.25 {}",
        hx(1.0 / 6.0),
        hx(0.09f64.powf(0.25))
    );
}

// ---------------------------------------------------------------- the fast tests

/// The sixth root of `x > 0` by arithmetic and `sqrt` only: the cube root of `sqrt(x)` by Newton's method.
fn root6(x: f64) -> f64 {
    let s = x.sqrt();
    let mut y = s.max(1.0);
    for _ in 0..200 {
        y = (2.0 * y + s / (y * y)) / 3.0;
    }
    y
}

/// F1 (ADR 1142): `fw` of the SA model against the same expression with the sixth root by arithmetic.
#[test]
fn f1191_fw_agrees_with_an_arithmetic_sixth_root() {
    let (cw2, cw3) = (0.3, 2.0);
    let mut big = 0.0f64;
    for r in (1..=40).map(|k| 0.05 * f64::from(k)).chain([10.0]) {
        let g = r + cw2 * (r * r * r * r * r * r - r);
        let g3 = g * g * g;
        let want = g * root6((1.0 + 64.0) / (g3 * g3 + 64.0));
        let got = rcfd_turb::sa::fw(r, cw2, cw3);
        let d = rel(got, want);
        println!(
            "F1191 F1 r {r}: fw {} arithmetic {} relative {d:.3e}",
            hx(got),
            hx(want)
        );
        big = big.max(d);
    }
    println!("F1191 F1: largest relative difference {big:.3e} (limit 1e-12)");
    assert!(big <= 1e-12, "F1: {big}");
}

/// F2 (ADR 1142): the controls of the digest and of the perturbed case texts.
#[test]
fn f1191_controls_of_the_digest_and_the_perturbation() {
    // one value 0.0: eight zero bytes, so the offset basis times the prime eight times
    let mut want: u64 = 0xcbf2_9ce4_8422_2325;
    for _ in 0..8 {
        want = want.wrapping_mul(0x0000_0100_0000_01b3);
    }
    assert_eq!(digest(&[&[0.0]]), want);
    let v = [1.0, 2.0, 3.0];
    let d = digest(&[&v]);
    assert_ne!(d, digest(&[&[moved(1.0, 1), 2.0, 3.0]]), "one bit of one value");
    assert_ne!(d, digest(&[&[2.0, 1.0, 3.0]]), "two values exchanged");
    assert_eq!(d, digest(&[&[1.0], &[2.0, 3.0]]), "the parts are one sequence");

    // the perturbed texts differ from the base in the one line, whose number has the base's bits plus or minus one
    let one_line = |base: &str, other: &str, key: &str, value: f64, ulps: i64| {
        let diff: Vec<(&str, &str)> = base.lines().zip(other.lines()).filter(|(a, b)| a != b).collect();
        assert_eq!(base.lines().count(), other.lines().count());
        assert_eq!(diff.len(), 1, "{diff:?}");
        let (a, b) = diff[0];
        assert!(a.starts_with(key) && b.starts_with(key), "{a} / {b}");
        let num = |l: &str| -> f64 {
            let inner = l.split('[').nth(1).unwrap().split(']').next().unwrap();
            let parts: Vec<f64> = inner.split(',').map(|x| x.trim().parse().unwrap()).collect();
            *parts.iter().find(|x| **x != 0.0).unwrap()
        };
        assert_eq!(num(a).to_bits(), value.to_bits(), "{a}");
        assert_eq!(num(b).to_bits() as i64, value.to_bits() as i64 + ulps, "{b}");
    };
    for id in ["KG-a17", "KT-a17"] {
        let base = fast_text(id, FT_STEPS, 0);
        for ulps in [1, -1] {
            one_line(&base, &fast_text(id, FT_STEPS, ulps), "velocity = [", 1.0, ulps);
        }
    }
    let base = h_text(0);
    for ulps in [1, -1] {
        one_line(&base, &h_text(ulps), "velocity = [", Q_DESIGN / annulus_area(), ulps);
    }
    assert_eq!(moved(1.0, 1), 1.0000000000000002);
    assert_eq!(moved(1.0, -1), 0.9999999999999999);
}
