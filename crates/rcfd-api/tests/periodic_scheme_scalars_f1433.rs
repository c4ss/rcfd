//! F-1433 (ADR 1562): with `solver.periodic_scheme = "internal"` temperature, scalars, species and the k and omega of k-omega SST take
//! the scheme of an internal face at periodic faces. B1, B2: a channel flow started half a box further is the same flow; R1, R2: a
//! sector is the annulus; G1, C1: a sheared box and what it holds; P1: the page names what keeps its form. "Difference" is over the
//! range of each quantity; the control is the same run with `"central"`. Limits as in ADR 1562.

use rcfd_api::case::Case;
use rcfd_api::sim::Simulation;
use rcfd_core::vec3::{self, Vec3};
use rcfd_fv::ddt::TimeScheme;
use rcfd_fv::scalar::ScalarTransport;
use rcfd_fv::{FvGeometry, ScalarField};
use rcfd_mesh::gen::{box_mesh, warp, Grading};
use std::f64::consts::TAU;
use std::sync::Arc;

const SEEN: f64 = 1e-8;
const SHOWS: f64 = 1e-6;
const LAMINAR: [&str; 3] = ["T", "dye", "a"];
const SST: [&str; 3] = ["k", "omega", "dye"];

/// The convection schemes of the solver and of k and omega.
type Scheme = (&'static str, &'static str);
const SAME: [Scheme; 2] = [("linear_upwind", "linear_upwind"), ("quick", "quick")];

/// The solver table and the models: laminar with temperature, a scalar and a species, or k-omega SST with a scalar.
fn physics(sst: bool, scheme: Scheme, faces: &str) -> String {
    let (scheme, carried) = scheme;
    let models = if sst {
        format!("[turbulence]\nmodel = \"k_omega_sst\"\nk_initial = 0.01\nomega_initial = 10.0\nstop_on_runaway = false\nconvection = \"{carried}\"\n[turbulence.periodic_seam]\ndiffusivity = \"pair\"\n")
    } else {
        "[energy]\nenabled = true\n[species.a]\ndiffusivity = 0.01\ninitial = 0.2\n[species.b]\ninitial = 0.8\nremainder = true\n".into()
    };
    // k-omega SST runs with pimple only
    let algorithm = if sst {
        "algorithm = \"pimple\"\nn_outer = 1\nalpha_u = 1.0\nalpha_p = 1.0"
    } else {
        "algorithm = \"piso\""
    };
    format!(
        "[solver]\n{algorithm}\nconvection = \"{scheme}\"\ntime_scheme = \"bdf2\"\nend_time = 10.0\n\
         periodic_ddt_correction = true\nperiodic_partner = \"implicit\"\nperiodic_scheme = \"{faces}\"\n\
         momentum_rel_tol = 1e-13\nmomentum_max_iter = 5000\npressure_rel_tol = 1e-13\npressure_abs_tol = 1e-16\npressure_max_iter = 5000\n\
         dt = @DT@\n{models}"
    )
}

/// A wall: `wave` is uneven along it, of size one.
fn wall(name: &str, sst: bool, wave: &str) -> String {
    let more = if sst {
        "turbulence = \"wall\"\n".into()
    } else {
        format!(
            "temperature = \"fixed\"\ntemperature_expression = \"10.0 [K] + 5.0 [K] * {wave}\"\n\
             [species.a.boundaries.{name}]\ntype = \"fixed\"\nvalue_expression = \"0.4 + 0.2 * {wave}\"\n"
        )
    };
    format!("[boundaries.{name}]\nvelocity = \"fixed\"\n{more}")
}

/// The passive scalar, `wave` at the start.
fn dye(sst: bool, wave: &str) -> String {
    let d = if sst { "schmidt = 0.7" } else { "diffusivity = 0.001" };
    format!("[scalars.dye]\n{d}\ninitial_expression = \"1.0 + 0.5 * {wave}\"\n")
}

const TEMPERATURE: &str = "temperature = 10.0\n";

fn build(text: &str) -> Simulation {
    let case = Case::parse_toml(text).unwrap_or_else(|d| panic!("{d:#?}\n{text}"));
    Simulation::new(&case).unwrap_or_else(|d| panic!("{d:#?}"))
}

/// Run `steps`, with SST from an uneven k: `1 + 0.5 wave` times the uniform one.
fn run(text: &str, steps: usize, wave: impl Fn(Vec3) -> f64) -> Simulation {
    let mut sim = build(text);
    let centres = sim.geom.mesh.cell_centres().to_vec();
    if let Some(k) = sim.turbulence_model_mut().and_then(|m| m.scalar_mut("k")) {
        k.values
            .iter_mut()
            .zip(&centres)
            .for_each(|(k, x)| *k *= 1.0 + 0.5 * wave(*x));
    }
    if let Some(m) = sim.turbulence_model_mut() {
        m.set_option("linear_tolerance", "1e-13").unwrap();
    }
    for _ in 0..steps {
        sim.step();
        assert!(sim.failure().is_none(), "{:?}", sim.failure());
    }
    sim
}

/// The largest difference of `a` from the cells `to` of `b`, over the range of `b`.
fn apart(a: &[f64], b: &[f64], to: &[usize]) -> f64 {
    let (lo, hi) = b
        .iter()
        .fold((f64::INFINITY, f64::NEG_INFINITY), |m, x| (m.0.min(*x), m.1.max(*x)));
    let d = a.iter().zip(to).map(|(x, &i)| (x - b[i]).abs());
    d.fold(0.0, |m: f64, x| if x.is_nan() { f64::INFINITY } else { m.max(x) }) / (hi - lo)
}

/// The checks of one set-up: `of(faces)` gives two runs and the cells of the second that are those of the first.
fn check(id: &str, names: [&str; 3], of: impl Fn(&str) -> (Simulation, Simulation, Vec<usize>)) -> bool {
    let differences = |faces: &str| {
        let (a, b, to) = of(faces);
        names.map(|q| apart(&a.field(q).unwrap(), &b.field(q).unwrap(), &to))
    };
    let (off, on) = (differences("central"), differences("internal"));
    let mut ok = true;
    for ((q, off), on) in names.iter().zip(off).zip(on) {
        println!("{id} {q}: central {off:.2e} (>= 1e-6), internal {on:.2e} (<= 1e-8)");
        ok &= off >= SHOWS && on <= SEEN;
    }
    ok
}

const NX: usize = 32;
const NY: usize = 16;

/// The channel, its flow `shift` cells further.
fn channel(sst: bool, scheme: Scheme, faces: &str, shift: usize) -> Simulation {
    let s = shift as f64 / NX as f64;
    let wave = format!("sin(6.283185307179586 [1/m] * (x - {s:?} [m]))");
    let text = format!(
        "[mesh]\ngenerator = \"box_2d\"\nnx = {NX}\nny = {NY}\nperiodic_x = true\n[physics]\nnu = 1e-3\nrho = 1.0\ncp = 1.0\nconductivity = 0.01\n\
         [initial]\n{}velocity_expression_x = \"4.0 [1/m/s] * y * (1.0 [m] - y) * (1.0 + 0.5 * {wave})\"\n{}{}{}{}",
        if sst { "" } else { TEMPERATURE },
        wall("ymin", sst, &wave),
        wall("ymax", sst, &wave),
        dye(sst, &wave),
        physics(sst, scheme, faces).replace("@DT@", "0.0055"),
    );
    run(&text, 32, |x| (TAU * (x[0] - s)).sin())
}

fn box_check(id: &str, sst: bool, names: [&str; 3]) {
    let mut ok = true;
    for scheme in SAME {
        ok &= check(&format!("{id} {} {}", scheme.0, scheme.1), names, |faces| {
            let (a, b) = (channel(sst, scheme, faces, 0), channel(sst, scheme, faces, NX / 2));
            let c = b.geom.mesh.cell_centres();
            let of = |x: &Vec3| {
                let y = [(x[0] + 0.5) % 1.0, x[1], x[2]];
                (0..c.len()).find(|&i| vec3::norm(vec3::sub(c[i], y)) < 1e-9).unwrap()
            };
            let to = a.geom.mesh.cell_centres().iter().map(of).collect();
            (a, b, to)
        });
    }
    assert!(ok);
}

#[test]
fn b1_temperature_scalar_and_species_in_a_box() {
    box_check("B1", false, LAMINAR);
}

#[test]
fn b2_k_omega_and_a_scalar_in_a_box() {
    box_check("B2", true, SST);
}

/// The sector of 60 degrees or the annulus: a swirl with six waves around.
fn swirl(sst: bool, scheme: Scheme, faces: &str, mesh: &str, steps: usize) -> Simulation {
    let wave = "cos(6.0 * atan2(y, x))";
    let speed =
        format!("8.0 [1/m/s] * (hypot(x, y) - 1.0 [m]) * (1.5 [m] - hypot(x, y)) * (1.0 + 0.5 * {wave}) / hypot(x, y)");
    let text = format!(
        "[mesh]\n{mesh}\nny = 12\nnz = 1\nr_in = 1.0\nr_out = 1.5\nlz = 0.1\n[physics]\nnu = 1e-3\nrho = 1.0\ncp = 1.0\nconductivity = 0.01\n\
         [initial]\n{}velocity_expression_x = \"-{speed} * y\"\nvelocity_expression_y = \"{speed} * x\"\n\
         [boundaries.zmin]\nvelocity = \"symmetry\"\n[boundaries.zmax]\nvelocity = \"symmetry\"\n{}{}{}{}",
        if sst { "" } else { TEMPERATURE },
        wall("inner", sst, wave),
        wall("outer", sst, wave),
        dye(sst, wave),
        physics(sst, scheme, faces).replace("@DT@", "0.03"),
    );
    run(&text, steps, |x| (6.0 * x[1].atan2(x[0])).cos())
}

const SECTOR: &str = "generator = \"annulus_3d_sector\"\nnx = 24\nsector_angle = 60.0";
const ANNULUS: &str = "generator = \"annulus_3d\"\nnx = 144";

/// The cells of `b` at those of `a` turned by `angle` about z.
fn cells(a: &Simulation, b: &Simulation, angle: f64) -> Vec<usize> {
    let c = b.geom.mesh.cell_centres();
    let (sin, cos) = angle.sin_cos();
    let of = |x: &Vec3| {
        let y = [cos * x[0] - sin * x[1], sin * x[0] + cos * x[1], x[2]];
        (0..c.len()).find(|&i| vec3::norm(vec3::sub(c[i], y)) < 1e-9).unwrap()
    };
    a.geom.mesh.cell_centres().iter().map(of).collect()
}

fn sector_check(id: &str, sst: bool, names: [&str; 3], schemes: &[Scheme]) {
    let mut ok = true;
    for scheme in schemes {
        ok &= check(&format!("{id} {} {}", scheme.0, scheme.1), names, |faces| {
            let a = swirl(sst, *scheme, faces, SECTOR, 40);
            // the annulus has no periodic pair, and the key refuses that
            let b = swirl(sst, *scheme, "central", ANNULUS, 40);
            let to = cells(&a, &b, 0.0);
            (a, b, to)
        });
    }
    assert!(ok);
}

#[test]
fn r1_temperature_scalar_and_species_in_a_sector() {
    sector_check("R1", false, LAMINAR, &SAME);
}

/// R2 with `quick`; R2b (amendment 2): `linear_upwind` with a limited scheme for k and omega.
#[test]
fn r2_k_omega_and_a_scalar_in_a_sector() {
    sector_check(
        "R2",
        true,
        SST,
        &[("quick", "quick"), ("linear_upwind", "tvd_van_leer")],
    );
}

#[test]
#[ignore = "known miss, ADR 1562 R2: omega 6.3e-1 against 1e-8 with linear_upwind for k and omega"]
fn r2_linear_upwind_for_k_and_omega_known_miss() {
    sector_check("R2", true, SST, &[("linear_upwind", "linear_upwind")]);
}

/// Amendment 2: where the miss of R2 comes from. The annulus, which has no seam, turned by a pitch against itself.
#[test]
fn d1_the_annulus_itself_leaves_its_pitch() {
    let scheme = ("linear_upwind", "linear_upwind");
    let mut missed = false;
    for steps in [1, 2, 4, 6, 8, 10, 12, 16, 20, 30, 40] {
        let a = swirl(true, scheme, "internal", SECTOR, steps);
        let b = swirl(true, scheme, "central", ANNULUS, steps);
        let w = [a.field("omega").unwrap(), b.field("omega").unwrap()];
        let seam = apart(&w[0], &w[1], &cells(&a, &b, 0.0));
        let own = apart(&w[1], &w[1], &cells(&b, &b, TAU / 6.0));
        let hi = w[1].iter().fold(0.0_f64, |m, x| m.max(*x));
        println!("D1 step {steps}: sector from annulus {seam:.2e}, annulus from itself {own:.2e}, its largest omega {hi:.3e}");
        missed |= seam > SEEN;
        assert!(seam <= SEEN || own >= 1e-2 * seam);
    }
    assert!(missed);
}

/// A scalar in a uniform stream on a sheared box of `n` cells each way, started `shift` cells further both ways; and its integral
/// after the steps over that before.
fn sheared(n: usize, coupled: bool, shift: usize) -> (Vec<f64>, f64) {
    let mut m = box_mesh([n, n, 1], [1.0, 1.0, 0.1], [Grading::Uniform; 3]).unwrap();
    for (a, b) in [("xmin", "xmax"), ("ymin", "ymax")] {
        m.set_periodic(a, b).unwrap();
        m.set_periodic(b, a).unwrap();
    }
    let g = Arc::new(FvGeometry::new(Arc::new(warp(&m, |x| [x[0] + 0.3 * x[1], x[1], x[2]]).unwrap())).unwrap());
    let s = shift as f64 / n as f64;
    let q = ScalarField::from_fn("q", &g, |x| {
        1.0 + 0.5 * (TAU * (x[0] - 0.3 * x[1] - s)).sin() * (TAU * (x[1] - s)).cos()
    });
    let phi: Vec<f64> = g
        .mesh
        .face_area_vectors()
        .iter()
        .map(|a| vec3::dot(*a, [1.0, 0.6, 0.0]))
        .collect();
    let mut t = ScalarTransport::new(g.clone(), q, 0.01);
    t.coupled = coupled;
    let held = |t: &ScalarTransport| -> f64 {
        t.field
            .values
            .iter()
            .zip(g.mesh.cell_volumes())
            .map(|(q, v)| q * v)
            .sum()
    };
    let before = held(&t);
    for _ in 0..24 {
        t.advance(&phi, 0.25 / n as f64, TimeScheme::Bdf2);
    }
    let change = (held(&t) / before - 1.0).abs();
    (t.field.values, change)
}

#[test]
fn g1_c1_a_sheared_box() {
    let n = 24;
    let of = |coupled: bool| {
        let ((a, held), (b, _)) = (sheared(n, coupled, 0), sheared(n, coupled, n / 2));
        let to: Vec<usize> = (0..n * n)
            .map(|c| (c / n + n / 2) % n * n + (c % n + n / 2) % n)
            .collect();
        (apart(&a, &b, &to), held)
    };
    let ((off, _), (on, held)) = (of(false), of(true));
    println!("G1 sheared box: without {off:.2e} (>= 1e-6), with {on:.2e} (<= 1e-8)");
    println!("C1 change of the integral {held:.2e} (<= 1e-12)");
    assert!(off >= SHOWS && on <= SEEN && held <= 1e-12);
}

#[test]
fn p1_the_page_names_what_keeps_its_form() {
    let page = include_str!("../../../docs/case-schema.md");
    let row = page
        .lines()
        .find(|l| l.contains("**unchanged**") && l.contains("nuTilda"));
    let row = row.expect("no row of the quantities that keep their form");
    for model in ["k_epsilon", "k_omega_wilcox", "spalart_allmaras", "rsm", "plugin"] {
        assert!(row.contains(model), "{model} is not named");
    }
}
