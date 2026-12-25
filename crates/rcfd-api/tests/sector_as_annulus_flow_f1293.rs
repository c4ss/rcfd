//! F-1293 (ADR 1357): a sliding sector with `[mesh.sliding] sector_as_annulus = true` against the full annulus. O (G1, G2, KC): the
//! order case of ADR 1341 with the settings that a case makes, since a case file cannot start the rotor there with BDF2. D (D0 to D3,
//! U): both runs whole from case files, on a second mesh at a tenth of the viscosity. S (DS, KK): the same with a rotor that stops and
//! starts. W1, W2, W4, W5 (amendments 1 and 3): the warning `SV304`. Limits as registered in ADR 1357 before this file existed; every number is printed before its assertion.

use rcfd_api::case::Case;
use rcfd_api::rules::{check_case, Severity};
use rcfd_api::schema::CONVECTION_SCHEMES;
use rcfd_api::sim::Simulation;
use rcfd_api::validate_case::{validate, Input};
use rcfd_core::vec3::{self, Vec3};
use rcfd_fv::bc::FixedValue;
use rcfd_fv::convection::ConvScheme;
use rcfd_fv::motion_mesh::{step_explicit, Prescribed, SlidingJoin, SlidingPair};
use rcfd_fv::pimple::closure::{SlidingClosure, SlidingMove};
use rcfd_fv::pimple::{PimpleSettings, PimpleSolver};
use rcfd_fv::{FvGeometry, Profile, ScalarField, VectorField};
use rcfd_linalg::SolveControl;
use rcfd_mesh::gen::{annulus_sector, cylinder_ogrid, Grading};
use rcfd_mesh::sliding::SlidingInterface;
use rcfd_mesh::sliding_periodic::PeriodicSlidingInterface;
use rcfd_turb::model::SstModel;
use rcfd_turb::{KEpsilonVariant, MixingProfile, ModelContext, SLimiter, SaWallMode, TurbulenceModel, WallTreatment};
use std::f64::consts::TAU;
use std::sync::{Arc, Mutex};

const Z: Vec3 = [0.0, 0.0, 1.0];
const OMEGA: f64 = 2.0;
const LIMIT: f64 = 1e-8;

fn met(id: &str, ok: bool, what: String) -> bool {
    println!("{id}: {what} -> {}", if ok { "met" } else { "MISSED" });
    ok
}

/// NaN counts as infinite.
fn worst(m: &mut f64, x: f64) {
    *m = if x.is_nan() { f64::INFINITY } else { m.max(x) };
}

fn turned(x: Vec3, a: f64) -> Vec3 {
    let (s, c) = a.sin_cos();
    [c * x[0] - s * x[1], s * x[0] + c * x[1], x[2]]
}

/// The `n` images of every cell of the sector `a` on the annulus `b` (D0: one to one, `1e-9` in place).
fn images(a: &FvGeometry, b: &FvGeometry, n: usize) -> Vec<Vec<usize>> {
    let (ca, cb) = (a.mesh.cell_centres(), b.mesh.cell_centres());
    let mut taken = vec![false; cb.len()];
    let mut of = |x: &Vec3| -> Vec<usize> {
        let one = |i: usize| {
            let y = turned(*x, i as f64 * TAU / n as f64);
            let far = |d: usize| vec3::norm(vec3::sub(cb[d], y));
            let d = (0..cb.len()).min_by(|p, q| far(*p).total_cmp(&far(*q))).unwrap();
            assert!(far(d) <= 1e-9, "D0: the cells do not match");
            d
        };
        let to: Vec<usize> = (0..n).map(one).collect();
        for d in &to {
            assert!(!taken[*d], "D0: two cells on one");
            taken[*d] = true;
        }
        to
    };
    let map = ca.iter().map(&mut of).collect();
    assert!(taken.iter().all(|t| *t), "D0: cells of the annulus without a partner");
    map
}

/// The largest difference in velocity between the sector and its images.
fn apart(ua: &[Vec3], ub: &[Vec3], map: &[Vec<usize>]) -> f64 {
    let mut most = 0.0;
    for (c, to) in map.iter().enumerate() {
        for (i, d) in to.iter().enumerate() {
            let u = turned(ua[c], i as f64 * TAU / to.len() as f64);
            worst(&mut most, vec3::norm(vec3::sub(u, ub[*d])));
        }
    }
    most
}

/// The largest difference of a scalar over its largest value.
fn scalar_apart(a: &[f64], b: &[f64], map: &[Vec<usize>]) -> f64 {
    let (mut most, mut top) = (0.0, 0.0);
    for (c, to) in map.iter().enumerate() {
        for d in to {
            worst(&mut most, (a[c] - b[*d]).abs());
            worst(&mut top, b[*d].abs());
        }
    }
    most / top
}

// ---------------------------------------------------------------- the case files

/// A case of a pair: the rotor's and the stator's cells around the whole annulus and across, the sectors in a turn, `nu`.
struct Set {
    around: [usize; 2],
    across: [usize; 2],
    sectors: usize,
    nu: f64,
    /// Times the start's stream function; the start has this many waves around.
    waves: usize,
}

/// ADR 1341's order case.
const ORDER: Set = Set {
    around: [144, 120],
    across: [8, 8],
    sectors: 3,
    nu: 0.01,
    waves: 3,
};
/// The second mesh and Reynolds number.
const SECOND: Set = Set {
    around: [180, 132],
    across: [12, 10],
    sectors: 6,
    nu: 0.001,
    waves: 6,
};
/// The node pattern of `SECOND` repeats every `TAU / 1980`; the rotor turns 6.382 of them in a step.
const DT: f64 = 6.382 * TAU / 1980.0 / OMEGA;
const STEPS: usize = 60;

/// What a case has beside its set-up.
#[derive(Clone, Copy)]
struct Has<'a> {
    sst: bool,
    /// The keys of `[mesh.sliding]` and the tables behind them.
    turn: &'a str,
    /// The solver lines in front.
    solver: &'a str,
    /// The tables at the end.
    more: &'a str,
}

const BDF2: &str = "time_scheme = \"bdf2\"\nalgorithm = \"pimple\"\nn_outer = 3\nconvection = \"central\"\nnon_orthogonal_correctors = 2\n";
const EULER: &str = "time_scheme = \"euler\"\nalgorithm = \"pimple\"\nn_outer = 3\nconvection = \"central\"\nnon_orthogonal_correctors = 2\n";
const TURNING: &str = "angular_velocity = 2.0\n";
const PLAIN: Has = Has {
    sst: false,
    turn: TURNING,
    solver: BDF2,
    more: "",
};

#[derive(Clone, Copy, PartialEq)]
enum Pair {
    Annulus,
    /// The implicit partner, without the key.
    Sector,
    /// With the key.
    Key,
}

/// The start of ADR 1341: the flow between the turning wall and the wall at rest, and waves of the stream function
/// `c (r^2 - 1)^2 (4 - r^2)^2 sin m theta` with `m c = 0.09`.
fn start(waves: usize) -> String {
    let c = 0.09 / waves as f64;
    let q = "((R^2 - 1) * (4 - R^2))";
    let ur = format!("(0.09 * {q}^2 / R * cos({waves} * T))");
    let ut = format!(
        "(2 * (4 / (3 * R) - R / 3) - {:?} * {q} * R * (5 - 2 * R^2) * sin({waves} * T))",
        4.0 * c
    );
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

fn text(set: &Set, pair: Pair, has: Has) -> String {
    let sector = pair != Pair::Annulus;
    let [nx, nx_right] = set.around.map(|n| if sector { n / set.sectors } else { n });
    let generator = if sector {
        format!(
            "generator = \"annulus_3d_sector_cylindrical_interface\"\nsector_angle = {:?}",
            360.0 / set.sectors as f64
        )
    } else {
        "generator = \"annulus_3d_cylindrical_interface\"".into()
    };
    let key = if pair == Pair::Key {
        "sector_as_annulus = true\n"
    } else {
        ""
    };
    let partner = if sector {
        "periodic_partner = \"implicit\"\n"
    } else {
        ""
    };
    let model = match (has.sst, sector) {
        (false, _) => "",
        (true, false) => SST,
        (true, true) => SST_PAIR,
    };
    let [ny, ny_right] = set.across;
    format!(
        r#"[mesh]
{generator}
nx = {nx}
nx_right = {nx_right}
ny = {ny}
ny_right = {ny_right}
nz = 1
nz_right = 1
r_in = 1.0
r_interface = 1.5
r_out = 2.0
lz = 0.1
[mesh.sliding]
{key}{}[physics]
nu = {:?}
[initial]
{}{model}[boundaries.inner]
velocity = "fixed"
[boundaries.outer]
velocity = "fixed"
[boundaries.zmin]
velocity = "symmetry"
[boundaries.zmax]
velocity = "symmetry"
[solver]
{partner}{}momentum_rel_tol = 1e-13
pressure_rel_tol = 1e-13
pressure_abs_tol = 1e-16
momentum_max_iter = 5000
pressure_max_iter = 5000
dt = {DT:?}
end_time = 1000.0
{}"#,
        has.turn,
        set.nu,
        start(set.waves),
        has.solver,
        has.more
    )
}

const SST: &str =
    "[turbulence]\nmodel = \"k_omega_sst\"\nk_initial = 0.01\nomega_initial = 5.0\nwall_omega = \"automatic\"\n";
/// ADR 1357 D5: the seam's diffusivity as an internal face has it.
const SST_PAIR: &str = "[turbulence]\nmodel = \"k_omega_sst\"\nk_initial = 0.01\nomega_initial = 5.0\nwall_omega = \"automatic\"\n[turbulence.periodic_seam]\ndiffusivity = \"pair\"\n";

fn build(text: &str) -> Simulation {
    let case = Case::parse_toml(text).unwrap_or_else(|d| panic!("{d:#?}\n{text}"));
    let mut s = Simulation::new(&case).unwrap_or_else(|d| panic!("{d:#?}\n{text}"));
    if let Some(m) = s.turbulence_model_mut() {
        m.set_option("linear_tolerance", "1e-14").unwrap();
    }
    s
}

/// The largest differences of a sector run and the annulus's over the steps: the velocity over the rotor wall's speed; the
/// pressure less its mean, k and omega, each over its largest value.
#[derive(Default, Debug)]
struct Gap {
    u: f64,
    p: f64,
    turbulence: Vec<f64>,
}

/// Numbers for a printed line.
fn sci(v: &[f64]) -> String {
    let all: Vec<String> = v.iter().map(|x| format!("{x:.3e}")).collect();
    format!("[{}]", all.join(", "))
}

fn less_mean(s: &PimpleSolver) -> Vec<f64> {
    let v = s.geom.mesh.cell_volumes();
    let mean = s.p.values.iter().zip(v).map(|(p, v)| p * v).sum::<f64>() / v.iter().sum::<f64>();
    s.p.values.iter().map(|p| p - mean).collect()
}

fn gap(sector: &mut Simulation, annulus: &mut Simulation, n: usize, steps: usize) -> Gap {
    let mut out = Gap::default();
    let start = {
        let (a, b) = (sector.pimple_solver().unwrap(), annulus.pimple_solver().unwrap());
        apart(&a.u.values, &b.u.values, &images(&a.geom, &b.geom, n))
    };
    assert!(start <= 1e-12, "D0: the starts differ by {start:e}");
    for _ in 0..steps {
        for s in [&mut *sector, &mut *annulus] {
            s.step();
            assert!(s.failure().is_none(), "{:?}", s.failure());
        }
        let (a, b) = (sector.pimple_solver().unwrap(), annulus.pimple_solver().unwrap());
        let map = images(&a.geom, &b.geom, n);
        worst(&mut out.u, apart(&a.u.values, &b.u.values, &map) / OMEGA);
        worst(&mut out.p, scalar_apart(&less_mean(a), &less_mean(b), &map));
        let now: Vec<f64> = ["k", "omega"]
            .iter()
            .filter_map(|q| Some(scalar_apart(&sector.field(q).ok()?, &annulus.field(q).ok()?, &map)))
            .collect();
        out.turbulence.resize(now.len(), 0.0);
        out.turbulence.iter_mut().zip(now).for_each(|(m, x)| worst(m, x));
    }
    out
}

/// The second set-up with `has`, by case files alone.
fn second(pair: Pair, has: Has, steps: usize) -> Gap {
    let mut sector = build(&text(&SECOND, pair, has));
    let mut annulus = build(&text(&SECOND, Pair::Annulus, has));
    gap(&mut sector, &mut annulus, SECOND.sectors, steps)
}

#[test]
fn d_the_sector_with_the_key_is_the_annulus_on_a_second_mesh_and_reynolds_number() {
    let mut ok = true;
    for sst in [false, true] {
        let has = Has { sst, ..PLAIN };
        let with = second(Pair::Key, has, STEPS);
        let without = second(Pair::Sector, has, STEPS);
        assert_eq!(with.turbulence.len(), if sst { 2 } else { 0 });
        ok &= met(
            "D1",
            with.u <= LIMIT && with.turbulence.iter().all(|x| *x <= LIMIT),
            format!(
                "SST {sst}: G {:.3e}, k and omega {} (1e-8 each)",
                with.u,
                sci(&with.turbulence)
            ),
        );
        ok &= met(
            "D2",
            without.u > LIMIT,
            format!(
                "SST {sst}, without the key: G {:.3e} (more than 1e-8), k and omega {}",
                without.u,
                sci(&without.turbulence)
            ),
        );
        println!(
            "D3 SST {sst}: pressure {:.3e} with the key, {:.3e} without (recorded)",
            with.p, without.p
        );
    }
    assert!(ok);
}

/// Ten steps turning at 2 rad/s, ten at rest, then turning again.
fn stop_and_start() -> String {
    let (a, b) = (10.0 * DT, 20.0 * DT);
    format!("motion = \"rotor\"\n[motions.rotor]\nkind = \"prescribed\"\nregion = \"rotor\"\naxis = [0.0, 0.0, 1.0]\nangle_expression = \"2 * min(t / 1 [s], {a:?}) + 2 * max(0, t / 1 [s] - {b:?})\"\n")
}

#[test]
fn s_a_rotor_that_stops_and_starts() {
    let turn = stop_and_start();
    let has = Has {
        turn: &turn,
        solver: EULER,
        ..PLAIN
    };
    let g = second(Pair::Key, has, 30);
    let ds = met(
        "DS",
        g.u <= LIMIT,
        format!("G {:.3e} (1e-8), pressure {:.3e}", g.u, g.p),
    );
    // the interface flux kept on both: the sector with the two settings by hand, since the key refuses it
    let mut sector = build(&text(&SECOND, Pair::Sector, has));
    let st = &mut sector.pimple_solver_mut().unwrap().settings;
    st.coupled_non_orth = true;
    st.sliding_seam_ddt = true;
    let mut annulus = build(&text(&SECOND, Pair::Annulus, has));
    for s in [&mut sector, &mut annulus] {
        s.set_sliding_keep_interface_flux(true).unwrap();
    }
    let g = gap(&mut sector, &mut annulus, SECOND.sectors, 30);
    let kk = met(
        "KK",
        g.u > LIMIT,
        format!(
            "the interface flux kept: G {:.3e}, pressure {:.3e} (the refusal stays above 1e-8)",
            g.u, g.p
        ),
    );
    assert!(ds && kk);
}

#[test]
fn u_other_settings_recorded() {
    let upwind = BDF2.replace("\"central\"", "\"linear_upwind\"");
    let none = EULER.replace("correctors = 2", "correctors = 0");
    let consistent = "[solver.consistent_correctors]\nenabled = true\n";
    let rhie_chow = "[solver.rhie_chow]\nstep_consistent = true\n";
    let cases = [
        (
            "linear_upwind",
            Has {
                solver: &upwind,
                ..PLAIN
            },
        ),
        (
            "Euler, consistent correctors",
            Has {
                solver: &none,
                more: consistent,
                ..PLAIN
            },
        ),
        (
            "Euler, step-consistent form",
            Has {
                solver: EULER,
                more: rhie_chow,
                ..PLAIN
            },
        ),
    ];
    for (name, has) in cases {
        let [a, b] = [Pair::Key, Pair::Sector].map(|p| second(p, has, 20));
        println!(
            "U {name}: G {:.3e} with the key, {:.3e} without; pressure {:.3e}, {:.3e} (recorded)",
            a.u, b.u, a.p, b.p
        );
    }
    let has = Has { sst: true, ..PLAIN };
    let owner = |pair: Pair| {
        let t = text(&SECOND, pair, has);
        assert_eq!(t.matches("diffusivity = \"pair\"").count(), 1);
        let mut sector = build(&t.replace("diffusivity = \"pair\"", "diffusivity = \"owner\""));
        let mut annulus = build(&text(&SECOND, Pair::Annulus, has));
        gap(&mut sector, &mut annulus, SECOND.sectors, 20)
    };
    let [a, b] = [Pair::Key, Pair::Sector].map(owner);
    println!(
        "U SST, the owner's diffusivity on the seams: G {:.3e}, k and omega {} with the key; {:.3e}, {} without (recorded)",
        a.u, sci(&a.turbulence), b.u, sci(&b.turbulence)
    );
}

// ---------------------------------------------------------------- the warning SV304

const DIFFUSIVITY: &str = "turbulence.periodic_seam.diffusivity";
const SEAM: &str = "[turbulence.periodic_seam]\ndiffusivity = \"pair\"\n";
const CONSISTENT: &str = "[solver.consistent_correctors]\nenabled = true\n";

/// A case of D for amendment 1.
struct Setting {
    name: String,
    sst: bool,
    solver: String,
    more: &'static str,
    /// Lines of `[turbulence]`.
    model: String,
    /// In place of the table of the seam's diffusivity.
    seam: &'static str,
    /// Where `SV304` is due.
    due: Option<&'static str>,
}

impl Setting {
    fn text(&self, pair: Pair) -> String {
        let has = Has {
            sst: self.sst,
            turn: TURNING,
            solver: &self.solver,
            more: self.more,
        };
        let t = text(&SECOND, pair, has);
        t.replace("omega_initial = 5.0\n", &format!("omega_initial = 5.0\n{}", self.model))
            .replace(SEAM, self.seam)
    }
}

/// ADR 1394: the gradient schemes hold too, but for the velocity not the limited ones, whose pitch here is 60 degrees.
fn due_for(scheme: &str, path: &'static str) -> Option<&'static str> {
    let limited = !["upwind", "central", "blended", "linear_upwind", "quick"].contains(&scheme);
    (limited && path == "solver.convection").then_some(path)
}

/// A laminar case with these solver lines.
fn laminar(name: &str, solver: String, due: Option<&'static str>) -> Setting {
    Setting {
        name: name.into(),
        sst: false,
        solver,
        more: "",
        model: String::new(),
        seam: SEAM,
        due,
    }
}

fn with_sst(name: String, model: String, seam: &'static str, due: Option<&'static str>) -> Setting {
    Setting {
        sst: true,
        model,
        seam,
        ..laminar(&name, BDF2.into(), due)
    }
}

/// The settings of W1; W4 runs those that `kept` names.
fn all_settings() -> Vec<Setting> {
    let none = |s: &str| s.replace("correctors = 2", "correctors = 0");
    let mut out: Vec<Setting> = CONVECTION_SCHEMES
        .iter()
        .map(|c| {
            let solver = BDF2.replace("\"central\"", &format!("\"{c}\""));
            laminar(&format!("convection {c}"), solver, due_for(c, "solver.convection"))
        })
        .collect();
    let front = |line: &str| format!("{line}\n{BDF2}");
    out.push(laminar(
        "the full viscous stress",
        front("viscous_stress = \"full\""),
        Some("solver.viscous_stress"),
    ));
    out.push(Setting {
        more: CONSISTENT,
        ..laminar(
            "the consistent correctors",
            none(EULER),
            Some("solver.consistent_correctors.enabled"),
        )
    });
    out.push(laminar(
        "component_diagonal corrected",
        front("component_diagonal = \"corrected\""),
        None,
    ));
    out.push(laminar("no ddt_correction", front("ddt_correction = false"), None));
    out.push(laminar("no non-orthogonal correctors", none(BDF2), None));
    out.push(Setting {
        more: "[solver.rhie_chow]\nstep_consistent = true\n",
        ..laminar("the step-consistent form", EULER.into(), None)
    });
    out.extend(CONVECTION_SCHEMES.iter().map(|c| {
        let due = due_for(c, "turbulence.convection");
        with_sst(format!("k and omega {c}"), format!("convection = \"{c}\"\n"), SEAM, due)
    }));
    let owner = "[turbulence.periodic_seam]\ndiffusivity = \"owner\"\n";
    out.push(with_sst(
        "the seam's diffusivity left out".into(),
        String::new(),
        "",
        Some(DIFFUSIVITY),
    ));
    out.push(with_sst(
        "the seam's diffusivity owner".into(),
        String::new(),
        owner,
        Some(DIFFUSIVITY),
    ));
    out
}

/// The paths of `SV304`, each a warning whose message names the path and the key.
fn sv304(text: &str) -> Vec<String> {
    let case = Case::parse_toml(text).unwrap_or_else(|d| panic!("{d:#?}\n{text}"));
    let mut found = check_case(&case, None);
    found.retain(|d| d.id == "SV304");
    for d in &found {
        assert_eq!(d.severity, Severity::Warning);
        assert!(
            d.message.contains(&d.path) && d.message.contains("mesh.sliding.sector_as_annulus"),
            "{}",
            d.message
        );
        assert_eq!(d.fix.is_some(), d.path == DIFFUSIVITY, "{}", d.path);
    }
    found.into_iter().map(|d| d.path).collect()
}

#[test]
fn w1_the_warning_and_only_where_it_is_due() {
    let mut ok = true;
    for s in all_settings() {
        let (with, without) = (sv304(&s.text(Pair::Key)), sv304(&s.text(Pair::Sector)));
        let due: Vec<&str> = s.due.into_iter().collect();
        ok &= met(
            "W1",
            with == due && without.is_empty(),
            format!("{}: {with:?}, without the key {without:?}", s.name),
        );
    }
    // the settings of k and omega on a laminar run
    let idle = Setting {
        sst: false,
        ..with_sst(String::new(), String::new(), SEAM, None)
    };
    let t = idle.text(Pair::Key) + "[turbulence]\nconvection = \"linear_upwind\"\n";
    ok &= met("W1", sv304(&t).is_empty(), "laminar, a scheme for k and omega".into());
    assert!(ok);
}

#[test]
fn w5_the_message_says_what_the_user_can_do() {
    let mut ok = true;
    for s in all_settings().into_iter().filter(|s| s.due.is_some()) {
        let mut case = Case::parse_toml(&s.text(Pair::Key)).unwrap();
        let found =
            |case: &Case| -> Vec<_> { check_case(case, None).into_iter().filter(|d| d.id == "SV304").collect() };
        let d = found(&case).remove(0);
        let value = d.message.split_once(&format!("set {} = ", d.path)).map(|x| x.1);
        let value = value.and_then(|v| v.split([' ', ',', ';']).next()).unwrap_or("none");
        let set = serde_json::from_str(value).is_ok_and(|v| case.set(&d.path, v).is_ok());
        ok &= met(
            "W5",
            set && found(&case).is_empty() && d.message.contains("accept the difference"),
            format!("{}: {} = {value}: {}", s.name, d.path, d.message),
        );
    }
    assert!(ok);
}

#[test]
fn w2_validate_case_gives_the_warning_and_its_fix() {
    let here = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let found = |seam: &'static str| {
        let t = with_sst(String::new(), String::new(), seam, None).text(Pair::Key);
        let d = validate(&Input {
            text: &t,
            is_json: false,
            solid: false,
            base_dir: here,
            root: here,
            confine: &|_: &str, _: &str| -> Result<(), String> { Ok(()) },
        })
        .diagnostics;
        assert!(d.iter().all(|x| x["severity"] != "error"), "W2: {d:#?}");
        d.into_iter().filter(|x| x["code"] == "SV304").collect::<Vec<_>>()
    };
    let d = found("");
    println!("W2: {d:#?}");
    assert_eq!(d.len(), 1, "W2");
    assert_eq!(d[0]["severity"], "warning", "W2");
    assert_eq!(d[0]["path"], DIFFUSIVITY, "W2");
    assert_eq!(
        d[0]["fix"],
        serde_json::json!({"path": DIFFUSIVITY, "value": "pair"}),
        "W2"
    );
    assert!(found(SEAM).is_empty(), "W2 with the fix");
}

#[test]
fn w4_the_warning_fires_where_the_sector_is_not_the_annulus() {
    let mut ok = true;
    for s in all_settings() {
        // of the schemes for k and omega two are run, and the owner's diffusivity is the default
        let (scheme, twice) = (s.name.strip_prefix("k and omega "), s.name.ends_with("owner"));
        if twice || scheme.is_some_and(|c| c != "linear_upwind" && c != "blended") {
            continue;
        }
        let mut annulus = build(&s.text(Pair::Annulus));
        let g = gap(&mut build(&s.text(Pair::Key)), &mut annulus, SECOND.sectors, 20);
        let most = g.turbulence.iter().fold(g.u, |a, b| a.max(*b));
        let fires = !sv304(&s.text(Pair::Key)).is_empty();
        ok &= met(
            "W4",
            fires == (most > LIMIT),
            format!(
                "{}: G {:.3e}, k and omega {}, SV304 {fires}",
                s.name,
                g.u,
                sci(&g.turbulence)
            ),
        );
    }
    assert!(ok);
}

// ---------------------------------------------------------------- the order case of ADR 1341

const TIGHT: SolveControl = SolveControl {
    tol_abs: 1e-16,
    tol_rel: 1e-14,
    max_iter: 5000,
};
const Q: f64 = TAU / 720.0;
/// The rotor's first angle; the sector is re-imaged 39.75 `Q` later.
const PSI: f64 = 200.25 * Q;

/// The settings that the case of `pair` gives its solver.
fn settings(pair: Pair) -> PimpleSettings {
    let solver = format!("alpha_u = 1.0\nalpha_p = 1.0\n{BDF2}");
    let has = Has {
        solver: &solver,
        ..PLAIN
    };
    let s = build(&text(&ORDER, pair, has));
    let mut st = s.pimple_solver().unwrap().settings.clone();
    st.momentum_solver = TIGHT;
    st.pressure_solver = TIGHT;
    st
}

type Shared = Arc<Mutex<SstModel>>;

struct Lent(Shared);

impl SlidingClosure for Lent {
    fn install(&mut self, step: &SlidingMove) -> Result<Vec<f64>, String> {
        let mut m = self.0.lock().unwrap();
        m.m.move_to(step).map_err(|e| e.to_string())?;
        Ok(m.m.nu_face())
    }
    fn sweep(&mut self, u: &VectorField, relative_flux: &[f64]) -> Vec<f64> {
        let mut m = self.0.lock().unwrap();
        m.m.update(u, relative_flux);
        m.m.nu_face()
    }
    fn save(&mut self) -> Result<(), String> {
        Err("not kept".into())
    }
    fn rewind(&mut self) -> Result<(), String> {
        Err("not kept".into())
    }
}

fn context(g: &Arc<FvGeometry>, walls: [&str; 2]) -> ModelContext {
    ModelContext {
        geom: g.clone(),
        nu: 0.01,
        walls: walls.map(String::from).to_vec(),
        k0: 0.01,
        eps0: 1.0,
        omega0: 5.0,
        nutilde0: 0.1,
        variant: KEpsilonVariant::Standard,
        wall_treatment: WallTreatment::Smooth,
        sa_wall_mode: SaWallMode::Auto,
        sa_limiter: SLimiter::Allmaras,
        sa_negative: true,
        kappa: 0.41,
        e_wall: 9.8,
        convection: ConvScheme::Upwind,
        relax_turb: 0.7,
        relax_nut: 0.5,
        wall_damping: false,
        length_scale: 0.5,
        mixing_profile: MixingProfile::Linear,
        time_accurate: false,
    }
}

/// The start of ADR 1341.
fn waves(x: Vec3) -> Vec3 {
    let (r, t) = (x[0].hypot(x[1]), x[1].atan2(x[0]));
    let q = (r * r - 1.0) * (4.0 - r * r);
    let ur = 0.09 * q * q / r * (3.0 * t).cos();
    let ut = OMEGA * (4.0 / (3.0 * r) - r / 3.0) - 0.12 * q * r * (5.0 - 2.0 * r * r) * (3.0 * t).sin();
    [ur * t.cos() - ut * t.sin(), ur * t.sin() + ut * t.cos(), 0.0]
}

fn sliding_pair(sector: bool) -> (SlidingPair, [&'static str; 2]) {
    let pitch = TAU / 3.0;
    if sector {
        let a = annulus_sector(48, 8, 1.0, 1.5, pitch, Grading::Uniform, 0.1).unwrap();
        let b = annulus_sector(40, 8, 1.5, 2.0, pitch, Grading::Uniform, 0.1).unwrap();
        let iface = PeriodicSlidingInterface::sector(a, "outer", b, "inner", vec3::ZERO, Z, pitch, 1e-8).unwrap();
        let mut cur = iface.mesh_turned(PSI).unwrap();
        let n = cur.n_rotor_cells();
        cur.mesh.add_cell_zone("rotor", (0..n).collect()).unwrap();
        let coupled = false;
        (SlidingPair::Sector { iface, cur, coupled }, ["inner", "outer"])
    } else {
        let a = cylinder_ogrid(144, 8, 1.0, 1.5, Grading::Uniform, 0.1).unwrap();
        let b = cylinder_ogrid(120, 8, 1.5, 2.0, Grading::Uniform, 0.1).unwrap();
        let iface = SlidingInterface::cylindrical(a, "farfield", b, "cylinder", vec3::ZERO, Z, 1e-8).unwrap();
        let mut cur = iface.mesh_at(PSI).unwrap();
        let n = cur.n_rotor_cells();
        cur.mesh.add_cell_zone("rotor", (0..n).collect()).unwrap();
        (SlidingPair::Annulus { iface, cur }, ["cylinder", "farfield"])
    }
}

/// The end of the order case, 128 steps of `Q`, with the settings of the case of `pair`; `carry` is the interface defect of ADR 1340.
fn order_run(pair: Pair, sst: bool, carry: bool) -> PimpleSolver {
    let st = settings(pair);
    let implicit = st.rotational_periodic_implicit;
    assert_eq!(implicit, pair != Pair::Annulus);
    let (joined, walls) = sliding_pair(pair != Pair::Annulus);
    let mut join = SlidingJoin::new(joined, vec![walls[0].to_string()], false, 1.0, 0.01);
    join.set_bdf2(true).unwrap();
    join.set_carry_interface_defect(carry);
    let g = Arc::new(FvGeometry::new(Arc::new(join.mesh().clone())).unwrap());
    let mut u = VectorField::from_fn("U", &g, waves);
    let cf = g.mesh.face_centres();
    let turning = |f: usize| vec3::scale(vec3::cross(Z, cf[f]), OMEGA);
    let v = g.mesh.patch(walls[0]).unwrap().faces().map(turning).collect();
    u.set_bc(&g, walls[0], Box::new(FixedValue(Profile::PerFace(v))))
        .unwrap();
    u.set_bc(&g, walls[1], Box::new(FixedValue::vector(vec3::ZERO)))
        .unwrap();
    let model = sst.then(|| {
        let mut m = SstModel::new(&context(&g, walls)).unwrap();
        m.m.solver = TIGHT;
        for w in walls {
            m.m.k.set_bc(&g, w, Box::new(FixedValue::scalar(0.0))).unwrap();
        }
        m.set_option("periodic_diffusivity", "pair").unwrap();
        let partner = if implicit { "new_level" } else { "lagged" };
        m.set_option("periodic_partner", partner).unwrap();
        Arc::new(Mutex::new(m))
    });
    let p = ScalarField::uniform("p", &g, 0.0);
    let mut s = PimpleSolver::new(g, u, p, st);
    let angle = Box::new(|t: f64| PSI + OMEGA * t);
    let mut src = Prescribed::new(vec3::ZERO, Z, angle, Box::new(|_| vec3::ZERO));
    let dt = Q / OMEGA;
    for _ in 0..128 {
        let Some(model) = &model else {
            step_explicit(&mut src, &mut join, &mut s, dt).unwrap();
            continue;
        };
        model.lock().unwrap().m.begin_step(dt, s.settings.time_scheme);
        let join = &mut join;
        s.with_sliding_closure(Box::new(Lent(model.clone())), |s| step_explicit(&mut src, join, s, dt))
            .unwrap();
    }
    s
}

/// G of the order case at the end of the run.
fn order_gap(a: &PimpleSolver, b: &PimpleSolver) -> f64 {
    apart(&a.u.values, &b.u.values, &images(&a.geom, &b.geom, 3)) / OMEGA
}

#[test]
fn g_the_order_case_with_the_settings_of_the_key() {
    let mut ok = true;
    for sst in [false, true] {
        let [key, plain, annulus] = [Pair::Key, Pair::Sector, Pair::Annulus].map(|p| order_run(p, sst, false));
        let (with, without) = (order_gap(&key, &annulus), order_gap(&plain, &annulus));
        ok &= met("G1", with <= LIMIT, format!("SST {sst}: {with:.3e} (1e-8)"));
        ok &= met(
            "G2",
            without > LIMIT,
            format!("SST {sst}, without the key: {without:.3e} (more than 1e-8)"),
        );
    }
    assert!(ok);
}

#[test]
fn kc_with_the_interface_defect_carried_the_sector_is_not_the_annulus() {
    let mut ok = true;
    for sst in [false, true] {
        let [key, plain, annulus] = [Pair::Key, Pair::Sector, Pair::Annulus].map(|p| order_run(p, sst, true));
        let (with, without) = (order_gap(&key, &annulus), order_gap(&plain, &annulus));
        ok &= met(
            "KC",
            with > LIMIT,
            format!("SST {sst}, the defect carried: G {with:.3e} with the two opt-ins, {without:.3e} without (the refusal stays above 1e-8)"),
        );
    }
    assert!(ok);
}
