//! ADR 1561 (F-1435): the unit of a stored field.
//!
//! - U1: an equation holds in any units. Each case is solved in metres, seconds and kilograms, and again with every input
//!   written in units 2, 8 and 1024 times smaller; each field then changes by the factor its unit says.
//! - U2: the pressure is kinematic or static as the engine solves it.
//! - U3: what only the user knows has no unit.
//! - U5, U6, U7: the units beside a store: missing, of another store, damaged, of a continued run, and read during a run.

use rcfd_api::case::Case;
use rcfd_api::runctl::{self, RunOptions};
use rcfd_api::sim::Simulation;
use rcfd_core::Quantity;
use rcfd_mesh::gen::{box_mesh, Grading};
use rcfd_tsstore::{Location, Precision, Reader, WriteOptions, Writer, UNITS_FILE};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Mutex;

/// ADR 1561 U1, relative to the largest value of the field.
const LIMIT: f64 = 1e-6;
const STEPS: usize = 3;

/// How many of the units in use make a metre, a second and a kilogram.
#[derive(Clone, Copy)]
struct Scale([f64; 3]);
const SI: Scale = Scale([1.0; 3]);
const SMALL: Scale = Scale([2.0, 8.0, 1024.0]);

impl Scale {
    /// `x` in m^l s^t kg^m, in the units in use.
    fn of(self, x: f64, l: i32, t: i32, m: i32) -> f64 {
        x * self.factor([l, t, m])
    }
    fn factor(self, e: [i32; 3]) -> f64 {
        (0..3).map(|i| self.0[i].powi(e[i])).product()
    }
}

/// The factor by which a value with this unit changes.
fn factor(unit: &str) -> f64 {
    if unit == "-" {
        return 1.0;
    }
    let q = Quantity::new(1.0, unit).unwrap_or_else(|e| panic!("{unit}: {e}"));
    assert_eq!(q.si, 1.0, "{unit} is not coherent");
    let [m, kg, s, ..] = q.dim.0;
    SMALL.factor([m.into(), s.into(), kg.into()])
}

fn cavity(s: Scale, algorithm: &str, nu: f64, extra: &str) -> String {
    format!(
        "[mesh]\ngenerator = \"box_2d\"\nnx = 8\nny = 8\nlx = {l:e}\nly = {l:e}\n[physics]\nnu = {nu:e}\n\
         [boundaries.xmin]\nvelocity = \"fixed\"\n[boundaries.xmax]\nvelocity = \"fixed\"\n[boundaries.ymin]\nvelocity = \"fixed\"\n\
         [boundaries.ymax]\nvelocity = \"fixed\"\nvelocity_value = [{u:e}, 0.0, 0.0]\n\
         [solver]\nalgorithm = \"{algorithm}\"\nmax_iterations = 50\ndt = {dt:e}\nend_time = {end:e}\n{extra}",
        l = s.of(1.0, 1, 0, 0),
        nu = s.of(nu, 2, -1, 0),
        u = s.of(1.0, 1, -1, 0),
        dt = s.of(0.01, 0, 1, 0),
        end = s.of(1.0, 0, 1, 0),
    )
}

fn turbulent(s: Scale, algorithm: &str, model: &str) -> String {
    let start = match model {
        "k_epsilon" => format!(
            "k_initial = {:e}\nepsilon_initial = {:e}\n",
            s.of(0.01, 2, -2, 0),
            s.of(0.01, 2, -3, 0)
        ),
        "k_omega_sst" => format!(
            "k_initial = {:e}\nomega_initial = {:e}\n",
            s.of(0.01, 2, -2, 0),
            s.of(5.0, 0, -1, 0)
        ),
        _ => String::new(),
    };
    // the lid brings turbulence of its own: 5 % (the default) at this length
    let lid = "[boundaries.ymax]\n";
    let length = format!("{lid}turbulence_length = {:e}\n", s.of(0.07, 1, 0, 0));
    cavity(
        s,
        algorithm,
        1e-4,
        &format!("[turbulence]\nmodel = \"{model}\"\n{start}"),
    )
    .replace(lid, &length)
}

fn duct(s: Scale) -> String {
    let p = |x| s.of(x, -1, -2, 1);
    format!(
        "[mesh]\ngenerator = \"box_2d\"\nnx = 20\nny = 2\nlx = {lx:e}\nly = {ly:e}\n\
         [solver]\nalgorithm = \"compressible\"\nend_time = {end:e}\n[compressible]\nflux = \"hllc\"\ngas_constant = {r:e}\n\
         [compressible.initial.left]\ndensity = {rho:e}\nvelocity = [{u:e}, 0.0, 0.0]\npressure = {out:e}\n\
         [boundaries.xmin]\ncompressible_bc = \"total_inlet\"\ntotal_pressure_value = {total:e}\ntemperature_value = 300.0\nflow_direction = [1.0, 0.0, 0.0]\n\
         [boundaries.xmax]\ncompressible_bc = \"pressure_outlet\"\npressure_value = {out:e}\n\
         [boundaries.ymin]\ncompressible_bc = \"slip\"\n[boundaries.ymax]\ncompressible_bc = \"slip\"\n",
        lx = s.of(2.0, 1, 0, 0),
        ly = s.of(0.2, 1, 0, 0),
        end = s.of(0.004, 0, 1, 0),
        r = s.of(287.0, 2, -2, 0),
        rho = s.of(1.15, -3, 0, 1),
        u = s.of(60.0, 1, -1, 0),
        out = p(98_000.0),
        total = p(101_325.0),
    )
}

fn heated_box(s: Scale) -> String {
    let p = s.of(101_325.0, -1, -2, 1);
    let mut t = cavity(s, "pimple", 1e-5, "");
    // the fluid of this engine has its own section
    let (a, b) = (t.find("[physics]").unwrap(), t.find("[boundaries.xmin]").unwrap());
    t.replace_range(a..b, "");
    format!(
        "{t}[fluid]\ndensity = \"ideal_gas\"\nmode = \"compressible\"\ngas_constant = {r:e}\nviscosity = {mu:e}\nconductivity = {k:e}\n\
         reference_pressure = {p:e}\n[energy]\nenabled = true\nrelax = 1.0\nheat_source = {q:e}\n[initial]\ntemperature = 300.0\npressure = {p:e}\n",
        r = s.of(287.0, 2, -2, 0),
        mu = s.of(1.8e-3, -1, -1, 1),
        k = s.of(2.6, 1, -3, 1),
        q = s.of(1e5, -1, -3, 1),
    )
}

fn dam(s: Scale) -> String {
    let mut t = cavity(s, "piso", 1e-5, "").replace("dt = ", "convection = \"upwind\"\ndt = ");
    let (a, b) = (t.find("[physics]").unwrap(), t.find("[boundaries.xmin]").unwrap());
    t.replace_range(
        a..b,
        &format!("[physics]\ngravity = [0.0, {:e}, 0.0]\n", s.of(-9.81, 1, -2, 0)),
    );
    let half = s.of(0.5, 1, 0, 0);
    format!(
        "{t}[multiphase]\nenabled = true\ndensity_1 = {:e}\ndensity_2 = {:e}\nviscosity_1 = {:e}\nviscosity_2 = {:e}\n\
         [multiphase.initial]\nshape = \"box\"\nbox_min = [{m:e}, {m:e}, {m:e}]\nbox_max = [{half:e}, {half:e}, {p:e}]\n",
        s.of(1000.0, -3, 0, 1),
        s.of(1.0, -3, 0, 1),
        s.of(1e-3, -1, -1, 1),
        s.of(1.8e-5, -1, -1, 1),
        m = s.of(-1.0, 1, 0, 0),
        p = s.of(1.0, 1, 0, 0),
    )
}

fn try_simulation(text: &str) -> Result<Simulation, String> {
    let case = Case::parse_toml(text).map_err(|e| format!("{e:?}\n{text}"))?;
    Simulation::new(&case).map_err(|e| format!("{e:?}\n{text}"))
}

fn simulation(text: &str) -> Simulation {
    try_simulation(text).unwrap_or_else(|e| panic!("{e}"))
}

/// ADR 1561 U1, U2.
#[test]
fn u1_a_field_changes_with_the_units_as_its_own_unit_says() {
    type Text = Box<dyn Fn(Scale) -> String>;
    let flow = ["ux", "speed", "p", "vorticity_z"];
    let all: Vec<(&str, Text, Vec<&str>, &str)> = vec![
        (
            "simplec",
            Box::new(|s| cavity(s, "simplec", 0.01, "")),
            flow.to_vec(),
            "m^2/s^2",
        ),
        (
            "coupled",
            Box::new(|s| cavity(s, "coupled", 0.01, "pressure_rel_tol = 1e-12\n")),
            flow.to_vec(),
            "m^2/s^2",
        ),
        (
            "piso",
            Box::new(|s| cavity(s, "piso", 0.01, "")),
            flow.to_vec(),
            "m^2/s^2",
        ),
        (
            "simplec, k-epsilon",
            Box::new(|s| turbulent(s, "simplec", "k_epsilon")),
            vec!["ux", "p", "k", "epsilon", "nut", "y_plus", "wall_distance"],
            "m^2/s^2",
        ),
        (
            "pimple, SST",
            Box::new(|s| turbulent(s, "pimple", "k_omega_sst")),
            vec!["ux", "p", "k", "omega", "nut", "y_plus", "wall_distance"],
            "m^2/s^2",
        ),
        (
            "simplec, Spalart-Allmaras",
            Box::new(|s| turbulent(s, "simplec", "spalart_allmaras")),
            vec!["ux", "p", "nuTilda", "nut", "wall_distance"],
            "m^2/s^2",
        ),
        (
            "compressible",
            Box::new(duct),
            vec!["ux", "p", "rho", "T", "mach"],
            "Pa",
        ),
        (
            "variable density",
            Box::new(heated_box),
            vec!["ux", "p", "p_abs", "rho", "T", "mach"],
            "Pa",
        ),
        (
            "free surface",
            Box::new(dam),
            vec!["ux", "p", "p_rgh", "rho", "alpha"],
            "Pa",
        ),
    ];
    let mut bad = Vec::new();
    for (name, text, fields, pressure) in all {
        let (mut a, mut b) = match (try_simulation(&text(SI)), try_simulation(&text(SMALL))) {
            (Ok(a), Ok(b)) => (a, b),
            (Err(e), _) | (_, Err(e)) => {
                bad.push(format!("{name}: refused: {e}"));
                continue;
            }
        };
        for _ in 0..STEPS {
            a.step();
            b.step();
        }
        assert_eq!(a.field_unit("p"), Some(pressure), "U2 {name}");
        for f in fields {
            let (Some(unit), Ok(x), Ok(y)) = (a.field_unit(f), a.field(f), b.field(f)) else {
                bad.push(format!("{name}: {f} has no unit or no values"));
                continue;
            };
            let most = x.iter().fold(0.0f64, |m, v| m.max(v.abs()));
            if !(most > 0.0 && most.is_finite()) {
                bad.push(format!("{name}: {f} is {most} throughout"));
                continue;
            }
            let r = factor(unit);
            let off = x.iter().zip(&y).fold(0.0f64, |m, (x, y)| m.max((y / r - x).abs())) / most;
            println!("U1 {name}: {f} [{unit}] factor {r}: off by {off:.2e} (limit {LIMIT:.0e})");
            if off.is_nan() || off > LIMIT {
                bad.push(format!("{name}: {f} [{unit}] {off:.2e}"));
            }
        }
    }
    assert!(bad.is_empty(), "{}", bad.join("\n"));
}

/// ADR 1561 U3.
#[test]
fn u3_what_only_the_user_knows_has_no_unit() {
    let sim = simulation(&cavity(
        SI,
        "simplec",
        0.01,
        "[scalars.G]\ndiffusivity = 0.1\ninitial = 0.5\n[scalars.dye]\ndiffusivity = 0.1\ninitial = 0.5\n\
         [species.salt]\ndiffusivity = 0.1\ninitial = 0.25\n[species.water]\nremainder = true\ninitial = 0.75\n",
    ));
    for (name, unit) in [
        ("G", None),
        ("dye", None),
        ("salt", Some("-")),
        ("water", Some("-")),
        ("nothing", None),
    ] {
        assert_eq!(sim.field(name).is_ok(), name != "nothing", "{name}");
        assert_eq!(sim.field_unit(name), unit, "{name}");
    }
}

fn tmp(tag: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!("rcfd-f1435-{}-{tag}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    d
}

fn drive(text: &str, out: &Path) {
    let opts = RunOptions {
        out_dir: Some(out.to_path_buf()),
        ..Default::default()
    };
    runctl::drive(&Mutex::new(simulation(text)), &opts, &|| false, &mut |_| {});
}

fn units(store: &Path, i: usize) -> BTreeMap<String, String> {
    let mut r = Reader::open(store).unwrap();
    let all = r.known_fields(i).unwrap();
    all.into_iter().map(|f| (f.name, f.unit)).collect()
}

/// ADR 1561 U5, U7.
#[test]
fn u5_the_units_are_those_of_this_store_or_none() {
    let store = |alg: &str, u: &str| cavity(SI, alg, 0.01, "[output]\nstore_interval = 1\n").replace("[1e0,", u);
    let (a, b) = (tmp("a"), tmp("b"));
    let done = AtomicBool::new(false);
    std::thread::scope(|s| {
        // U7: whoever sees a snapshot sees its units
        let seen = s.spawn(|| {
            let mut seen = 0;
            while !done.load(Ordering::Relaxed) {
                if let Ok(mut r) = Reader::open(&a.join("fields")) {
                    if !r.snapshots().is_empty() {
                        let p = r.known_fields(0).unwrap().into_iter().find(|f| f.name == "p").unwrap();
                        assert_eq!(p.unit, "m^2/s^2");
                        seen += 1;
                    }
                }
            }
            seen
        });
        drive(&store("piso", "[1e0,"), &a);
        done.store(true, Ordering::Relaxed);
        println!("U7: {} looks at a store that grows", seen.join().unwrap());
    });
    drive(&store("piso", "[2e0,"), &b);
    let (fa, fb) = (a.join("fields"), b.join("fields"));
    assert_eq!(units(&fa, 0)["p"], "m^2/s^2");
    assert_eq!(units(&fa, 0)["ux"], "m/s");
    // the store's own record is what it was
    let own = Reader::open(&fa).unwrap().fields(0).unwrap();
    assert_eq!(own.iter().find(|f| f.name == "p").unwrap().unit, "unknown");
    // the layout of a run of a project: the store beside the output folder
    let run = tmp("run");
    std::fs::create_dir_all(run.join("output")).unwrap();
    std::fs::create_dir_all(run.join("fields")).unwrap();
    std::fs::copy(fa.join("store.rts"), run.join("fields/store.rts")).unwrap();
    assert_eq!(
        units(&run.join("fields"), 0)["p"],
        "unknown",
        "a store without the file"
    );
    std::fs::copy(a.join(UNITS_FILE), run.join("output").join(UNITS_FILE)).unwrap();
    assert_eq!(units(&run.join("fields"), 0)["p"], "m^2/s^2");
    // of another store, and damaged
    std::fs::copy(b.join(UNITS_FILE), a.join(UNITS_FILE)).unwrap();
    assert_eq!(units(&fa, 0)["p"], "unknown", "the units of another store");
    assert_eq!(units(&fb, 0)["p"], "m^2/s^2");
    for text in ["", "{", "[]", "{\"format\": \"rcfd-field-units\"}"] {
        std::fs::write(b.join(UNITS_FILE), text).unwrap();
        assert_eq!(units(&fb, 0)["p"], "unknown", "{text:?}");
    }
    for d in [a, b, run] {
        let _ = std::fs::remove_dir_all(d);
    }
}

/// ADR 1561 U6: two parts of one store, each with what its writer knew.
#[test]
fn u6_a_continued_store_keeps_what_both_parts_say() {
    let mesh = box_mesh([2, 2, 2], [1.0; 3], [Grading::Uniform; 3]).unwrap();
    let v = [1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0];
    let say = |all: &[(&str, &str)]| -> BTreeMap<String, String> {
        all.iter().map(|(n, u)| (n.to_string(), u.to_string())).collect()
    };
    let add = |w: &mut Writer, step: u64, out: &Path, known: Option<&BTreeMap<String, String>>| {
        let mut s = w.snapshot(step, step as f64).unwrap();
        for n in ["p", "k"] {
            s.field(n, "unknown", Location::Cell, &v, Precision::F64).unwrap();
        }
        if let Some(k) = known {
            s.say_units(out, k).unwrap();
        }
        s.commit().unwrap();
    };
    let both = say(&[("p", "m^2/s^2"), ("k", "m^2/s^2")]);
    let known = |d: &Path, i: usize| {
        let u = units(&d.join("fields"), i);
        [u["p"].clone(), u["k"].clone()]
    };

    // an older store, continued by a run that knows
    let old = tmp("old");
    let mut w = Writer::create(&old.join("fields"), &mesh, WriteOptions::default()).unwrap();
    add(&mut w, 1, &old, None);
    drop(w);
    let mut w = Writer::open_append(&old.join("fields"), WriteOptions::default()).unwrap();
    add(&mut w, 2, &old, Some(&both));
    add(&mut w, 3, &old, None);
    drop(w);
    assert_eq!(known(&old, 0), ["unknown", "unknown"]);
    for i in [1, 2] {
        assert_eq!(known(&old, i), ["m^2/s^2", "m^2/s^2"], "snapshot {i}");
    }

    // continued by a run whose pressure is another one
    let new = tmp("new");
    let mut w = Writer::create(&new.join("fields"), &mesh, WriteOptions::default()).unwrap();
    add(&mut w, 1, &new, Some(&both));
    drop(w);
    let mut w = Writer::open_append(&new.join("fields"), WriteOptions::default()).unwrap();
    add(&mut w, 2, &new, Some(&say(&[("p", "Pa"), ("k", "m^2/s^2")])));
    drop(w);
    for i in [0, 1] {
        assert_eq!(known(&new, i), ["unknown", "m^2/s^2"], "snapshot {i}");
    }
    for d in [old, new] {
        let _ = std::fs::remove_dir_all(d);
    }
}
