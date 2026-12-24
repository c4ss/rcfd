//! F-1217 (ADR 1478): the Wilcox (2006) k-omega model and `turbulence.low_re` in the case tree, on the wall-resolved channel at
//! Re_tau = 395. Limits as registered in ADR 1478 before this file existed; the set-up, the DNS numbers and the 10 percent are those
//! of `crates/rcfd-turb/tests/channel_sst.rs` (Moser, Kim and Mansour 1999, Phys. Fluids 11, 943, file `chan395.means`).

use rcfd_api::case::Case;
use rcfd_api::sim::Simulation;
use rcfd_fv::bc::FixedValue;
use rcfd_fv::simple::{BodyForce, Coupling, SimpleSettings, SimpleSolver};
use rcfd_fv::{FvGeometry, ScalarField, VectorField};
use rcfd_mesh::gen::{box_2d_graded, Grading};
use rcfd_turb::KOmegaWilcox;
use std::sync::Arc;

const NU: f64 = 1.0 / 395.0;
const DNS_CENTRE: f64 = 20.13;
const DNS_BULK: f64 = 17.4;
const DNS: [(f64, f64); 9] = [
    (5.0, 4.82),
    (10.0, 8.44),
    (20.0, 12.007),
    (30.0, 13.493),
    (50.0, 14.856),
    (100.0, 16.534),
    (150.0, 17.646),
    (200.0, 18.553),
    (300.0, 19.745),
];
const WILCOX: &str = "model = \"k_omega_wilcox\"\nk_initial = 1.0\nomega_initial = 39.5\n";
const LOW_RE: &str = "low_re = true\n";

/// The channel with `ny` cells, `layers` wall layers from a first cell centre at `y_plus`, and the lines of `[turbulence]`.
fn channel(y_plus: f64, ny: usize, layers: usize, turbulence: &str) -> String {
    format!(
        r#"
[mesh]
generator = "box_2d"
nx = 4
ny = {ny}
lx = 1.0
ly = 2.0
periodic_x = true
wall_layers = {layers}
layer_growth = 1.1
layer_walls = "both"
first_layer_height = {}
[physics]
nu = {NU}
body_force = [1.0, 0.0, 0.0]
[initial]
velocity = [17.0, 0.0, 0.0]
[boundaries.ymin]
velocity = "fixed"
[boundaries.ymax]
velocity = "fixed"
[solver]
algorithm = "simplec"
convection = "upwind"
alpha_u = 0.9
max_iterations = 1000000
tolerance_u = 1e-14
tolerance_p = 1e-14
[turbulence]
{turbulence}"#,
        2.0 * y_plus * NU
    )
}

fn mesh1(turbulence: &str) -> String {
    channel(1.0, 60, 16, turbulence)
}

fn case(text: &str) -> Case {
    Case::parse_toml(text).unwrap_or_else(|e| panic!("{e:?}\n{text}"))
}

fn sim(text: &str) -> Simulation {
    Simulation::new(&case(text)).unwrap_or_else(|e| panic!("{e:?}\n{text}"))
}

/// The paths of the errors of a case, from reading it or from building the run.
fn paths(text: &str) -> Vec<String> {
    let errs = match Case::parse_toml(text) {
        Err(e) => e,
        Ok(c) => Simulation::new(&c).err().unwrap_or_default(),
    };
    errs.into_iter().map(|d| d.path).collect()
}

struct Out {
    y_plus: Vec<f64>,
    u_plus: Vec<f64>,
    centre: f64,
    bulk: f64,
    k_peak: f64,
    change: f64,
}

impl Out {
    fn at(&self, y: f64) -> f64 {
        let i = self.y_plus.iter().position(|&p| p > y).unwrap();
        let t = (y - self.y_plus[i - 1]) / (self.y_plus[i] - self.y_plus[i - 1]);
        self.u_plus[i - 1] * (1.0 - t) + self.u_plus[i] * t
    }

    /// Relative errors of U_c+ and U_b+, and the largest of U+ at the points of [`DNS`].
    fn errors(&self) -> [f64; 3] {
        let profile = DNS.iter().map(|&(y, u)| (self.at(y) / u - 1.0).abs());
        [
            self.centre / DNS_CENTRE - 1.0,
            self.bulk / DNS_BULK - 1.0,
            profile.fold(0.0, f64::max),
        ]
    }
}

/// Run to the end of `channel_sst.rs`: velocity change below 1e-9 and eddy-viscosity change below 1e-8, at most 30000 iterations.
fn converge(id: &str, text: &str) -> Out {
    let mut s = sim(text);
    let (mut iterations, mut change) = (0, 0.0);
    let mut old = s.velocity().values.clone();
    for it in 0..30000 {
        s.step();
        assert!(s.failure().is_none(), "{id}: {:?}", s.failure());
        iterations = it + 1;
        let new = s.velocity().values.clone();
        let du = old
            .iter()
            .zip(&new)
            .flat_map(|(a, b)| (0..3).map(|i| (a[i] - b[i]).abs()));
        let du = du.fold(0.0, f64::max);
        old = new;
        change = s.status_json()["turbulence"]["nut_change"].as_f64().unwrap_or(0.0);
        if it > 10 && du < 1e-9 && change < 1e-8 {
            break;
        }
    }
    let (cc, vol) = (s.geom.mesh.cell_centres(), s.geom.mesh.cell_volumes());
    let mut half: Vec<(f64, f64)> = (0..cc.len())
        .filter(|&c| cc[c][0] < 0.25 && cc[c][1] < 1.0)
        .map(|c| (cc[c][1], old[c][0]))
        .collect();
    half.sort_by(|a, b| a.0.total_cmp(&b.0));
    let [(y0, u0), (y1, u1)] = [half[half.len() - 2], half[half.len() - 1]];
    let out = Out {
        centre: u1 + (u1 - u0) / (y1 - y0) * (1.0 - y1),
        bulk: (0..vol.len()).map(|c| vol[c] * old[c][0]).sum::<f64>() / vol.iter().sum::<f64>(),
        k_peak: s.field("k").map_or(0.0, |k| k.into_iter().fold(0.0, f64::max)),
        y_plus: half.iter().map(|p| p.0 / NU).collect(),
        u_plus: half.iter().map(|p| p.1).collect(),
        change,
    };
    let [c, b, p] = out.errors().map(|e| 100.0 * e);
    println!(
        "{id}: y+ {:.3}, {iterations} iterations, U_c+ {:.3} ({c:+.1} %), U_b+ {:.3} ({b:+.1} %), profile {p:.1} %, peak k+ {:.2}",
        out.y_plus[0], out.centre, out.bulk, out.k_peak
    );
    out
}

#[test]
fn v_the_channel_against_the_dns() {
    let mut ok = true;
    let runs = [("off", ""), ("on", LOW_RE)].map(|(id, low_re)| {
        let o = converge(&format!("V low_re {id}"), &mesh1(&format!("{WILCOX}{low_re}")));
        ok &= (o.y_plus[0] - 1.0).abs() < 0.01 && o.change < 1e-6;
        ok &= o.errors().iter().all(|e| e.abs() < 0.10);
        for (y, u) in DNS {
            println!(
                "   y+ {y:5.0}: U+ {:.3}, DNS {u:.3} ({:+.1} %)",
                o.at(y),
                100.0 * (o.at(y) / u - 1.0)
            );
        }
        // V4: no limit
        converge(
            &format!("V4 low_re {id}, no limit"),
            &channel(0.5, 80, 24, &format!("{WILCOX}{low_re}")),
        );
        o
    });
    let far = runs[0]
        .u_plus
        .iter()
        .zip(&runs[1].u_plus)
        .map(|(a, b)| (b / a - 1.0).abs());
    let far = far.fold(0.0, f64::max);
    println!("N1: on against off, largest difference of U+ {far:.3e} (at least 1e-3)");
    assert!(ok && far >= 1e-3);
}

#[test]
fn n2_the_laminar_channel_is_far_from_the_dns() {
    let e = converge("N2 laminar", &mesh1("")).errors();
    assert!(e[0].abs() > 0.10, "N2: {e:?}");
}

#[test]
fn t_the_case_equals_the_library_loop() {
    for low_re in [false, true] {
        let mut s = sim(&mesh1(&format!("{WILCOX}low_re = {low_re}\n")));
        s.run(400);
        let g = Grading::WallLayers {
            first: 2.0 * NU,
            growth: 1.1,
            layers: 16,
            both: true,
        };
        let mesh = box_2d_graded(4, 60, 1.0, 2.0, [Grading::Uniform, g], true, false).unwrap();
        let geom = Arc::new(FvGeometry::new(Arc::new(mesh)).unwrap());
        let mut u = VectorField::uniform("U", &geom, [17.0, 0.0, 0.0]);
        for w in ["ymin", "ymax"] {
            u.set_bc(&geom, w, Box::new(FixedValue::vector([0.0; 3]))).unwrap();
        }
        let mut set = SimpleSettings::new(NU, Coupling::Simplec);
        set.alpha_u = 0.9;
        set.h_from_solution = true;
        let mut flow = SimpleSolver::new(geom.clone(), u, ScalarField::uniform("p", &geom, 0.0), set);
        flow.body_force = Some(BodyForce::uniform(&geom, [1.0, 0.0, 0.0]));
        let mut m = KOmegaWilcox::new(geom.clone(), NU, &["ymin", "ymax"], 1.0, 39.5).unwrap();
        m.low_re = low_re;
        for _ in 0..400 {
            m.update(&flow.u, &flow.phi);
            flow.nu_face = Some(m.nu_face());
            flow.iterate();
        }
        let ux: Vec<f64> = flow.u.values.iter().map(|v| v[0]).collect();
        for (name, want) in [
            ("ux", &ux),
            ("k", &m.k.values),
            ("omega", &m.omega.values),
            ("nut", &m.nut),
        ] {
            let got = s.field(name).unwrap();
            let far = got
                .iter()
                .zip(want)
                .map(|(a, b)| (a / b - 1.0).abs())
                .fold(0.0, f64::max);
            println!("T low_re {low_re} {name}: {far:.1e} (1e-12)");
            assert!(far <= 1e-12, "T low_re {low_re} {name}: {far:.3e}");
        }
    }
}

#[test]
fn i_the_start_fields() {
    // without start values: I = 0.05, the speed 17 and the viscosity ratio 10
    let k = 1.5 * (0.05f64 * 17.0).powi(2);
    for (id, lines, want) in [
        ("given", "k_initial = 1.0\nomega_initial = 39.5\n", [1.0, 39.5]),
        ("derived", "", [k, k / (10.0 * NU)]),
    ] {
        let s = sim(&mesh1(&format!("model = \"k_omega_wilcox\"\n{lines}")));
        for (name, w) in ["k", "omega"].iter().zip(want) {
            let far = s
                .field(name)
                .unwrap()
                .iter()
                .map(|v| (v / w - 1.0).abs())
                .fold(0.0, f64::max);
            println!("I {id} {name}: {far:.1e} (1e-12)");
            assert!(far <= 1e-12, "I {id} {name}: {far:.3e}");
        }
    }
}

#[test]
fn e_located_errors() {
    let base = mesh1(WILCOX);
    assert!(paths(&base).is_empty(), "{:?}", paths(&base));
    let sst = WILCOX.replace("k_omega_wilcox", "k_omega_sst");
    let with = |line: &str| mesh1(&format!("{WILCOX}{line}\n"));
    let time = "dt = 0.01\nend_time = 1.0\n[turbulence]";
    let algorithm = |a: &str| base.replace("simplec", a).replace("[turbulence]", time);
    let moving = "[boundaries.ymax]\nvelocity = \"fixed\"\nvelocity_value = [1.0, 0.0, 0.0]\nturbulence = \"wall\"";
    let mut bad = Vec::new();
    for (id, text, path) in [
        ("low_re with SST", mesh1(&format!("{sst}{LOW_RE}")), "turbulence.low_re"),
        ("low_re laminar", mesh1(LOW_RE), "turbulence.low_re"),
        ("piso", algorithm("piso"), "turbulence.model"),
        ("pimple", algorithm("pimple"), "turbulence.model"),
        (
            "no omega",
            base.replace("omega_initial = 39.5", ""),
            "turbulence.omega_initial",
        ),
        ("no k", base.replace("k_initial = 1.0", ""), "turbulence.k_initial"),
        (
            "moving wall",
            base.replace("[boundaries.ymax]\nvelocity = \"fixed\"", moving),
            "boundaries.ymax.turbulence",
        ),
        ("wall_omega", with("wall_omega = \"low_re\""), "turbulence.wall_omega"),
        (
            "pair",
            with("periodic_seam = { diffusivity = \"pair\" }"),
            "turbulence.periodic_seam.diffusivity",
        ),
    ] {
        let p = paths(&text);
        println!("E {id}: {p:?}");
        if !p.iter().any(|x| x == path) {
            bad.push(id);
        }
    }
    assert!(bad.is_empty(), "E: {bad:?}");
}

#[test]
fn l_a_live_change_of_the_model() {
    let mut s = sim(&mesh1(&WILCOX.replace("k_omega_wilcox", "k_omega_sst")));
    s.run(50);
    for (lines, variant) in [("", "wilcox_2006"), (LOW_RE, "wilcox_2006_lrn")] {
        s.reconfigure_turbulence(&case(&mesh1(&format!("{WILCOX}{lines}"))))
            .unwrap_or_else(|e| panic!("L: {e:?}"));
        s.run(50);
        assert!(s.failure().is_none(), "L: {:?}", s.failure());
        let t = &s.status_json()["turbulence"];
        println!("L: {t}");
        assert_eq!(
            (t["model"].as_str(), t["variant"].as_str()),
            (Some("k_omega_wilcox"), Some(variant))
        );
        assert!(t["y_plus_max"].as_f64().unwrap() > 0.0);
    }
}

#[test]
fn r_a_restart_gives_the_bits_of_the_uninterrupted_run() {
    let text = mesh1(&format!("{WILCOX}{LOW_RE}"));
    let file = std::env::temp_dir().join(format!("rcfd_f1217_{}.rcfd", std::process::id()));
    let mut a = sim(&text);
    a.run(100);
    a.save_restart(&file).unwrap();
    a.run(100);
    let mut b = sim(&text);
    b.load_restart(&file).unwrap();
    std::fs::remove_file(&file).unwrap();
    b.run(100);
    assert_eq!((a.iteration(), b.iteration()), (200, 200));
    for name in ["ux", "uy", "p", "k", "omega", "nut"] {
        let bits = |s: &Simulation| s.field(name).unwrap().iter().map(|v| v.to_bits()).collect::<Vec<_>>();
        assert!(bits(&a) == bits(&b), "R {name}");
    }
}

#[test]
fn b1_the_default_leaves_text_and_hash_alone() {
    for model in [WILCOX.to_string(), WILCOX.replace("k_omega_wilcox", "k_omega_sst")] {
        let [none, off] = ["", "low_re = false\n"].map(|l| case(&mesh1(&format!("{model}{l}"))));
        assert!(!none.to_toml().contains("low_re"));
        assert_eq!(none.to_toml(), off.to_toml());
        assert_eq!(none.tree.content_hash(), off.tree.content_hash());
    }
    let [off, on] = ["", LOW_RE].map(|l| case(&mesh1(&format!("{WILCOX}{l}"))));
    assert_ne!(off.tree.content_hash(), on.tree.content_hash());
}
