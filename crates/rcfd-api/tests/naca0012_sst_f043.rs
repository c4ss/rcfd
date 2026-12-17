//! ADR 1125 (F-043): the NACA 0012 validation of k-omega SST and its BSL variant at Re 6e6, on ADR 0167's mesh
//! M1w-far500 (built here) with ADR 0167's SST case texts (committed in `naca0012_sst_f043_data/`).
//!
//! References, read for ADR 1125: Ladson's 80-grit lift (NASA TM 4074, the TMR file `CLCD_Ladson_expdata.dat`, stored
//! as `validation-data/reference/w31c_naca0012_ladson1988_80grit_cl_cd.csv`) with the band 0.018, the scatter of its
//! three grit zones (ADR 0760); McCroskey, NASA TM 100019 (1987), Eq. (1) (lift slope, +-2 %) and Eq. (3) (tripped
//! minimum drag, +-0.0005); the TMR's CFL3D SST drag at 0 degrees (computed) within ADR 0167's 12 %.
//! One solve per test; each solve test prints every row, then asserts them all at once.

use std::path::{Path, PathBuf};

use rcfd_api::case::Case;
use rcfd_api::sim::Simulation;
use rcfd_mesh::gen::{cylinder_ogrid, Grading};
use rcfd_mesh::Mesh;
use serde_json::Value;

/// The band: the scatter of Ladson's three grit zones below stall (ADR 0760, the lead's answer to its question 2).
const BAND: f64 = 0.018;
/// McCroskey Eq. (1) at Re 6e6, beta = 1: 0.1025 + 0.00485 log10(6), per degree; within 2 % (summary point 1, p. 1-7).
const MCCROSKEY_SLOPE: f64 = 0.1025 + 0.00485 * 0.778_151_250_383_643_6;
const SLOPE_REL: f64 = 0.02;
/// McCroskey Eq. (3) at Re 6e6: 0.0017 + 0.91 / (log10 Re)^2.58; +-0.0005 (drag summary point 2, p. 1-9).
const MCCROSKEY_CD0_ABS: f64 = 0.0005;
/// TMR, CFL3D SST, 897 x 257, cd at 0 degrees (`n0012clcd_cfl3d_sst.dat`); ADR 0167 LT0's band 12 %.
const TMR_CD0: f64 = 0.80937292380E-02;
const TMR_REL: f64 = 0.12;
/// ADR 0167, L4.
const CL0_LIMIT: f64 = 0.005;

// M1w-far500 (ADR 0167 D2): M1w of ADR 0159 with the far field at 500 chords, first radial step kept.
const NX: usize = 256;
const NY: usize = 128;
const M1W_GRADING: f64 = 1.0e4;
const M1W_FAR: f64 = 50.0;
const FAR: f64 = 500.0;
const BLEND: f64 = 0.1;
const TE_FAN: f64 = 0.05;
/// ADR 0167 "What I knew" 3: the grading of M1w-far500 and its first cell at mid-chord.
const RECORD_GRADING: f64 = 126272.29057048868;
const RECORD_FIRST_CELL: f64 = 3.4977e-4;

fn repo() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("..").join("..")
}

fn data() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/naca0012_sst_f043_data")
}

fn read(p: &Path) -> String {
    std::fs::read_to_string(p).unwrap_or_else(|e| panic!("{}: {e}", p.display()))
}

// ------------------------------------------------------------------------------------------------- the mesh (ADR 0167)

/// `scripts/w48y_aoa_sweep.py` `geometric_first`.
fn geometric_first(grading: f64, n: usize) -> f64 {
    if (grading - 1.0).abs() < 1e-12 {
        return 1.0 / n as f64;
    }
    let r = grading.powf(1.0 / (n as f64 - 1.0));
    (r - 1.0) / (r.powf(n as f64) - 1.0)
}

/// `grading_for_first`: the same bisection.
fn grading_for_first(first: f64, n: usize) -> f64 {
    let (mut lo, mut hi) = (1.0f64, 1e12f64);
    for _ in 0..200 {
        let mid = (lo * hi).sqrt();
        if geometric_first(mid, n) > first {
            lo = mid;
        } else {
            hi = mid;
        }
    }
    (lo * hi).sqrt()
}

/// ADR 0092 closed-trailing-edge NACA 0012 thickness (`make_example_projects.py` `naca_thickness`).
fn thickness(x: f64) -> f64 {
    0.6 * (0.2969 * x.sqrt() - 0.1260 * x - 0.3516 * x * x + 0.2843 * x.powi(3) - 0.1036 * x.powi(4))
}

fn surface(th: f64) -> (f64, f64) {
    let xa = 0.5 * (1.0 + th.cos());
    if th == 0.0 {
        return (xa, 0.0);
    }
    (xa, thickness(xa).max(0.0) * 1f64.copysign(th.sin()))
}

fn wall_direction(th: f64) -> (f64, f64) {
    let h = 1e-6;
    let (x1, y1) = surface(th - h);
    let (x2, y2) = surface(th + h);
    let (tx, ty) = (x2 - x1, y2 - y1);
    let n = tx.hypot(ty);
    let (mut nx, mut ny) = (ty / n, -tx / n);
    let (px, py) = surface(th);
    if nx * (px - 0.5) + ny * py < 0.0 {
        (nx, ny) = (-nx, -ny);
    }
    let g = (-(th / TE_FAN).powi(2)).exp();
    let (ex, ey) = ((1.0 - g) * nx + g, (1.0 - g) * ny);
    let m = ex.hypot(ey);
    (ex / m, ey / m)
}

fn smoothstep(t: f64) -> f64 {
    let t = t.clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// `warp`: a point of the cylinder O-grid (r in [1, 2]) onto the aerofoil grid; returns the point, s and theta.
fn warp(p: [f64; 3], far: f64) -> ([f64; 3], f64, f64) {
    let mut th = p[1].atan2(p[0]);
    if th.abs() < 1e-14 {
        th = 0.0;
    }
    let s = (p[0].hypot(p[1]) - 1.0).clamp(0.0, 1.0);
    let (px, py) = surface(th);
    let (fx, fy) = (0.5 + far * th.cos(), far * th.sin());
    let length = (fx - px).hypot(fy - py);
    let (erx, ery) = ((fx - px) / length, (fy - py) / length);
    let (nx, ny) = wall_direction(th);
    let w = smoothstep(s / BLEND);
    let (dx, dy) = ((1.0 - w) * nx + w * erx, (1.0 - w) * ny + w * ery);
    let m = dx.hypot(dy);
    let d = s * length;
    ([px + d * dx / m, py + d * dy / m, p[2]], s, th)
}

struct Built {
    mesh: Mesh,
    grading: f64,
    /// (point, s, theta) of every point.
    points: Vec<([f64; 3], f64, f64)>,
}

/// M1w-far500 with the far field at `far` chords (500 for the registered mesh).
fn build_mesh(far: f64) -> Built {
    let grading = grading_for_first(geometric_first(M1W_GRADING, NY) * M1W_FAR / FAR, NY);
    let m = cylinder_ogrid(NX, NY, 1.0, 2.0, Grading::Expansion(grading), 0.1).unwrap();
    let mut topo = m.topology().clone();
    let mut points = Vec::with_capacity(topo.points.len());
    for p in topo.points.iter_mut() {
        let w = warp(*p, far);
        *p = w.0;
        points.push(w);
    }
    let mut renamed = 0;
    for pa in topo.patches.iter_mut() {
        if pa.name == "cylinder" {
            pa.name = "airfoil".into();
            renamed += 1;
        }
    }
    assert_eq!(renamed, 1, "the O-grid has no single 'cylinder' patch");
    Built {
        mesh: Mesh::from_topology(topo).unwrap(),
        grading,
        points,
    }
}

/// ADR 0159's rule: the wall point nearest theta = pi/2 (z = 0) and the first ring point at its theta.
fn first_cell_mid_chord(points: &[([f64; 3], f64, f64)]) -> f64 {
    let s_min = points.iter().map(|p| p.1).filter(|&s| s > 1e-15).fold(1.0, f64::min);
    let half = std::f64::consts::FRAC_PI_2;
    let w0 = points
        .iter()
        .filter(|p| p.1 == 0.0 && p.0[2] == 0.0 && p.2 > 0.0)
        .min_by(|a, b| (a.2 - half).abs().total_cmp(&(b.2 - half).abs()))
        .unwrap();
    let r0 = points
        .iter()
        .filter(|p| (p.1 - s_min).abs() < 1e-12 * s_min.max(1.0) + 1e-18 && p.0[2] == 0.0 && p.2 > 0.0)
        .min_by(|a, b| (a.2 - w0.2).abs().total_cmp(&(b.2 - w0.2).abs()))
        .unwrap();
    (r0.0[0] - w0.0[0]).hypot(r0.0[1] - w0.0[1])
}

// ---------------------------------------------------------------------------------------------------------- the runs

/// The committed case file `id`, its mesh line pointed at M1w-far500 written into a temporary folder.
fn case(id: &str) -> Case {
    let dir = std::env::temp_dir().join(format!("rcfd_f043_{}_{id}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let mdir = dir.join("M1w-far500");
    rcfd_io::openfoam::write_dir(&build_mesh(FAR).mesh, &mdir).unwrap();
    let text = read(&data().join(format!("{id}.toml")));
    let from = "file = \"../meshes/M1w-far500\"\n";
    assert_eq!(text.matches(from).count(), 1, "{id}: mesh line");
    let mesh = mdir.display().to_string().replace('\\', "/");
    let text = text.replace(from, &format!("file = \"{mesh}\"\n"));
    let c = Case::parse_toml_in(&text, &dir).unwrap_or_else(|e| panic!("{id}: {e:?}"));
    let errs = c.semantic_errors();
    assert!(errs.is_empty(), "{id}: {errs:?}");
    c
}

struct Run {
    cl: f64,
    cd: f64,
    steps: usize,
    converged: bool,
}

/// Runs `id` to its own stop (the residual targets, or the case's 4000 iterations).
fn solve(id: &str) -> Run {
    let mut s = Simulation::new(&case(id)).unwrap_or_else(|e| panic!("{id}: {e:?}"));
    let steps = s.run(4000);
    let v = s.step_report_values();
    let get = |n: &str| v.iter().find(|(k, _)| k == n).unwrap_or_else(|| panic!("report {n}")).1;
    let r = Run {
        cl: get("cl_eff"),
        cd: get("cd_eff"),
        steps,
        converged: s.is_converged(),
    };
    println!(
        "{id}: cl_eff {:.10} cd_eff {:.10} after {} steps, residual targets met: {}",
        r.cl, r.cd, r.steps, r.converged
    );
    r
}

/// D1 (reported, no limit): the run against ADR 0167's committed SST record.
fn report_d1(id: &str, r: &Run) {
    let p = repo().join("docs/investigations/job49d-aoa-sweep-fixed/results.json");
    let j: Value = serde_json::from_str(&read(&p)).unwrap();
    let rec = &j["runs"][id];
    let (cl, cd, it) = (
        rec["value"]["cl_eff"].as_f64().unwrap(),
        rec["value"]["cd_eff"].as_f64().unwrap(),
        rec["iterations"].as_u64().unwrap(),
    );
    println!(
        "D1 {id}: cl {:+.3e}, cd {:+.3e} against ADR 0167's record ({cl}, {cd}); steps {} against {it}",
        r.cl - cl,
        r.cd - cd,
        r.steps
    );
}

/// Ladson's 80-grit zone (alpha, cl) from the committed table.
fn ladson() -> Vec<(f64, f64)> {
    let t = read(&repo().join("validation-data/reference/w31c_naca0012_ladson1988_80grit_cl_cd.csv"));
    let rows: Vec<(f64, f64)> = t
        .lines()
        .skip(1)
        .filter(|l| !l.trim().is_empty())
        .map(|l| {
            let f: Vec<f64> = l.split(',').map(|x| x.trim().parse().unwrap()).collect();
            (f[0], f[1])
        })
        .collect();
    assert_eq!(rows.len(), 17, "the 80-grit zone has 17 rows");
    rows
}

/// Linear interpolation in alpha.
fn cl_l(alpha: f64) -> f64 {
    let t = ladson();
    for w in t.windows(2) {
        let ((a0, c0), (a1, c1)) = (w[0], w[1]);
        if a0 <= alpha && alpha <= a1 {
            return c0 + (c1 - c0) * (alpha - a0) / (a1 - a0);
        }
    }
    panic!("alpha {alpha} outside the table")
}

/// Rows of one test: (id, measured, limit, met).
struct Rows(Vec<(String, String, String, bool)>);

impl Rows {
    fn new() -> Self {
        Rows(Vec::new())
    }
    fn add(&mut self, id: &str, measured: String, limit: &str, met: bool) {
        println!(
            "{id}: {measured}, limit {limit}: {}",
            if met { "met" } else { "MISSED" }
        );
        self.0.push((id.into(), measured, limit.into(), met));
    }
    /// The run's rows need a flow value: a run that did not meet the residual targets misses all of them.
    fn finish(self, run: &Run) {
        let missed: Vec<String> = self
            .0
            .iter()
            .filter(|r| !r.3 || !run.converged)
            .map(|r| format!("{} ({}, limit {})", r.0, r.1, r.2))
            .collect();
        assert!(
            run.converged && missed.is_empty(),
            "residual targets met: {}; missed: {missed:?}",
            run.converged
        );
    }
}

/// The band row at `alpha`, and NC1 (the value judged one degree lower must be rejected).
fn band_rows(rows: &mut Rows, tag: &str, alpha: f64, cl: f64) {
    let d = (cl - cl_l(alpha)).abs();
    rows.add(
        tag,
        format!("abs(cl - cl_L({alpha})) = {d:.5} (cl {cl:.5}, cl_L {:.5})", cl_l(alpha)),
        "<= 0.018",
        d <= BAND,
    );
    let off = (cl - cl_l(alpha - 1.0)).abs();
    rows.add(
        &format!("NC1 {tag}"),
        format!("abs(cl - cl_L({})) = {off:.5}", alpha - 1.0),
        ">= 0.018",
        off >= BAND,
    );
}

/// NC2: cl x 1.1 (a reference area wrong by 10 %) must be rejected.
fn nc2(rows: &mut Rows, tag: &str, alpha: f64, cl: f64) {
    let d = (1.1 * cl - cl_l(alpha)).abs();
    rows.add(
        &format!("NC2 {tag}"),
        format!("abs(1.1 cl - cl_L) = {d:.5}"),
        ">= 0.018",
        d >= BAND,
    );
}

// --------------------------------------------------------------------------------------------------------- the tests

/// G1: the mesh is ADR 0167's M1w-far500 (to round-off).
#[test]
fn f043_g1_mesh_is_adr0167s_m1w_far500() {
    let b = build_mesh(FAR);
    let cells = b.mesh.n_cells();
    let g_rel = (b.grading / RECORD_GRADING - 1.0).abs();
    let r_max = b
        .points
        .iter()
        .map(|p| (p.0[0] - 0.5).hypot(p.0[1]))
        .fold(0.0, f64::max);
    let h = first_cell_mid_chord(&b.points);
    let h_rel = (h / RECORD_FIRST_CELL - 1.0).abs();
    println!(
        "G1: cells {cells}, grading {} (rel {g_rel:.1e}), far radius {r_max}, first cell {h:.6e} (rel {h_rel:.1e})",
        b.grading
    );
    assert_eq!(cells, NX * NY);
    assert!(g_rel <= 1e-12, "grading {}", b.grading);
    assert!((r_max / FAR - 1.0).abs() <= 1e-9, "far radius {r_max}");
    assert!(h_rel <= 1e-3, "first cell at mid-chord {h}");
}

/// T1: the committed case files are ADR 0167's SST arm; BSL-a04 is SST-a04 with the variant line and its title.
#[test]
fn f043_t1_case_files_are_adr0167s_sst_arm() {
    for a in [0, 4, 8] {
        let t = read(&data().join(format!("SST-a{a:02}.toml")));
        let rot = if a == 0 {
            "rotate_z_deg = 0.0 ".to_string()
        } else {
            format!("rotate_z_deg = -{a} ")
        };
        for need in [
            "model = \"k_omega_sst\"\n",
            rot.as_str(),
            "file = \"../meshes/M1w-far500\"\n",
            "turbulence = \"freestream\" ",
            "turbulence_spec = \"intensity_viscosity_ratio\" ",
            "turbulence_intensity = 0.05 ",
            "turbulence_viscosity_ratio = 10.0 ",
            "component = \"total_effective\"\n",
        ] {
            assert_eq!(t.matches(need).count().min(1), 1, "SST-a{a:02}: {need:?}");
        }
        assert!(!t.contains("sst_variant"), "SST-a{a:02} names a variant");
    }
    let sst = read(&data().join("SST-a04.toml"));
    let bsl = read(&data().join("BSL-a04.toml"));
    let strip = |t: &str| {
        t.lines()
            .filter(|l| !l.starts_with("title = ") && *l != "sst_variant = \"bsl\"")
            .collect::<Vec<_>>()
            .join("\n")
    };
    assert_eq!(
        bsl.matches("sst_variant = \"bsl\"\n").count(),
        1,
        "BSL-a04 has no bsl line"
    );
    assert_eq!(
        strip(&sst),
        strip(&bsl),
        "BSL-a04 differs from SST-a04 beyond its title and variant"
    );
    for id in ["SST-a00", "SST-a04", "SST-a08", "BSL-a04"] {
        let c = Case::parse_toml_in(&read(&data().join(format!("{id}.toml"))), &data()).unwrap();
        assert!(c.semantic_errors().is_empty(), "{id}");
    }
}

/// V00, L4, MC0, TM0 and NC1 at 0 degrees (SST).
#[test]
fn f043_v00_sst_at_0_degrees() {
    let r = solve("SST-a00");
    report_d1("SST-a00", &r);
    let mut rows = Rows::new();
    band_rows(&mut rows, "V00", 0.0, r.cl);
    rows.add(
        "L4",
        format!("abs(cl(0)) = {:.3e}", r.cl.abs()),
        "<= 0.005",
        r.cl.abs() <= CL0_LIMIT,
    );
    let cd0 = 0.0017 + 0.91 / 6e6f64.log10().powf(2.58);
    let d = (r.cd - cd0).abs();
    rows.add(
        "MC0",
        format!("abs(cd_eff - {cd0:.7}) = {d:.6} (cd_eff {:.6})", r.cd),
        "<= 0.0005",
        d <= MCCROSKEY_CD0_ABS,
    );
    let rel = (r.cd / TMR_CD0 - 1.0).abs();
    rows.add(
        "TM0",
        format!("abs(cd_eff / {TMR_CD0} - 1) = {rel:.4}"),
        "<= 0.12",
        rel <= TMR_REL,
    );
    rows.finish(&r);
}

/// V04, NC1 and NC2 at 4 degrees (SST).
#[test]
fn f043_v04_sst_at_4_degrees() {
    let r = solve("SST-a04");
    report_d1("SST-a04", &r);
    let mut rows = Rows::new();
    band_rows(&mut rows, "V04", 4.0, r.cl);
    nc2(&mut rows, "V04", 4.0, r.cl);
    rows.finish(&r);
}

/// V08, NC1 and NC2 at 8 degrees (SST).
#[test]
fn f043_v08_sst_at_8_degrees() {
    let r = solve("SST-a08");
    report_d1("SST-a08", &r);
    let mut rows = Rows::new();
    band_rows(&mut rows, "V08", 8.0, r.cl);
    nc2(&mut rows, "V08", 8.0, r.cl);
    rows.finish(&r);
}

/// MCS: the lift slope near zero lift, cl(4)/4 (cl(0) = 0 by symmetry, L4), against McCroskey's Eq. (1).
/// Known miss (ADR 1125, addendum 2): slope 0.109208 per degree, 2.76 % above Eq. (1) against 2 %; failed in gate run
/// 49817777002. Kept as an ignored record, limit unchanged (the maintainer's word of 2026-12-16).
#[test]
#[ignore = "known miss, ADR 1125: lift slope 2.76 % above McCroskey Eq. (1), limit 2 %"]
fn f043_s04_sst_lift_slope_against_mccroskey_known_miss() {
    let r = solve("SST-a04");
    let s = r.cl / 4.0;
    let rel = (s / MCCROSKEY_SLOPE - 1.0).abs();
    let mut rows = Rows::new();
    rows.add(
        "MCS",
        format!("slope {s:.6} per degree against {MCCROSKEY_SLOPE:.6}: abs(rel) {rel:.4}"),
        "<= 0.02",
        rel <= SLOPE_REL,
    );
    rows.finish(&r);
}

/// B04 and NC1 at 4 degrees (BSL).
#[test]
fn f043_b04_bsl_at_4_degrees() {
    let r = solve("BSL-a04");
    let mut rows = Rows::new();
    band_rows(&mut rows, "B04", 4.0, r.cl);
    rows.finish(&r);
}
