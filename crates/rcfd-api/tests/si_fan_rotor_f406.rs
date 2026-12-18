//! F-406 (ADR 1118): demonstration on the fan rotor. The blade of F-387 (`ComputerFan::default()`, blade 0, quadratic
//! tetrahedra, clamped at the hub) from a solid case file with `[rotating]`: its Campbell table from rest to 4000 rpm with
//! the crossings of engine orders 1 to 7 (CB1 to CB7, NC1); the bladed hub of 7 blades by cyclic symmetry against the full
//! rotor (HB0, HB1; NC2 an ignored known-miss record, ADR 1118 amendment 2); the response to a unit pressure harmonic at the
//! crossing of the first mode with order 4 (BP1, NC3; BP2 an ignored known-miss record, amendment 2); the user page (DOC1). The material is nominal and the damping assumed; nothing here is validated
//! against a measured blade.

use rcfd_api::solid_case::{run_solid_case_any, CaseRun, IntermediateOutcome};
use rcfd_fem::builders::{computer_fan_blade_tet10, hex_box};
use rcfd_fem::constraint::{prescribed_equations, reduce};
use rcfd_fem::cyclic::{full_rotor, modal_analysis_harmonic};
use rcfd_fem::harmonic::{HarmonicLoad, HarmonicOptions, HarmonicSolver, ModalBasis, ModalDamping};
use rcfd_fem::loads::nodal_load_vector;
use rcfd_fem::modal::{modal_analysis, ModalOptions, ModalResult};
use rcfd_fem::rotating::{mac, CampbellTable, RotatingOptions, RotatingPart, SpeedModes};
use rcfd_fem::tie::{add_tie, assemble_parts, TieMethod, TieOptions};
use rcfd_fem::{Constraint, Load, Material, SolidMesh, SolidModel};
use rcfd_linalg::eigen::ResidualTest;
use rcfd_linalg::skyline::SkylineLdlt;
use rcfd_linalg::CsrMatrix;
use rcfd_mesh::fan_design::ComputerFan;
use serde_json::Value;
use std::f64::consts::PI;
use std::path::PathBuf;

// The blade of ADR 0500 (nominal PBT-like material, not data).
const E_MOD: f64 = 2.5e9;
const NU: f64 = 0.38;
const RHO: f64 = 1300.0;
const M1: [usize; 3] = [12, 2, 8];
const M2: [usize; 3] = [24, 2, 16];
const AXIS: [f64; 3] = [0.0, 0.0, 1.0];
const ORDERS: [u32; 7] = [1, 2, 3, 4, 5, 6, 7];
/// The flap bounds `K_n(e)`, e = r_hub / L = 0.589041 (ADR 1118 arithmetic 2).
const FLAP_BOUND: [f64; 4] = [2.11865, 11.57175, 32.55734, 66.36692];
/// The registered crossing: track 0 with engine order 4 (ADR 1118 arithmetic 4).
const CROSSING_ORDER: u32 = 4;
/// The assumed modal damping ratio (ADR 1118 D4).
const ZETA: f64 = 0.01;
const SECTORS: usize = 7;

/// Measured values against registered limits; every row is printed, the test fails at the end if any missed. A non-finite
/// value is a miss.
struct Checks(Vec<String>);

impl Checks {
    fn new() -> Checks {
        Checks(Vec::new())
    }
    fn holds(&mut self, id: &str, ok: bool, detail: &str) {
        println!("{id}: {} ({detail})", if ok { "met" } else { "MISSED" });
        if !ok {
            self.0.push(format!("{id}: {detail}"));
        }
    }
    fn at_most(&mut self, id: &str, value: f64, limit: f64) {
        let ok = value.is_finite() && value <= limit;
        self.holds(id, ok, &format!("{value:.4e}, limit <= {limit:e}"));
    }
    fn below(&mut self, id: &str, value: f64, limit: f64) {
        let ok = value.is_finite() && value < limit;
        self.holds(id, ok, &format!("{value:.4e}, limit < {limit:e}"));
    }
    fn at_least(&mut self, id: &str, value: f64, limit: f64) {
        let ok = value.is_finite() && value >= limit;
        self.holds(id, ok, &format!("{value:.4e}, limit >= {limit:e}"));
    }
    fn finish(self) {
        assert!(self.0.is_empty(), "missed: {:#?}", self.0);
    }
}

/// The 17 speeds, 0 to 4000 rpm in steps of 250 rpm, rad/s.
fn speeds() -> Vec<f64> {
    (0..=16).map(|j| 250.0 * j as f64 * 2.0 * PI / 60.0).collect()
}

fn material() -> Material {
    Material::isotropic_elastic(E_MOD, NU, RHO, 0.0).unwrap()
}

fn modal_options(modes: usize) -> ModalOptions {
    ModalOptions::new(modes)
        .tolerance(1e-12)
        .residual_test(ResidualTest::Backward)
}

fn rotating_options() -> RotatingOptions {
    RotatingOptions::new(4).modal(modal_options(4))
}

/// The case text of ADR 1118 D1.
fn case_text(div: [usize; 3], speeds: &[f64]) -> String {
    let list = |v: Vec<String>| v.join(", ");
    format!(
        "[mesh]\ngenerator = \"fan_blade\"\ndivisions = [{}]\n\n[materials.pa]\nyoungs_modulus = {E_MOD:?}\n\
         poisson_ratio = {NU:?}\ndensity = {RHO:?}\n\n[constraints.hub]\nset = \"hub\"\ncomponents = [\"x\", \"y\", \"z\"]\n\n\
         [rotating]\naxis = [0.0, 0.0, 1.0]\nspeeds = [{}]\nmodes = 4\ntolerance = 1e-12\nresidual_test = \"backward\"\n\
         orders = [{}]\n",
        list(div.iter().map(|d| d.to_string()).collect()),
        list(speeds.iter().map(|w| format!("{w:?}")).collect()),
        list(ORDERS.iter().map(|k| k.to_string()).collect()),
    )
}

/// Writes the case to `CARGO_TARGET_TMPDIR/f406/<name>/case.toml`, runs it from the file; the table, the report, the dir.
fn run_case(name: &str, div: [usize; 3], speeds: &[f64]) -> (CampbellTable, Value, PathBuf) {
    let dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("f406").join(name);
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("case.toml");
    std::fs::write(&path, case_text(div, speeds)).unwrap();
    let run = run_solid_case_any(&path, Some(&dir)).unwrap_or_else(|e| panic!("{e:?}"));
    let CaseRun::Intermediate(r) = run else {
        panic!("not a run of ADR 0863")
    };
    let IntermediateOutcome::Rotating(table) = &r.outcome else {
        panic!("not a rotating outcome")
    };
    (table.clone(), r.report.clone(), dir)
}

/// The library blade of ADR 1118 D2: M1, the material, every component of `hub` held.
fn lib_blade() -> SolidModel {
    let mut m = SolidModel::new(computer_fan_blade_tet10(&ComputerFan::default(), 0, M1).unwrap());
    m.add_material("all", material()).unwrap();
    for c in 0..3 {
        m.add_constraint(Constraint::displacement("hub", c, 0.0)).unwrap();
    }
    m
}

fn quad(a: &CsrMatrix, x: &[f64]) -> f64 {
    let mut y = vec![0.0; a.n];
    a.matvec(x, &mut y);
    x.iter().zip(&y).map(|(p, q)| p * q).sum()
}

fn dot(a: &[f64], b: &[f64]) -> f64 {
    a.iter().zip(b).map(|(x, y)| x * y).sum()
}

/// The crossings of one track with order `k`, counted by the test (ADR 1118 CB2): a zero of `lambda - k^2 Omega^2` at a
/// speed, or a sign change between two speeds, its root linear in `Omega^2`.
fn count_crossings(speeds: &[f64], lambda: &[Option<f64>], k: u32) -> Vec<f64> {
    let k2 = f64::from(k * k);
    let g: Vec<Option<(f64, f64)>> = (0..speeds.len())
        .map(|j| lambda[j].map(|l| (speeds[j] * speeds[j], l - k2 * speeds[j] * speeds[j])))
        .collect();
    let mut out = Vec::new();
    for j in 0..speeds.len() {
        if let Some((_, 0.0)) = g[j] {
            out.push(speeds[j]);
        }
        if j + 1 < speeds.len() {
            if let (Some((a, ga)), Some((b, gb))) = (g[j], g[j + 1]) {
                if ga * gb < 0.0 {
                    out.push((a - ga * (b - a) / (gb - ga)).sqrt());
                }
            }
        }
    }
    out
}

fn first_frequency(table: &CampbellTable, j: usize) -> f64 {
    table
        .tracks
        .iter()
        .map(|t| t.frequencies[j].unwrap_or(f64::NAN))
        .fold(f64::INFINITY, f64::min)
}

#[test]
fn campbell_blade_from_file() {
    let mut ck = Checks::new();
    let sp = speeds();
    let (table, report, dir) = run_case("blade_m1", M1, &sp);

    // CB1.
    let csv = std::fs::read_to_string(dir.join("campbell.csv")).unwrap_or_default();
    let complete = table
        .tracks
        .iter()
        .all(|t| t.frequencies.iter().all(|f| f.is_some_and(f64::is_finite)));
    ck.holds(
        "CB1 the Campbell table from the file",
        table.speeds.len() == 17
            && table.tracks.len() == 4
            && complete
            && table.losses.is_empty()
            && csv.lines().count() == 18,
        &format!(
            "{} speeds, {} tracks, complete {complete}, {} losses, campbell.csv {} lines",
            table.speeds.len(),
            table.tracks.len(),
            table.losses.len(),
            csv.lines().count()
        ),
    );
    for (t, tr) in table.tracks.iter().enumerate() {
        println!(
            "track {t}: {:.4} Hz at rest, {:.4} Hz at 4000 rpm",
            tr.frequencies[0].unwrap_or(f64::NAN),
            tr.frequencies[16].unwrap_or(f64::NAN)
        );
    }

    // CB2: the report's crossings against the test's own count.
    let listed: Vec<(u64, u64, f64)> = report["campbell"]["crossings"]
        .as_array()
        .map(|a| {
            a.iter()
                .map(|c| {
                    (
                        c["order"].as_u64().unwrap_or(0),
                        c["track"].as_u64().unwrap_or(u64::MAX),
                        c["speed_rad_s"].as_f64().unwrap_or(f64::NAN),
                    )
                })
                .collect()
        })
        .unwrap_or_default();
    let mut counted = Vec::new();
    for k in ORDERS {
        for (t, tr) in table.tracks.iter().enumerate() {
            for w in count_crossings(&table.speeds, &tr.eigenvalues, k) {
                counted.push((u64::from(k), t as u64, w));
            }
        }
    }
    for c in &listed {
        println!(
            "crossing: order {}, track {}, {:.4} rad/s ({:.1} rpm), {:.4} Hz",
            c.0,
            c.1,
            c.2,
            c.2 * 60.0 / (2.0 * PI),
            c.0 as f64 * c.2 / (2.0 * PI)
        );
    }
    let same = listed.len() == counted.len()
        && listed.iter().all(|a| {
            counted
                .iter()
                .any(|b| a.0 == b.0 && a.1 == b.1 && (a.2 - b.2).abs() <= 1e-12 * b.2)
        });
    ck.holds(
        "CB2 every crossing of orders 1 to 7 listed",
        same,
        &format!("{} listed, {} counted", listed.len(), counted.len()),
    );

    // CB3: the bits at rest.
    let lib = lib_blade();
    let rest = modal_analysis(&lib, &modal_options(4)).unwrap();
    let differ = (0..4)
        .filter(|&t| {
            table.tracks.get(t).and_then(|tr| tr.frequencies[0]).map(f64::to_bits)
                != Some(rest.frequencies[t].to_bits())
        })
        .count();
    ck.holds(
        "CB3 frequencies at rest against the library modal analysis (bits)",
        differ == 0,
        &format!("{differ} differ; library {:?} Hz", rest.frequencies),
    );

    // CB4, CB5: the slope at the lowest speed against the Rayleigh quotient, and its bounds.
    let part = RotatingPart::new(&lib, AXIS, [0.0; 3], &rotating_options()).unwrap();
    let w1 = table.speeds[1];
    let mut s_meas0 = f64::NAN;
    for (t, tr) in table.tracks.iter().enumerate() {
        let s_meas = (tr.eigenvalues[1].unwrap_or(f64::NAN) - tr.eigenvalues[0].unwrap_or(f64::NAN)) / (w1 * w1);
        let phi = tr.modes[0].as_deref().unwrap_or(&[]);
        let s_rq = part.slope(phi);
        if t == 0 {
            s_meas0 = s_meas;
        }
        println!("track {t}: S_meas {s_meas:.6}, S_RQ {s_rq:.6}");
        ck.at_most(
            &format!("CB4 track {t} |S_meas - S_RQ| / |S_RQ|"),
            (s_meas - s_rq).abs() / s_rq.abs(),
            1e-2,
        );
        ck.holds(
            &format!("CB5 track {t} -1 <= S_meas <= K_{}(e)", t + 1),
            (-1.0..=FLAP_BOUND[t]).contains(&s_meas),
            &format!("S_meas {s_meas:.6}, bound {}", FLAP_BOUND[t]),
        );
    }

    // CB6: each listed crossing against a direct solve.
    for &(k, t, wc) in &listed {
        let t = t as usize;
        let below = table.speeds.iter().rposition(|&w| w <= wc).unwrap_or(0);
        let prev = table.tracks[t].modes[below].clone().unwrap_or_default();
        let f = match part.modes(wc).unwrap() {
            SpeedModes::Modes(r) => {
                let i = (0..r.modes.len())
                    .max_by(|&a, &b| {
                        mac(part.mass(), &prev, &r.modes[a]).total_cmp(&mac(part.mass(), &prev, &r.modes[b]))
                    })
                    .unwrap();
                r.frequencies[i]
            }
            _ => f64::NAN,
        };
        let want = k as f64 * wc / (2.0 * PI);
        ck.at_most(
            &format!("CB6 order {k} track {t} direct frequency against k Omega / (2 pi)"),
            (f - want).abs() / want,
            1e-2,
        );
    }

    // CB7: M2 against M1 at 4000 rpm.
    let (t2, _, _) = run_case("blade_m2", M2, &sp[16..]);
    let f1 = first_frequency(&table, 16);
    let f2 = first_frequency(&t2, 0);
    let e1 = computer_fan_blade_tet10(&ComputerFan::default(), 0, M1)
        .unwrap()
        .n_elements();
    let e2 = computer_fan_blade_tet10(&ComputerFan::default(), 0, M2)
        .unwrap()
        .n_elements();
    println!("CB7 record: first frequency at 4000 rpm M1 {f1:.6} Hz ({e1} elements), M2 {f2:.6} Hz ({e2} elements)");
    ck.below("CB7 |f(M2)/f(M1) - 1| at 4000 rpm", (f2 / f1 - 1.0).abs(), 5e-2);
    ck.at_least("CB7 elements M2 / M1", e2 as f64 / e1 as f64, 2.0);

    // NC1: the quotient without the spin-softening mass.
    let soft_off = RotatingPart::new(&lib, AXIS, [0.0; 3], &rotating_options().spin_softening(false)).unwrap();
    let s_off = soft_off.slope(table.tracks[0].modes[0].as_deref().unwrap_or(&[]));
    ck.at_least(
        "NC1 |S_RQ without M_perp - S_meas| / |S_meas| track 0",
        (s_off - s_meas0).abs() / s_meas0.abs(),
        5e-2,
    );
    ck.finish();
}

// ------------------------------------------------------------------------------------------------------ the bladed hub

/// The Hex8 hub sector of ADR 1118 D3 about `theta_c`.
fn hub_sector(cf: &ComputerFan, theta_c: f64) -> SolidMesh {
    let a = PI / SECTORS as f64;
    let r0 = cf.r_hub - 0.003;
    let b = hex_box(
        [r0, theta_c - a, cf.hub.z_start],
        [0.003, 2.0 * a, cf.hub.length],
        [2, 12, 16],
    )
    .unwrap();
    let nodes = b
        .nodes()
        .iter()
        .map(|p| [p[0] * p[1].cos(), p[0] * p[1].sin(), p[2]])
        .collect();
    let mut m = SolidMesh::new(nodes).unwrap();
    for blk in b.blocks() {
        m.add_block(blk.kind(), blk.connectivity().to_vec()).unwrap();
    }
    let names: Vec<String> = b.node_set_names().map(String::from).collect();
    for s in names {
        m.add_node_set(&s, b.node_set(&s).unwrap().to_vec()).unwrap();
    }
    let names: Vec<String> = b.element_set_names().map(String::from).collect();
    for s in names {
        m.add_element_set(&s, b.element_set(&s).unwrap().to_vec()).unwrap();
    }
    let names: Vec<String> = b.surface_set_names().map(String::from).collect();
    for s in names {
        m.add_surface_set(&s, b.surface_set(&s).unwrap().to_vec()).unwrap();
    }
    m
}

/// The materials, the bore held, and the tie of the blade roots to the hub's outer surface; the tie's projections.
fn bladed_model(mesh: SolidMesh, cyclic: bool) -> (SolidModel, usize) {
    let mut m = SolidModel::new(mesh);
    m.add_material("hub.all", material()).unwrap();
    m.add_material("blade.all", material()).unwrap();
    for c in 0..3 {
        m.add_constraint(Constraint::displacement("hub.xmin", c, 0.0)).unwrap();
    }
    if cyclic {
        m.add_constraint(Constraint::cyclic("hub.ymin", "hub.ymax", AXIS, [0.0; 3], SECTORS))
            .unwrap();
    }
    let rep = add_tie(
        &mut m,
        "blade.hub",
        "hub.xmax",
        &TieOptions::new(TieMethod::NodeToSurface),
    )
    .unwrap();
    (m, rep.projections.len())
}

/// The sector of ADR 1118 D3 and its set-up row HB0 (whether it holds, and its record).
fn bladed_sector() -> (SolidModel, bool, String) {
    let cf = ComputerFan::default();
    let blade = computer_fan_blade_tet10(&cf, 0, M1).unwrap();
    let root: Vec<usize> = blade.surface_set_nodes("hub").unwrap();
    let th: Vec<f64> = root
        .iter()
        .map(|&n| blade.nodes()[n][1].atan2(blade.nodes()[n][0]))
        .collect();
    let z: Vec<f64> = root.iter().map(|&n| blade.nodes()[n][2]).collect();
    let (t_lo, t_hi) = th
        .iter()
        .fold((f64::INFINITY, f64::NEG_INFINITY), |(a, b), &x| (a.min(x), b.max(x)));
    let (z_lo, z_hi) = z
        .iter()
        .fold((f64::INFINITY, f64::NEG_INFINITY), |(a, b), &x| (a.min(x), b.max(x)));
    let theta_c = 0.5 * (t_lo + t_hi);
    let a = PI / SECTORS as f64;
    let hub = hub_sector(&cf, theta_c);
    let mesh = assemble_parts(&[("hub", &hub), ("blade", &blade)]).unwrap();
    let (sector, projected) = bladed_model(mesh, true);
    let inside = t_hi - t_lo < 2.0 * a && z_lo > cf.hub.z_start && z_hi < cf.hub.z_start + cf.hub.length;
    let detail = format!(
        "theta {t_lo:.5} to {t_hi:.5} rad (sector {:.5}), z {z_lo:.5} to {z_hi:.5} m, {projected} of {} projected",
        2.0 * a,
        root.len()
    );
    (sector, inside && projected == root.len(), detail)
}

#[test]
fn bladed_hub_sector_against_full_rotor() {
    let mut ck = Checks::new();
    let (sector, hb0, detail) = bladed_sector();
    ck.holds(
        "HB0 the root inside the hub sector, every root node projected",
        hb0,
        &detail,
    );

    // Sector frequencies, k = 0 to Z/2.
    let mut harmonics = Vec::new();
    for k in 0..=SECTORS / 2 {
        let h = modal_analysis_harmonic(&sector, &[], k, &modal_options(3)).unwrap();
        println!("k = {k}: {:?} Hz (multiplicity {})", h.frequencies, h.multiplicity);
        harmonics.push(h);
    }
    let f_c = harmonics.iter().map(|h| h.frequencies[2]).fold(f64::INFINITY, f64::min);
    let cut = f_c * (1.0 - 1e-6);
    let mut list: Vec<f64> = Vec::new();
    for h in &harmonics {
        for &f in h.frequencies.iter().filter(|&&f| f < cut) {
            for _ in 0..h.multiplicity {
                list.push(f);
            }
        }
    }
    list.sort_by(f64::total_cmp);
    let n = list.len();

    // The full rotor.
    let fr = full_rotor(&sector).unwrap();
    let (full, _) = bladed_model(fr.mesh().clone(), false);
    println!(
        "full rotor: {} nodes, {} elements, {} equations; {n} sector frequencies below {cut:.6} Hz",
        full.mesh().nodes().len(),
        full.mesh().n_elements(),
        full.dof_map().n_equations()
    );
    let fm: ModalResult = modal_analysis(&full, &modal_options(n + 2)).unwrap();
    println!("full rotor: {:?} Hz", fm.frequencies);
    let worst = (0..n).fold(0.0f64, |s, i| s.max((fm.frequencies[i] - list[i]).abs() / list[i]));
    ck.holds(
        "HB1 the same count below the cut-off",
        fm.frequencies[n] >= cut,
        &format!(
            "full frequency {} is {:.6} Hz, cut-off {cut:.6} Hz",
            n + 1,
            fm.frequencies[n]
        ),
    );
    ck.at_most(
        "HB1 sector against full rotor, largest relative difference",
        worst,
        1e-6,
    );
    ck.finish();
}

/// NC2 of ADR 1118, kept as the record of its miss (amendment 2): the same sector, `k = 0` and `k = 1`, the limit unchanged.
#[test]
#[ignore = "ADR 1118 NC2 known miss: 3.03e-6 against >= 1e-5 (the stiff hub ring barely couples the blades)"]
fn bladed_hub_harmonic_split_known_miss() {
    let mut ck = Checks::new();
    let (sector, _, _) = bladed_sector();
    let f0 = modal_analysis_harmonic(&sector, &[], 0, &modal_options(3)).unwrap();
    let f1 = modal_analysis_harmonic(&sector, &[], 1, &modal_options(3)).unwrap();
    ck.at_least(
        "NC2 first frequency k = 1 against k = 0",
        (f1.frequencies[0] / f0.frequencies[0] - 1.0).abs(),
        1e-5,
    );
    ck.finish();
}

// ------------------------------------------------------------------------------------------- the blade-passing response

/// The weights of the area mean over the Tet10 faces of the set `tip` (corner 0, mid-edge `A/3`), summing to 1.
fn tip_weights(model: &SolidModel) -> Vec<(usize, f64)> {
    let mesh = model.mesh();
    let mut w = Vec::new();
    let mut area = 0.0;
    for f in mesh.surface_set("tip").unwrap() {
        let n = mesh.face_nodes(*f);
        let x = |i: usize| mesh.nodes()[n[i]];
        let (p, q) = (
            [0, 1, 2].map(|c| x(1)[c] - x(0)[c]),
            [0, 1, 2].map(|c| x(2)[c] - x(0)[c]),
        );
        let c = [
            p[1] * q[2] - p[2] * q[1],
            p[2] * q[0] - p[0] * q[2],
            p[0] * q[1] - p[1] * q[0],
        ];
        let af = 0.5 * (c[0] * c[0] + c[1] * c[1] + c[2] * c[2]).sqrt();
        area += af;
        for &m in &n[3..6] {
            w.push((m, af / 3.0));
        }
    }
    w.into_iter().map(|(m, x)| (m, x / area)).collect()
}

/// The amplitude of the complex tip vector of a field `(re, im)` on the model's equations.
fn tip_amplitude(model: &SolidModel, w: &[(usize, f64)], re: &[f64], im: &[f64]) -> f64 {
    let dofs = model.dof_map();
    let mut s = 0.0;
    for c in 0..3 {
        let (mut a, mut b) = (0.0, 0.0);
        for &(n, x) in w {
            let e = dofs.equation(n, c).unwrap();
            a += x * re[e];
            b += x * im[e];
        }
        s += a * a + b * b;
    }
    s.sqrt()
}

/// The response set-up of ADR 1118 D4 at the registered crossing.
struct Response {
    model: SolidModel,
    weights: Vec<(usize, f64)>,
    load: Vec<f64>,
    modes: ModalResult,
    /// `K_eff^-1 F`.
    x0: Vec<f64>,
    /// `x0 - sum_r phi_r phi_r^T F / lambda_r`.
    residual: Vec<f64>,
    omega_c: f64,
}

fn response_setup(ck: &mut Checks) -> Option<Response> {
    let (table, _, _) = run_case("blade_response", M1, &speeds());
    let crossing = table.crossings(CROSSING_ORDER).into_iter().find(|c| c.track == 0);
    ck.holds(
        "BP0 the registered crossing (track 0, order 4) exists",
        crossing.is_some(),
        &format!("{crossing:?}"),
    );
    let omega_c = crossing?.speed;
    let model = lib_blade();
    let part = RotatingPart::new(&model, AXIS, [0.0; 3], &rotating_options()).unwrap();
    let SpeedModes::Modes(mut modes) = part.modes(omega_c).unwrap() else {
        panic!("loss of stiffness at the crossing")
    };
    for phi in &mut modes.modes {
        let s = quad(part.mass(), phi).sqrt();
        phi.iter_mut().for_each(|x| *x /= s);
    }
    let mut loaded = model.clone();
    loaded.add_load(Load::pressure("pressure", 1.0)).unwrap();
    let load = nodal_load_vector(&loaded, &[]).unwrap();
    let keff = part.operator(omega_c);
    let n = keff.n;
    let red = reduce(&keff, &vec![0.0; n], &prescribed_equations(&model, &[]).unwrap()).unwrap();
    let free = red.free().to_vec();
    let ldlt = SkylineLdlt::factor(&red.matrix).unwrap();
    let xf = ldlt.solve(&free.iter().map(|&e| load[e]).collect::<Vec<_>>());
    let mut x0 = vec![0.0; n];
    for (&e, &v) in free.iter().zip(&xf) {
        x0[e] = v;
    }
    let mut residual = x0.clone();
    for (phi, &l) in modes.modes.iter().zip(&modes.eigenvalues) {
        let p = dot(phi, &load) / l;
        residual.iter_mut().zip(phi).for_each(|(r, f)| *r -= p * f);
    }
    println!(
        "crossing: {omega_c:.6} rad/s ({:.2} rpm); rotating modes {:?} Hz",
        omega_c * 60.0 / (2.0 * PI),
        modes.frequencies
    );
    Some(Response {
        weights: tip_weights(&model),
        model,
        load,
        modes,
        x0,
        residual,
        omega_c,
    })
}

impl Response {
    /// The tip amplitude at `omega` with the damping ratio `zeta`: the mode sum of `HarmonicSolver` plus the residual.
    fn tip(&self, omega: f64, zeta: f64) -> f64 {
        let opts = HarmonicOptions::new(ModalDamping::Ratio(zeta)).static_correction(false);
        let basis = ModalBasis::from_result(&self.modes).unwrap();
        let solver = HarmonicSolver::new(&self.model, basis, &opts).unwrap();
        let r = solver
            .response(&HarmonicLoad::real(self.load.clone()).unwrap(), omega)
            .unwrap();
        let re: Vec<f64> = r.re.iter().zip(&self.residual).map(|(a, b)| a + b).collect();
        tip_amplitude(&self.model, &self.weights, &re, &r.im)
    }
    fn omega_1(&self) -> f64 {
        self.modes.eigenvalues[0].sqrt()
    }
    /// `|phi_1,tip| |phi_1^T F| / (2 zeta lambda_1)`.
    fn estimate(&self, zeta: f64) -> f64 {
        let phi = &self.modes.modes[0];
        let zero = vec![0.0; phi.len()];
        tip_amplitude(&self.model, &self.weights, phi, &zero) * dot(phi, &self.load).abs()
            / (2.0 * zeta * self.modes.eigenvalues[0])
    }
}

#[test]
fn blade_passing_resonance() {
    let mut ck = Checks::new();
    if let Some(r) = response_setup(&mut ck) {
        let w = r.omega_1();
        let at = r.tip(w, ZETA);
        let est = r.estimate(ZETA);
        println!(
            "BP1 record: Omega_c {:.6} rad/s, omega_1 {w:.6} rad/s ({:.4} Hz), tip {at:.6e} m, estimate {est:.6e} m",
            r.omega_c,
            w / (2.0 * PI)
        );
        ck.at_most(
            "BP1 tip at resonance against the modal estimate",
            (at / est - 1.0).abs(),
            1e-2,
        );
        let at2 = r.tip(w, 2.0 * ZETA);
        ck.at_least(
            "NC3 the response with zeta = 0.02 against the estimate with 0.01",
            (at2 / est - 1.0).abs(),
            0.3,
        );
    }
    ck.finish();
}

/// BP2 of ADR 1118, kept as the record of its predicted miss (amendment 2); the limit and the assertion unchanged.
#[test]
#[ignore = "ADR 1118 BP2 known miss: 1.0238e-2 against <= 1e-2 (mode 1 alone is amplified by 1/(1 - 0.01) at one tenth of its frequency)"]
fn blade_passing_tenth_frequency_known_miss() {
    let mut ck = Checks::new();
    if let Some(r) = response_setup(&mut ck) {
        let w = r.omega_1() / 10.0;
        let at = r.tip(w, ZETA);
        let zero = vec![0.0; r.x0.len()];
        let st = tip_amplitude(&r.model, &r.weights, &r.x0, &zero);
        println!("BP2 record: tip at omega_1 / 10 {at:.6e} m, static {st:.6e} m");
        ck.at_most(
            "BP2 tip at one tenth of the frequency against the static tip",
            (at / st - 1.0).abs(),
            1e-2,
        );
    }
    ck.finish();
}

#[test]
fn doc_page_states_scope() {
    let mut ck = Checks::new();
    let page =
        std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/../../docs/structural-solver.md")).unwrap();
    let section = page
        .split("## Fan rotor demonstration (F-406, ADR 1118)")
        .nth(1)
        .map(|s| s.split("\n## ").next().unwrap_or(""))
        .unwrap_or("");
    let words = [
        "Coriolis",
        "neglected",
        "assumed",
        "not validated against a measured blade",
    ];
    let missing: Vec<&str> = words.iter().copied().filter(|w| !section.contains(w)).collect();
    ck.holds(
        "DOC1 the page's section states the scope",
        !section.is_empty() && missing.is_empty(),
        &format!("section {} bytes, missing {missing:?}", section.len()),
    );
    ck.finish();
}
