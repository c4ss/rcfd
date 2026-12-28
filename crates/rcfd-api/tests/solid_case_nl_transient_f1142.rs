//! ADR 1002, F-1142: the nonlinear transient study of the solid case file (`[nonlinear]` with `study = "transient"`) and
//! its key `step = "energy_momentum"`. K1 and K2: a case with the key gives the bits of the API run of the spinning bar of
//! ADR 0514 over 50 steps (the run of `rcfd-fem/tests/sa_dg_default_bits.rs`, ADR 0523 B1, copied here unchanged); K3 the
//! method step by the same key (control); K4 the refusals at their key and line; K5 the report, the `.vtu` and the refusal of
//! `run_nonlinear`; B1 and S1 the case files and schemas against the record R0 made on the base 068a0a28 before any library
//! line. Every row is printed with its number and `met` or `MISSED`; a test fails at its end if a row missed.

use rcfd_api::case::Diagnostic;
use rcfd_api::solid_case::{
    intermediate_schema, nonlinear_schema, run_nl_transient, run_nonlinear, run_solid_case_any, schema, CaseRun,
    SolidCase, SolidSetup,
};
use rcfd_fem::builders::hex_box;
use rcfd_fem::constraint::Prescribed;
use rcfd_fem::mass::consistent;
use rcfd_fem::nl_transient::{Integrator as NlIntegrator, NlTransientOptions};
use rcfd_fem::nonlinear::{solve_with, Contribution, DriverExtensions, NewtonOptions};
use rcfd_fem::{Material, SolidModel};
use rcfd_linalg::CsrMatrix;
use serde_json::Value;
use std::f64::consts::PI;
use std::path::{Path, PathBuf};

struct Checks(Vec<String>);

impl Checks {
    fn new() -> Checks {
        Checks(Vec::new())
    }
    fn holds(&mut self, name: &str, ok: bool, detail: &str) {
        println!("{name}: {detail}: {}", if ok { "met" } else { "MISSED" });
        if !ok {
            self.0.push(name.to_string());
        }
    }
    fn finish(self) {
        assert!(self.0.is_empty(), "missed: {:?}", self.0);
    }
}

// ---- the API run of the spinning bar, copied from `rcfd-fem/tests/sa_dg_default_bits.rs` (ADR 0523 B1) ----

/// The digest of ADR 0523 B1: the spinning bar with the energy-momentum step, 50 steps (`sa_dg_default_bits.rs`).
const B3_SPINNING_BAR: u64 = 0x754a_a415_a2c1_ce63;

/// FNV-1a 64 over bytes.
fn digest_bytes<I: IntoIterator<Item = u8>>(bytes: I) -> u64 {
    let mut h: u64 = 0xCBF2_9CE4_8422_2325;
    for b in bytes {
        h ^= u64::from(b);
        h = h.wrapping_mul(0x0000_0100_0000_01B3);
    }
    h
}

fn push_f64(out: &mut Vec<u8>, xs: &[f64]) {
    for x in xs {
        out.extend_from_slice(&x.to_bits().to_le_bytes());
    }
}

const L_BAR: f64 = 1.0;
const B_BAR: f64 = 0.02;
const RHO: f64 = 7850.0;

fn near(a: f64, b: f64) -> bool {
    (a - b).abs() < 1e-9
}

fn slender_mesh() -> rcfd_fem::mesh::SolidMesh {
    hex_box([0.0, -B_BAR / 2.0, -B_BAR / 2.0], [L_BAR, B_BAR, B_BAR], [10, 2, 2]).unwrap()
}

fn soft() -> Material {
    Material::isotropic_elastic(2.0e9, 0.3, RHO, 0.0).unwrap()
}

fn newton() -> NewtonOptions {
    let mut o = NewtonOptions::new(1);
    o.residual_tolerance = 1e-7;
    o
}

/// The end values of a run: the state bytes, the energies and the momenta.
fn tail(it: &NlIntegrator, out: &mut Vec<u8>) {
    out.extend(it.state().unwrap().to_bytes());
    let (p, j) = it.momentum().unwrap();
    push_f64(out, &[it.kinetic_energy().unwrap(), it.strain_energy().unwrap()]);
    push_f64(out, &p);
    push_f64(out, &j);
}

struct Centrifugal {
    m: CsrMatrix,
    offset: Vec<Option<f64>>,
    omega: f64,
}

impl Contribution for Centrifugal {
    fn name(&self) -> &str {
        "centrifugal"
    }
    fn add(
        &self,
        u: &[f64],
        _load_factor: f64,
        force: &mut [f64],
        tangent: &mut Vec<(usize, usize, f64)>,
    ) -> rcfd_fem::Result<()> {
        let w2 = self.omega * self.omega;
        let r: Vec<f64> = (0..u.len()).map(|j| self.offset[j].map_or(0.0, |x| x + u[j])).collect();
        let mut mr = vec![0.0; u.len()];
        self.m.matvec(&r, &mut mr);
        for (f, x) in force.iter_mut().zip(&mr) {
            *f -= w2 * x;
        }
        for i in 0..self.m.n {
            for p in self.m.row_ptr[i]..self.m.row_ptr[i + 1] {
                let j = self.m.col[p];
                if self.offset[j].is_some() {
                    tangent.push((i, j, -w2 * self.m.val[p]));
                }
            }
        }
        Ok(())
    }
    fn in_residual_reference(&self) -> bool {
        true
    }
}

/// The free spinning bar of ADR 0479 D5 started in its steady spin.
fn spinning_bar(options: NlTransientOptions) -> NlIntegrator {
    let omega = 2.0 * PI;
    let centre = [L_BAR / 2.0, 0.0, 0.0];
    let velocity = [0.5, 0.25, 0.1];
    let mut model = SolidModel::new(slender_mesh());
    model.add_material("all", soft()).unwrap();
    let dofs = model.dof_map();
    let nodes = model.mesh().nodes().to_vec();
    let n = dofs.n_equations();
    let mut offset = vec![None; n];
    let mut prescribed = Vec::new();
    for (i, p) in nodes.iter().enumerate() {
        for (comp, off) in [(0, p[0] - centre[0]), (1, p[1] - centre[1])] {
            offset[dofs.equation(i, comp).unwrap()] = Some(off);
        }
        if near(p[0], centre[0]) {
            prescribed.push(Prescribed::new(i, 0, 0.0));
        }
        if near(p[1], 0.0) {
            prescribed.push(Prescribed::new(i, 1, 0.0));
        }
        if near(p[2], 0.0) {
            prescribed.push(Prescribed::new(i, 2, 0.0));
        }
    }
    let spin = Centrifugal {
        m: consistent(&model).unwrap(),
        offset,
        omega,
    };
    let ext = DriverExtensions {
        contributions: vec![&spin],
        step_control: None,
    };
    let steady = solve_with(&model, &prescribed, &[], &NewtonOptions::new(1), ext).unwrap();
    let u0 = steady.result.displacement_values().to_vec();
    let mut v0 = vec![0.0; n];
    for (i, p) in nodes.iter().enumerate() {
        let rx = p[0] + u0[dofs.equation(i, 0).unwrap()] - centre[0];
        let ry = p[1] + u0[dofs.equation(i, 1).unwrap()] - centre[1];
        let w = [-omega * ry + velocity[0], omega * rx + velocity[1], velocity[2]];
        for (comp, wc) in w.iter().enumerate() {
            v0[dofs.equation(i, comp).unwrap()] = *wc;
        }
    }
    let mut it = NlIntegrator::new(&model, &[], &options).unwrap();
    it.start(0.0, &u0, &v0).unwrap();
    it
}

fn api_em() -> NlTransientOptions {
    NlTransientOptions::new(0.01).newton(newton()).energy_momentum()
}

// ---- the case file of D5 ----

/// The spinning bar as a solid case file (ADR 1002 D5).
fn bar_text(step: &str, steps: u64) -> String {
    format!(
        "title = \"spinning bar (ADR 0514)\"\n\n[mesh]\nsource = \"generator\"\ngenerator = \"box\"\nelement = \"hex8\"\n\
         origin = [0.0, -0.01, -0.01]\nlengths = [1.0, 0.02, 0.02]\ndivisions = [10, 2, 2]\n\n[materials.steel]\n\
         element_set = \"all\"\nyoungs_modulus = 2.0e9\npoisson_ratio = 0.3\ndensity = 7850.0\n\n[nonlinear]\n\
         study = \"transient\"\nstep = \"{step}\"\nsteps = {steps}\ntime_step = 0.01\nresidual_tolerance = 1e-7\n\
         initial = \"steady_spin\"\nspin_speed = 6.283185307179586\nspin_origin = [0.5, 0.0, 0.0]\n\
         initial_velocity = [0.5, 0.25, 0.1]\n"
    )
}

fn out_dir(tag: &str) -> PathBuf {
    let d = Path::new(env!("CARGO_TARGET_TMPDIR")).join("f1142").join(tag);
    std::fs::create_dir_all(&d).unwrap();
    d
}

fn setup_of(text: &str) -> Result<SolidSetup, Vec<Diagnostic>> {
    SolidCase::parse_toml_in(text, &out_dir("parse"))?.build()
}

fn end_bytes(it: &NlIntegrator) -> Vec<u8> {
    let mut out = Vec::new();
    tail(it, &mut out);
    out
}

fn differing(a: &[u8], b: &[u8]) -> usize {
    a.iter().zip(b).filter(|(x, y)| x != y).count() + a.len().abs_diff(b.len())
}

/// The case of D5 with `[output]`, written to a file and run by `run_solid_case_any`.
fn file_run(tag: &str) -> Result<CaseRun, Vec<Diagnostic>> {
    let dir = out_dir(tag);
    let path = dir.join("bar.toml");
    let text = format!(
        "{}\n[output]\nvtu = \"bar.vtu\"\nreport = \"bar.json\"\n",
        bar_text("energy_momentum", 50)
    );
    std::fs::write(&path, text).unwrap();
    run_solid_case_any(&path, Some(&dir))
}

#[test]
fn k1_case_reproduces_the_api_run() {
    let mut c = Checks::new();
    let mut api = spinning_bar(api_em());
    api.run(50).unwrap();
    let want = end_bytes(&api);
    match file_run("k1") {
        Ok(CaseRun::NlTransient(run)) => {
            let same_options = run.setup.nl_transient.as_ref().map(|s| s.options == api_em());
            println!("K1 set-up: options equal to the API run's: {same_options:?}");
            let got = end_bytes(&run.integrator);
            let d = differing(&got, &want);
            c.holds(
                "K1 end state, energies and momenta after 50 steps",
                d == 0,
                &format!("{d} of {} bytes differ (limit 0)", want.len()),
            );
        }
        Ok(_) => c.holds("K1", false, "not a nonlinear transient run"),
        Err(e) => c.holds("K1", false, &format!("refused: {e:?}")),
    }
    c.finish();
}

#[test]
fn k2_case_digest_is_the_recorded_api_digest() {
    let mut c = Checks::new();
    let mut out = Vec::new();
    let mut it = spinning_bar(api_em());
    for _ in 0..5 {
        it.run(10).unwrap();
        out.extend(it.state().unwrap().to_bytes());
    }
    tail(&it, &mut out);
    let api = digest_bytes(out);
    let mut out = Vec::new();
    let mut ok = true;
    for steps in [10, 20, 30, 40, 50] {
        match setup_of(&bar_text("energy_momentum", steps)).and_then(run_nl_transient) {
            Ok(run) => {
                out.extend(run.integrator.state().unwrap().to_bytes());
                if steps == 50 {
                    tail(&run.integrator, &mut out);
                }
            }
            Err(e) => {
                println!("K2 steps {steps} refused: {e:?}");
                ok = false;
            }
        }
    }
    let case = digest_bytes(out);
    c.holds(
        "K2 case digest",
        ok && case == api && case == B3_SPINNING_BAR,
        &format!("case {case:#018x}, API {api:#018x}, ADR 0523 B1 {B3_SPINNING_BAR:#018x} (limit all equal)"),
    );
    c.finish();
}

#[test]
fn k3_method_step_by_the_key() {
    let mut c = Checks::new();
    let mut api = spinning_bar(NlTransientOptions::new(0.01).newton(newton()));
    api.run(50).unwrap();
    let want = end_bytes(&api);
    let mut em = spinning_bar(api_em());
    em.run(50).unwrap();
    let em = end_bytes(&em);
    match setup_of(&bar_text("method", 50)).and_then(run_nl_transient) {
        Ok(run) => {
            let got = end_bytes(&run.integrator);
            let d = differing(&got, &want);
            let e = differing(&got, &em);
            c.holds(
                "K3 method step equals the API method run",
                d == 0,
                &format!("{d} bytes differ (limit 0)"),
            );
            c.holds(
                "K3 method step differs from the energy-momentum run",
                e > 0,
                &format!("{e} bytes differ (limit above 0)"),
            );
        }
        Err(e) => c.holds("K3", false, &format!("refused: {e:?}")),
    }
    c.finish();
}

/// The line of the first line of `text` that starts with `marker`.
fn line_of_marker(text: &str, marker: &str) -> Option<usize> {
    text.lines()
        .position(|l| l.trim_start().starts_with(marker))
        .map(|i| i + 1)
}

#[test]
fn k4_refusals_at_the_key() {
    let mut c = Checks::new();
    let base = bar_text("energy_momentum", 5);
    let static_base = "title = \"s\"\n\n[mesh]\nsource = \"generator\"\ngenerator = \"box\"\nelement = \"hex8\"\n\
                       lengths = [1.0, 0.1, 0.1]\ndivisions = [4, 1, 1]\n\n[materials.m]\nyoungs_modulus = 2.0e9\n\
                       poisson_ratio = 0.3\ndensity = 7850.0\n\n[nonlinear]\nsteps = 2\n"
        .to_string();
    let add_static = |extra: &str| format!("{static_base}{extra}\n");
    let set = |from: &str, to: &str| {
        assert!(base.contains(from), "{from}");
        base.replace(from, to)
    };
    let constraint = format!(
        "{base}\n[node_sets.end]\nbox_min = [-1.0, -1.0, -1.0]\nbox_max = [0.0, 1.0, 1.0]\n\n\
         [constraints.end]\nset = \"end\"\ncomponents = [\"x\"]\n"
    );
    let load = format!("{base}\n[loads.g]\nkind = \"gravity\"\nacceleration = [0.0, 0.0, -9.81]\n");
    // (text, key of the diagnostic, marker of the line: the key's own line or the header where the key is absent)
    let rows: Vec<(String, &str, &str)> = vec![
        (add_static("step = \"energy_momentum\""), "nonlinear.step", "step ="),
        (add_static("time_step = 0.01"), "nonlinear.time_step", "time_step"),
        (
            add_static("initial = \"steady_spin\""),
            "nonlinear.initial",
            "initial =",
        ),
        (
            add_static("spin_origin = [0.5, 0.0, 0.0]"),
            "nonlinear.spin_origin",
            "spin_origin",
        ),
        (set("time_step = 0.01\n", ""), "nonlinear.time_step", "[nonlinear]"),
        (
            set("time_step = 0.01", "time_step = 0.0"),
            "nonlinear.time_step",
            "time_step",
        ),
        (
            set("spin_origin = [0.5, 0.0, 0.0]", "spin_origin = [0.5, 0.0]"),
            "nonlinear.spin_origin",
            "spin_origin",
        ),
        (
            set(
                "initial_velocity = [0.5, 0.25, 0.1]",
                "initial_velocity = [0.5, 0.25, 0.1, 0.0]",
            ),
            "nonlinear.initial_velocity",
            "initial_velocity",
        ),
        (
            set("spin_speed = 6.283185307179586\n", ""),
            "nonlinear.spin_speed",
            "[nonlinear]",
        ),
        (constraint, "nonlinear.initial", "initial ="),
        (load, "nonlinear.initial", "initial ="),
    ];
    let mut met = 0;
    for (i, (text, path, marker)) in rows.iter().enumerate() {
        let line = line_of_marker(text, marker);
        let d = match SolidCase::parse_toml_in(text, &out_dir("k4")) {
            Ok(_) => Vec::new(),
            Err(d) => d,
        };
        let ok = d.iter().any(|x| x.path == *path && x.line == line);
        met += usize::from(ok);
        println!(
            "K4 row {}: want {path} at line {line:?}; got {:?}: {}",
            i + 1,
            d.iter()
                .map(|x| format!("{} {:?} {}", x.path, x.line, x.message))
                .collect::<Vec<_>>(),
            if ok { "met" } else { "MISSED" }
        );
    }
    c.holds(
        "K4 refusals",
        met == rows.len(),
        &format!("{met} of {} (limit 11 of 11)", rows.len()),
    );
    c.finish();
}

#[test]
fn k5_report_vtu_and_static_refusal() {
    let mut c = Checks::new();
    match file_run("k5") {
        Ok(CaseRun::NlTransient(run)) => {
            let r = &run.report;
            let keys = [
                "format",
                "title",
                "mesh",
                "analysis",
                "unknowns",
                "study",
                "solver",
                "start",
                "end",
                "increments",
                "outputs",
            ];
            let it = &run.integrator;
            let (p, j) = it.momentum().unwrap();
            let end = &r["end"];
            let same_end = end["kinetic_energy"].as_f64() == Some(it.kinetic_energy().unwrap())
                && end["strain_energy"].as_f64() == Some(it.strain_energy().unwrap())
                && end["momentum"] == serde_json::json!(p)
                && end["angular_momentum"] == serde_json::json!(j)
                && end["time"].as_f64() == Some(it.time().unwrap());
            let ok = keys.iter().all(|k| r.get(*k).is_some())
                && r["analysis"] == "nonlinear_transient"
                && r["study"]["step"] == "energy_momentum"
                && r["increments"].as_array().map(Vec::len) == Some(50)
                && same_end;
            c.holds(
                "K5 report",
                ok,
                &format!(
                    "keys {:?}, end equal {same_end}",
                    r.as_object().map(|m| m.keys().cloned().collect::<Vec<_>>())
                ),
            );
            let vtu = std::fs::read_to_string(out_dir("k5").join("bar.vtu")).unwrap_or_default();
            c.holds(
                "K5 vtu",
                vtu.contains("Name=\"displacement\"") && vtu.contains("Name=\"velocity\""),
                "the point arrays displacement and velocity",
            );
            match run_nonlinear(run.setup.clone()) {
                Err(d) => c.holds(
                    "K5 run_nonlinear refused",
                    d.iter().any(|x| x.path == "nonlinear.study"),
                    &format!("{d:?}"),
                ),
                Ok(_) => c.holds("K5 run_nonlinear refused", false, "accepted"),
            }
        }
        Ok(_) => c.holds("K5", false, "not a nonlinear transient run"),
        Err(e) => c.holds("K5", false, &format!("refused: {e:?}")),
    }
    c.finish();
}

// ---- B1 and S1 against the record R0 of the base 068a0a28 ----

fn fnv(bytes: impl IntoIterator<Item = u8>) -> u64 {
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    for b in bytes {
        h ^= u64::from(b);
        h = h.wrapping_mul(0x0000_0100_0000_01b3);
    }
    h
}

const NEW_KEYS: [&str; 7] = [
    "study",
    "step",
    "time_step",
    "initial",
    "spin_speed",
    "spin_origin",
    "initial_velocity",
];

/// R0: the digests of the 34 case files (report without `outputs`, other files), printed by B1 on a `git archive` copy of
/// 068a0a28 before any library line of F-1142 (`f1142-nonlinear-transient-case-key-scratch/r0.log`).
const R0_FILES: [(&str, &str, [u64; 2]); 34] = [
    ("solid_cases", "bar_hex8", [0x71d9853df694dc18, 0x8768e683116457a9]),
    (
        "solid_cases",
        "box_exact_bounds",
        [0xc7825639084ee23f, 0xe6eef6a7466fe599],
    ),
    (
        "solid_cases",
        "cantilever_f381_hex8",
        [0x26001aecd0e30e80, 0xe6eef6a7466fe599],
    ),
    (
        "solid_cases",
        "cantilever_hex8",
        [0x7f75b31da515730f, 0x03d6666f4abe98b2],
    ),
    (
        "solid_cases",
        "cantilever_tet10",
        [0x1606c37ced5fd0bd, 0xcdf4cbb6f54e636b],
    ),
    (
        "solid_cases",
        "cantilever_tet10_amg",
        [0xc375f1ca5c8249e0, 0x0000000000000000],
    ),
    (
        "solid_cases",
        "cantilever_tet10_amg_1e8",
        [0xe836549e332e5c5a, 0x9cadc6fd22673639],
    ),
    ("solid_cases", "gmsh_uniaxial", [0xadc90d29e14e9994, 0xaa42e24872ef0ea8]),
    (
        "solid_cases",
        "gmsh_uniaxial_v22",
        [0xf95c618169205855, 0x755a552e375fa0a3],
    ),
    (
        "solid_cases_si",
        "buckling_column",
        [0xad9f55c3802f6c30, 0x8ef9a1e1d83b2877],
    ),
    (
        "solid_cases_si",
        "coriolis_block",
        [0x8ff46f22d229f826, 0x9494f3c4034ca032],
    ),
    (
        "solid_cases_si",
        "creep_arrhenius_cube",
        [0x5a4c584fa11b979c, 0x031fa60793788f5b],
    ),
    (
        "solid_cases_si",
        "creep_rotating_bar",
        [0x486a1826480de797, 0xe230db3649718848],
    ),
    (
        "solid_cases_si",
        "cyclic_ring",
        [0x8ef1a8e51cc3d791, 0xcbf29ce484222325],
    ),
    (
        "solid_cases_si",
        "direct_harmonic_bar",
        [0x332e816d35add262, 0xed5010abf4bd4d1f],
    ),
    (
        "solid_cases_si",
        "fatigue_cantilever",
        [0xa78507242fb81f25, 0x71b01f757308f195],
    ),
    (
        "solid_cases_si",
        "harmonic_bar_mode",
        [0xf65c5688c933a331, 0x0f6e20c360183a24],
    ),
    (
        "solid_cases_si",
        "harmonic_bar_tip",
        [0xedcaf780cb9a76d5, 0x1377278bea7520e6],
    ),
    (
        "solid_cases_si",
        "incompatible_cantilever",
        [0x53c3d2bdfccce645, 0x750e02e6f5da8a5c],
    ),
    (
        "solid_cases_si",
        "nonlinear_block8",
        [0xc6c8a1f2f2b729ee, 0xb1e3d98ee4ff3158],
    ),
    (
        "solid_cases_si",
        "nonlinear_tolerances",
        [0xf8a78d224b154056, 0x2106330d44950fc1],
    ),
    (
        "solid_cases_si",
        "ortho_off_axis_30",
        [0x305f0ad27ff56beb, 0x79ff8725dcc0d7f6],
    ),
    (
        "solid_cases_si",
        "prestressed_beam_compression",
        [0xcf5d9a7e3faae6c6, 0x4ab749bdb4c0a99a],
    ),
    (
        "solid_cases_si",
        "prestressed_beam_rest",
        [0x0b477f7da49d84d5, 0x06b5f4e9f3dfba29],
    ),
    (
        "solid_cases_si",
        "prestressed_beam_tension",
        [0xcb620c7536b41f65, 0x0cc7276ae6cacbdf],
    ),
    (
        "solid_cases_si",
        "random_bar_force",
        [0xf4c0e69b28005d26, 0xcbf29ce484222325],
    ),
    ("solid_cases_si", "rigid_end", [0x2c02193ad12e0aae, 0x278ad86a46a637a2]),
    (
        "solid_cases_si",
        "rotating_bar",
        [0x50e2e380e429fd07, 0xfde35fbb90b32b41],
    ),
    (
        "solid_cases_si",
        "rotating_bar_full",
        [0x712f1e6a09744fe9, 0x96daf417b10a3ae2],
    ),
    (
        "solid_cases_si",
        "skew_roller",
        [0xbcc6f7e5a2440a06, 0xa0095af629ddb0ea],
    ),
    ("solid_cases_si", "spring_bar", [0x0c0f552a0608f928, 0xa4f77741f3dadc20]),
    (
        "solid_cases_si",
        "transient_bar",
        [0xdd368854a166aba7, 0x25c60e9913afc2c0],
    ),
    (
        "solid_cases_si",
        "transient_bar_fine",
        [0x1ea51d8c7f1feaa9, 0x83760a19a45060fa],
    ),
    (
        "solid_cases_si",
        "visco_relaxation_cube",
        [0x0de80f730b4fa3aa, 0x2cc79f4d67029df3],
    ),
];

/// R0: the digests of `schema()`, `intermediate_schema()` and `nonlinear_schema()` (without the keys, which R0 did not have).
const R0_SCHEMAS: [u64; 3] = [0xbfcd9be18dfa0856, 0xaeaf4948b34f74fa, 0x244897efaf88c26c]; // with `surface_force` (ADR 1700)

/// R0: the whole `nonlinear_schema()` of the base, printed for the lead.
const R0_NONLINEAR_WHOLE: u64 = 0x8deda5eb44dc1225;

fn report_and_written(run: &CaseRun) -> (Value, Vec<PathBuf>) {
    match run {
        CaseRun::Solid(r) => (r.report.clone(), r.written.clone()),
        CaseRun::Superelements(r) => (r.report.clone(), r.written.clone()),
        CaseRun::Reduction(r) => (r.report.clone(), r.written.clone()),
        CaseRun::Intermediate(r) => (r.report.clone(), r.written.clone()),
        CaseRun::Dynamic(r) => (r.report.clone(), r.written.clone()),
        CaseRun::Nonlinear(r) => (r.report.clone(), r.written.clone()),
        CaseRun::Advanced(r) => (r.report.clone(), r.written.clone()),
        CaseRun::Part2(r) => (r.report.clone(), r.written.clone()),
        _ => panic!("a run of a kind this record does not know"),
    }
}

fn digests(folder: &str, name: &str) -> [u64; 2] {
    let file = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests")
        .join(folder)
        .join(format!("{name}.toml"));
    let dir = out_dir(&format!("b1-{folder}-{name}"));
    let run = match run_solid_case_any(&file, Some(&dir)) {
        Ok(run) => run,
        Err(e) => {
            let text: Vec<String> = e
                .iter()
                .map(|d| format!("{} | {:?} | {}", d.path, d.line, d.message))
                .collect();
            println!("B1 {folder}/{name} is refused: {text:?}");
            return [fnv(text.join("; ").bytes()), 0];
        }
    };
    let (mut report, written) = report_and_written(&run);
    if let Value::Object(m) = &mut report {
        m.remove("outputs");
    }
    let r = fnv(serde_json::to_string(&report).unwrap().into_bytes());
    let mut files = Vec::new();
    for p in &written {
        if p.extension().is_some_and(|e| e == "json") {
            continue;
        }
        files.extend(std::fs::read(p).unwrap());
    }
    [r, fnv(files)]
}

#[test]
fn b1_case_files_keep_their_bits() {
    let mut c = Checks::new();
    let mut equal = 0;
    for (folder, name, want) in R0_FILES {
        let got = digests(folder, name);
        let n = (0..2).filter(|&k| got[k] == want[k]).count();
        equal += n;
        println!(
            "B1 {folder}/{name}: [{:#018x}, {:#018x}], {n} of 2 equal R0",
            got[0], got[1]
        );
    }
    c.holds(
        "B1",
        equal == 68,
        &format!("{equal} of 68 digests equal R0 (limit 68 of 68)"),
    );
    c.finish();
}

fn digest_of(v: &Value) -> u64 {
    fnv(serde_json::to_string(v).unwrap().into_bytes())
}

#[test]
fn s1_schemas_gain_only_the_new_keys() {
    let mut c = Checks::new();
    let mut nl = nonlinear_schema().to_json_schema();
    let whole = digest_of(&nl);
    let item = &mut nl["properties"]["nonlinear"];
    for k in NEW_KEYS {
        if let Some(p) = item["properties"].as_object_mut() {
            p.remove(k);
        }
        if let Some(r) = item.get_mut("required").and_then(Value::as_array_mut) {
            r.retain(|x| x != k);
        }
    }
    let got = [
        digest_of(&schema().to_json_schema()),
        digest_of(&intermediate_schema().to_json_schema()),
        digest_of(&nl),
    ];
    let n = (0..3).filter(|&k| got[k] == R0_SCHEMAS[k]).count();
    c.holds(
        "S1",
        n == 3,
        &format!(
            "[{:#018x}, {:#018x}, {:#018x}] against R0 {:#018x?}: {n} of 3 equal (limit 3 of 3); whole nonlinear_schema \
             now {whole:#018x} (R0 {:#018x})",
            got[0], got[1], got[2], R0_SCHEMAS, R0_NONLINEAR_WHOLE
        ),
    );
    c.finish();
}
