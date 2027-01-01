//! F-1824 (ADR 1880): the limiter of `linear_upwind` for the temperature, the scalars and the species, apart from that of the flow,
//! and the warning SV334. Rows L1 to L8 and their limits are those of the registration.

#[path = "../../rcfd-fv/tests/tetrahedra_box/mod.rs"]
mod tetrahedra_box;

use rcfd_api::case::{Case, Diagnostic};
use rcfd_api::rules::{dynamic_setup_diagnostics, RuleDiagnostic};
use rcfd_api::sim::Simulation;
use rcfd_io::native_mesh::{write_file, NativeMesh};
use rcfd_mesh::gen::warp;
use std::path::PathBuf;
use tetrahedra_box::tetrahedra;

const ON: &str = "linear_upwind_limiter = \"barth_jespersen\"\n";

/// A directory of its own with the mesh in it, deleted at the end of the test.
struct Dir(PathBuf);

impl Dir {
    /// `n` bricks a side, each cut into six tetrahedra, pressed 7 to 1.
    fn new(tag: &str, n: usize) -> Dir {
        let path = std::env::temp_dir().join(format!("rcfd_f1824_{}_{tag}", std::process::id()));
        std::fs::create_dir_all(&path).unwrap();
        let native = NativeMesh {
            mesh: Some(warp(&tetrahedra(n), |x| [x[0], x[1], x[2] / 7.0]).unwrap()),
            ..Default::default()
        };
        write_file(&path.join("mesh.rcfdmesh"), &native).unwrap();
        Dir(path)
    }

    /// A flow along x over a floor. Temperature (less 1), scalar `s` and species `a` have the same boundaries and the same numbers:
    /// 1 at the inlet, 0 at the floor. `solver` is added to `[solver]`.
    fn case(&self, turbulent: bool, solver: &str) -> String {
        let mesh = self.0.join("mesh.rcfdmesh");
        let nu = if turbulent { 1e-6 } else { 2e-3 };
        let mut text = format!(
            r#"[mesh]
source = "file"
file = "{mesh}"
[physics]
nu = {nu:?}
rho = 1.0
cp = 1.0
conductivity = {k:?}
[initial]
velocity = [1.0, 0.0, 0.0]
temperature = 2.0
[energy]
enabled = true
buoyancy = false
relax = 1.0
[boundaries.xmin]
velocity = "fixed"
velocity_value = [1.0, 0.0, 0.0]
temperature = "fixed"
temperature_value = 2.0
{inlet}[boundaries.xmax]
velocity = "zero_gradient"
pressure = "fixed"
[boundaries.ymin]
velocity = "symmetry"
[boundaries.ymax]
velocity = "symmetry"
[boundaries.zmax]
velocity = "symmetry"
[boundaries.zmin]
velocity = "fixed"
temperature = "fixed"
temperature_value = 1.0
"#,
            mesh = mesh.to_str().unwrap().replace('\\', "/"),
            k = nu / 0.7,
            inlet = if turbulent {
                "turbulence_spec = \"intensity_viscosity_ratio\"\nturbulence_intensity = 0.1\nturbulence_viscosity_ratio = 300.0\n"
            } else {
                ""
            },
        );
        for (section, name) in [("scalars", "s"), ("species", "a")] {
            text += &format!(
                "[{section}.{name}]\nschmidt = 0.7\nrelax = 1.0\ninitial = 1.0\n\
                 [{section}.{name}.boundaries.xmin]\ntype = \"fixed\"\nvalue = 1.0\n\
                 [{section}.{name}.boundaries.zmin]\ntype = \"fixed\"\nvalue = 0.0\n"
            );
        }
        text += "[species.rest]\nremainder = true\ninitial = 0.0\n";
        if turbulent {
            text += "[turbulence]\nmodel = \"k_omega_sst\"\n[fluid]\nprandtl_turbulent = 0.7\n";
        }
        text + "[solver]\nconvection = \"linear_upwind\"\nlinear_upwind_gradient = \"point_neighbours\"\n" + solver
    }

    fn steady(&self, turbulent: bool, iterations: usize, more: &str) -> String {
        let solver = format!(
            "algorithm = \"simplec\"\nvelocity_correction = \"face_flux\"\nalpha_u = 0.7\nmax_iterations = {iterations}\n\
             tolerance_u = 1e-10\ntolerance_p = 1e-10\n{more}"
        );
        self.case(turbulent, &solver)
    }
}

impl Drop for Dir {
    fn drop(&mut self) {
        if let Err(e) = std::fs::remove_dir_all(&self.0) {
            eprintln!("{}: {e}", self.0.display());
        }
    }
}

fn key(of: &str, value: &str) -> String {
    format!("linear_upwind_limiter_{of} = \"{value}\"\n")
}

fn build(text: &str) -> Simulation {
    let case = Case::parse_toml(text).unwrap_or_else(|e| panic!("{e:#?}"));
    Simulation::new(&case).unwrap_or_else(|e| panic!("{e:#?}"))
}

fn run(text: &str) -> Simulation {
    let mut sim = build(text);
    while !sim.is_done() {
        sim.step();
    }
    assert_eq!(sim.failure(), None);
    println!("   {:?}", sim.last());
    sim
}

/// Temperature less 1, scalar and species, and their ranges.
fn carried(what: &str, sim: &Simulation) -> [Vec<f64>; 3] {
    let t = sim.field("T").unwrap().iter().map(|t| t - 1.0).collect();
    let all: [Vec<f64>; 3] = [t, sim.field("s").unwrap(), sim.field("a").unwrap()];
    for (name, v) in ["temperature", "scalar", "species"].iter().zip(&all) {
        let (lo, hi) = (v.iter()).fold((f64::MAX, f64::MIN), |(lo, hi), x| (lo.min(*x), hi.max(*x)));
        println!("{what}: {name} {lo:.4} to {hi:.4}");
    }
    all
}

fn apart(a: &[f64], b: &[f64]) -> f64 {
    assert!(a.len() == b.len() && a.iter().chain(b).all(|x| x.is_finite()));
    a.iter().zip(b).map(|(x, y)| (x - y).abs()).fold(0.0, f64::max)
}

fn bits(sim: &Simulation, names: &[&str]) -> Vec<u64> {
    let fields = names.iter().flat_map(|n| sim.field(n).unwrap());
    let velocity = sim.velocity().values.iter().flatten().copied();
    fields.chain(velocity).map(f64::to_bits).collect()
}

#[test]
fn l1_l2_l3_each_quantity_takes_its_own_limiter_in_a_turbulent_flow() {
    let dir = Dir::new("L1", 9);
    let of = |more: &str| run(&dir.steady(true, 1500, &format!("{ON}{more}")));
    let auto = of("");
    let [t, s, a] = carried("auto", &auto);
    println!(
        "L1 auto: scalar {:.4}, species {:.4} from the temperature",
        apart(&t, &s),
        apart(&t, &a)
    );
    let both = of(&(key("scalars", "as_flow") + &key("species", "as_flow")));
    let [t1, s1, a1] = carried("as_flow", &both);
    println!(
        "L1 as_flow: scalar {:.2e}, species {:.2e}",
        apart(&t1, &s1),
        apart(&t1, &a1)
    );
    let free = of(&key("temperature", "none"));
    let [t3, s3, _] = carried("temperature none", &free);
    println!(
        "L3 temperature without a limiter: {:.2e} from the scalar",
        apart(&t3, &s3)
    );
    let flow = ["p", "nut"];
    assert!(bits(&auto, &flow) == bits(&free, &flow), "L2: the flow moved");
    assert!(apart(&t, &s) > 1e-2 && apart(&t, &a) > 1e-2);
    assert!(apart(&t1, &s1) <= 5e-4 && apart(&t1, &a1) <= 5e-4);
    assert!(apart(&t3, &s3) <= 5e-4);
}

/// `as_flow` for all three against each other, and against the temperature with `auto`.
fn laminar(what: &str, text: impl Fn(&str) -> String, limit: f64) {
    let all = ["temperature", "scalars", "species"]
        .map(|q| key(q, "as_flow"))
        .concat();
    let [auto, ..] = carried("auto", &run(&text(ON)));
    let [t, s, a] = carried("as_flow", &run(&text(&format!("{ON}{all}"))));
    println!(
        "{what}: scalar {:.2e}, species {:.2e}, auto {:.4} from the temperature",
        apart(&t, &s),
        apart(&t, &a),
        apart(&t, &auto)
    );
    assert!(apart(&t, &s) <= limit && apart(&t, &a) <= limit);
    assert!(apart(&t, &auto) > 1e-3);
}

#[test]
fn l4_a_laminar_steady_run_limits_what_is_asked_for() {
    let dir = Dir::new("L4", 6);
    laminar("L4", |more| dir.steady(false, 1500, more), 1e-5);
}

#[test]
fn l5_a_laminar_run_in_time_limits_what_is_asked_for() {
    let dir = Dir::new("L5", 6);
    let time = "algorithm = \"pimple\"\ndt = 0.05\nend_time = 0.5\n";
    laminar("L5", |more| dir.case(false, &format!("{time}{more}")), 1e-6);
}

#[test]
fn l6_auto_is_what_was() {
    let dir = Dir::new("L6", 4);
    let auto = ["temperature", "scalars", "species"].map(|q| key(q, "auto")).concat();
    for turbulent in [false, true] {
        let [absent, set] = ["", auto.as_str()].map(|more| {
            bits(
                &run(&dir.steady(turbulent, 30, &format!("{ON}{more}"))),
                &["p", "T", "s", "a"],
            )
        });
        assert!(absent == set, "turbulent {turbulent}");
    }
}

fn refused(text: &str) -> Vec<(String, String)> {
    let diags: Vec<Diagnostic> = match Case::parse_toml(text) {
        Err(e) => e,
        Ok(c) => Simulation::new(&c).err().unwrap_or_default(),
    };
    diags.into_iter().map(|d| (d.path, d.message)).collect()
}

#[test]
fn l7_what_is_refused_names_its_key() {
    let dir = Dir::new("L7", 2);
    let good = |more: &str| dir.steady(false, 1, more);
    assert_eq!(refused(&good(ON)), vec![]);
    let (t, s, a) = (
        key("temperature", "as_flow"),
        key("scalars", "none"),
        key("species", "barth_jespersen"),
    );
    let cut = |text: String, from: &str, to: &str| {
        assert!(text.contains(from), "{from}");
        text.replacen(from, to, 1)
    };
    let rows = [
        (
            cut(good(&t), "enabled = true", "enabled = false"),
            "temperature",
            "energy.enabled",
        ),
        (
            cut(good(&s), "[scalars.s]", "[scalars.s]\nequation = \"diffusive\""),
            "scalars",
            "transport",
        ),
        (
            cut(good(&a), "\"linear_upwind\"", "\"upwind\""),
            "species",
            "solver.convection",
        ),
        (
            good(&format!("{ON}{t}periodic_scheme = \"internal\"\n")),
            "temperature",
            "periodic_scheme",
        ),
    ];
    for (text, of, says) in rows {
        let path = format!("solver.linear_upwind_limiter_{of}");
        let all = refused(&text);
        assert!(
            all.iter().any(|(p, m)| *p == path && m.contains(says)),
            "{of}, {says}: {all:#?}"
        );
    }
}

fn sv334(text: &str) -> Option<RuleDiagnostic> {
    dynamic_setup_diagnostics(&build(text))
        .into_iter()
        .find(|d| d.id == "SV334")
}

#[test]
fn l8_the_warning_names_what_lacks_the_limiter() {
    const ALL: [&str; 3] = ["the temperature", "scalar 's'", "species 'a'"];
    let dir = Dir::new("L8", 2);
    let named = |turbulent: bool, more: &str| {
        let message = sv334(&dir.steady(turbulent, 1, more)).map(|d| d.message);
        message.map(|m| ALL.map(|name| m.contains(name)))
    };
    let on = |more: String| format!("{ON}{more}");
    assert_eq!(named(false, ON), Some([true, true, true]));
    assert_eq!(named(true, ON), Some([false, true, true]));
    assert_eq!(named(true, &on(key("scalars", "as_flow"))), Some([false, false, true]));
    assert_eq!(named(true, &on(key("species", "none"))), Some([false, true, false]));
    assert_eq!(
        named(true, &on(key("scalars", "none") + &key("species", "as_flow"))),
        None
    );
    assert_eq!(named(false, ""), None);
    let held = dir.steady(true, 1, &on(key("species", "none")));
    let held = held.replacen("[scalars.s]", "[scalars.s]\nequation = \"diffusive\"", 1);
    assert!(sv334(&held).is_none());
}
