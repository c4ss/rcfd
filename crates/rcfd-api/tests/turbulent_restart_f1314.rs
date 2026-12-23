// ADR 1383: the record of this file, the primary ADR of its tests.
//! F-1314 (ADR 1383): a run with a two-equation turbulence model that is stopped, saved and continued gives the bits of the
//! uninterrupted run. Rows B1 to B4 (bits), N1 and N2 (negative controls), F1 and F2 (files without a turbulence state), the kind
//! of F3, P3 (`run.headless`) and R1 (what is refused). The rows of the command line, the runner and the design loop are in the
//! files of the same item in `rcfd-cli`, `rcfd-runner` and `rcfd-workspace`.

use rcfd_api::case::Case;
use rcfd_api::service::{Service, ServiceConfig};
use rcfd_api::sim::Simulation;
use rcfd_io::container::Container;
use rcfd_mesh::fan_cgrid::CGridSpec;
use rcfd_mesh::fan_design::ComputerFan;
use rcfd_mesh::fan_mesh::FirstCell;
use rcfd_mesh::fan_offset::build_with_offset;
use rcfd_post::interpolate::InterpMode;
use rcfd_post::remap::RemapMethod;
use serde_json::{json, Value};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};

/// A sector with cyclic seams between two walls in a rotating frame, with a flow along the axis. The wall cells lie in the log
/// layer, so that the eddy viscosity of the wall faces is not zero.
const SECTOR: &str = r#"[mesh]
generator = "annulus_3d_sector_cylindrical_interface"
nx = 24
ny = 6
nx_right = 20
ny_right = 6
sector_angle = 60.0
nz = 3
nz_right = 3
r_in = 1.0
r_interface = 1.5
r_out = 2.0
lz = 0.5
[physics]
nu = 1e-5
[initial]
velocity = [0.0, 0.0, 1.0]
[boundaries.inner]
velocity = "fixed"
[boundaries.outer]
velocity = "fixed"
[boundaries.zmin]
velocity = "fixed"
velocity_value = [0.0, 0.0, 1.0]
turbulence_length = 0.05
[boundaries.zmax]
velocity = "zero_gradient"
pressure = "fixed"
[sources.frame]
type = "rotating_frame"
rotation_axis = [0.0, 0.0, 1.0]
angular_velocity = 0.5
centrifugal = true
"#;

const STEADY: &str = "algorithm = \"simplec\"\nconvection = \"upwind\"\nmax_iterations = 1000\n";
const PIMPLE: &str = "algorithm = \"pimple\"\nn_outer = 2\nconvection = \"upwind\"\ndt = 0.02\nend_time = 100.0\n";
const KE: &str = "model = \"k_epsilon\"\nk_initial = 0.01\nepsilon_initial = 0.01\n";
const SST: &str = "model = \"k_omega_sst\"\nk_initial = 0.01\nomega_initial = 10.0\n";

const HYSTERESIS: &str = "wall_treatment = \"hysteresis\"\n";

/// With this viscosity some wall cells are inside the dead band of the hysteresis when the file is written.
fn in_the_dead_band(t: &str) -> String {
    t.replace("nu = 1e-5", "nu = 1.3e-4")
}

fn text(turbulence: &str, solver: &str) -> String {
    let table = if turbulence.is_empty() {
        String::new()
    } else {
        format!("[turbulence]\n{turbulence}")
    };
    format!("{SECTOR}{table}[solver]\n{solver}")
}

fn case(text: &str) -> Case {
    Case::parse_toml(text).unwrap_or_else(|e| panic!("{e:?}\n{text}"))
}

fn sim(text: &str) -> Simulation {
    Simulation::new(&case(text)).unwrap_or_else(|e| panic!("{e:?}\n{text}"))
}

fn tmp(tag: &str) -> PathBuf {
    static CALLS: AtomicUsize = AtomicUsize::new(0);
    let n = CALLS.fetch_add(1, Ordering::Relaxed);
    let d = std::env::temp_dir().join(format!("rcfd_f1314_{tag}_{}_{n}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    d
}

fn steps(s: &mut Simulation, n: usize) {
    for _ in 0..n {
        s.step();
        assert!(s.failure().is_none(), "{:?}", s.failure());
    }
}

/// Everything a user can read of the state, as bits.
type State = Vec<(String, Vec<u64>)>;

fn state(s: &Simulation) -> State {
    let bits = |v: &[f64]| v.iter().map(|x| x.to_bits()).collect::<Vec<_>>();
    let mut out = vec![
        ("flux".to_string(), bits(s.flux())),
        ("time".to_string(), bits(&[s.time()])),
    ];
    for name in ["ux", "uy", "uz", "p", "T", "k", "epsilon", "omega", "nut", "y_plus"] {
        if let Ok(v) = s.field(name) {
            out.push((name.to_string(), bits(&v)));
        }
    }
    out
}

/// The names of the parts that differ.
fn differing(a: &State, b: &State) -> Vec<String> {
    assert_eq!(a.len(), b.len());
    a.iter()
        .zip(b)
        .filter(|(x, y)| x != y)
        .map(|(x, _)| x.0.clone())
        .collect()
}

/// A bits row: `n` steps, a file, `n` more; a new simulation loads the file and makes the last `n`.
fn bits_row(id: &str, make: &dyn Fn() -> Simulation, n: usize) -> Vec<String> {
    let dir = tmp("bits");
    let file = dir.join("r.rcfd");
    let mut a = make();
    steps(&mut a, n);
    assert!(a.supports_restart(), "{id}: no restart file");
    a.save_restart(&file).unwrap_or_else(|e| panic!("{id}: {e}"));
    let saved = state(&a);
    let mut b = make();
    let report = b.restart_from(&file, RemapMethod::Gradient, None);
    let report = report.unwrap_or_else(|e| panic!("{id}: {e}"));
    assert_eq!(report["restart"], "exact", "{id}: {report}");
    let mut bad: Vec<String> = Vec::new();
    bad.extend(
        differing(&saved, &state(&b))
            .iter()
            .map(|f| format!("{id}: {f} after loading")),
    );
    steps(&mut a, n);
    steps(&mut b, n);
    assert!(
        !differing(&saved, &state(&a)).is_empty(),
        "{id}: the steps after the file do nothing"
    );
    bad.extend(
        differing(&state(&a), &state(&b))
            .iter()
            .map(|f| format!("{id}: {f} at the end")),
    );
    if a.iteration() != b.iteration() {
        bad.push(format!("{id}: iteration {} and {}", a.iteration(), b.iteration()));
    }
    println!("{id}: {} cells, {} parts differ", a.geom.n_cells(), bad.len());
    std::fs::remove_dir_all(&dir).unwrap();
    bad
}

#[test]
fn b1_steady_runs_in_a_turning_frame_with_seams() {
    let mut bad = Vec::new();
    for (id, model) in [
        ("standard", KE.to_string()),
        ("rng", format!("{KE}variant = \"rng\"\n")),
        ("realizable", format!("{KE}variant = \"realizable\"\n")),
        ("scalable", format!("{KE}wall_function = \"scalable\"\n")),
        ("enhanced", format!("{KE}wall_function = \"enhanced\"\n")),
        ("hysteresis", format!("{KE}{HYSTERESIS}")),
        ("sst", SST.to_string()),
        ("bsl", format!("{SST}sst_variant = \"bsl\"\n")),
        ("low_re", format!("{SST}wall_omega = \"low_re\"\n")),
    ] {
        let mut t = text(&model, STEADY);
        if id == "hysteresis" {
            t = in_the_dead_band(&t);
        }
        bad.extend(bits_row(&format!("B1 {id}"), &|| sim(&t), 12));
    }
    assert!(bad.is_empty(), "{bad:#?}");
}

#[test]
fn b2_transient_runs_in_a_turning_frame_with_seams() {
    let mut bad = Vec::new();
    for (id, model) in [("k_epsilon", KE), ("sst", SST)] {
        for scheme in ["euler", "bdf2", "bdf2_bounded"] {
            let t = text(model, &format!("{PIMPLE}time_scheme = \"{scheme}\"\n"));
            bad.extend(bits_row(&format!("B2 {id} {scheme}"), &|| sim(&t), 12));
        }
    }
    let bdf2 = format!("{PIMPLE}time_scheme = \"bdf2\"\n");
    // the cap `dt` is out of reach, so the step follows the flow; the row says nothing about the old step if it stands still
    let courant = text(
        SST,
        &format!("{bdf2}max_courant = 0.5\n").replace("dt = 0.02", "dt = 5.0"),
    );
    let mut s = sim(&courant);
    let times: Vec<f64> = (0..13)
        .map(|_| {
            steps(&mut s, 1);
            s.time()
        })
        .collect();
    let [last, next] = [times[11] - times[10], times[12] - times[11]];
    assert!(
        (next / last - 1.0).abs() > 1e-6,
        "the step stands still: {last} and {next}"
    );
    let pair = format!("{SST}[turbulence.periodic_seam]\ndiffusivity = \"pair\"\n");
    for (id, t) in [
        (
            "implicit partner",
            text(SST, &format!("{bdf2}periodic_partner = \"implicit\"\n")),
        ),
        ("pair diffusivity", text(&pair, &bdf2)),
        ("Courant", courant.clone()),
    ] {
        bad.extend(bits_row(&format!("B2 {id}"), &|| sim(&t), 12));
    }
    assert!(bad.is_empty(), "{bad:#?}");
}

/// The empty test passage of ADR 1368 with its nine-node seam offset, as a native mesh file.
fn offset_passage(file: &Path) {
    let mut fan = ComputerFan::default().axial_fan(0, 0.03, 0.04);
    for (s, deg) in fan.stations.iter_mut().zip([30.0_f64, 35.0, 40.0]) {
        s.stagger = deg.to_radians();
    }
    let spec = CGridSpec {
        n_up: 8,
        n_chord: 24,
        n_down: 12,
        n_side: 10,
        n_nose: 4,
        n_core: 2,
        n_span: 14,
        n_gap: 7,
        n_bl: 2,
        growth: 1.2,
        first_cell: FirstCell::Height(2e-4),
        front_gap: 0.3,
        include_blade: false,
    };
    let g = build_with_offset(&fan, &spec, 9).unwrap_or_else(|e| panic!("{e:?}"));
    let native = rcfd_io::native_mesh::NativeMesh {
        mesh: Some(g.mesh),
        ..Default::default()
    };
    rcfd_io::native_mesh::write_file(file, &native).unwrap();
}

#[test]
fn b3_an_offset_seam_in_a_turning_frame() {
    let dir = tmp("offset");
    let file = dir.join("passage.rcfdmesh");
    offset_passage(&file);
    let path = file.to_string_lossy().replace('\\', "/");
    let flow = |solver: &str| {
        format!(
            "[mesh]\nsource = \"file\"\nfile = \"{path}\"\n[physics]\nnu = 1.5e-5\nrho = 1.2\n[initial]\nvelocity = [0.0, 0.0, 5.0]\n\
             [boundaries.inlet]\nvelocity = \"fixed\"\nvelocity_value = [0.0, 0.0, 5.0]\nturbulence_length = 0.005\n\
             [boundaries.outlet]\nvelocity = \"zero_gradient\"\npressure = \"fixed\"\n[boundaries.hub]\nvelocity = \"fixed\"\n\
             [boundaries.shroud]\nvelocity = \"fixed\"\n[sources.frame]\ntype = \"rotating_frame\"\n\
             rotation_axis = [0.0, 0.0, 1.0]\nangular_velocity = 20.0\ncentrifugal = true\n[turbulence]\nmodel = \"k_omega_sst\"\n\
             [solver]\n{solver}"
        )
    };
    let mut bad = Vec::new();
    let transient = PIMPLE.replace("0.02", "1e-5") + "time_scheme = \"bdf2\"\n";
    for (id, t) in [("steady", flow(STEADY)), ("transient", flow(&transient))] {
        bad.extend(bits_row(&format!("B3 {id}"), &|| sim(&t), 6));
    }
    std::fs::remove_dir_all(&dir).unwrap();
    assert!(bad.is_empty(), "{bad:#?}");
}

/// A periodic channel that the bulk-velocity driver moves.
fn channel(model: &str, driver: bool) -> String {
    let bulk = if driver { "bulk_velocity = 1.0\n" } else { "" };
    let model = if model.is_empty() {
        String::new()
    } else {
        format!("[turbulence]\n{model}")
    };
    format!(
        "[mesh]\ngenerator = \"box_2d\"\nnx = 6\nny = 12\nlx = 1.0\nly = 1.0\nperiodic_x = true\n[physics]\nnu = 1e-5\n\
         [initial]\nvelocity = [1.0, 0.0, 0.0]\n[boundaries.ymin]\nvelocity = \"fixed\"\n[boundaries.ymax]\nvelocity = \"fixed\"\n{model}[solver]\n{STEADY}{bulk}"
    )
}

#[test]
fn b4_the_bulk_velocity_driver() {
    let driven = channel(SST, true);
    let bad = bits_row("B4 driver", &|| sim(&driven), 12);
    assert!(bad.is_empty(), "{bad:#?}");
}

/// Row N1: `t` runs 12 steps, writes a file, and each section in `lagged`, `driver` and `turb` is replaced in turn by what a run
/// that has just begun holds. Returns the sections without an effect on the 12 steps after it.
fn without_effect(id: &str, t: &str) -> Vec<String> {
    let dir = tmp("control");
    let [file, begun, changed] = ["r", "begun", "changed"].map(|n| dir.join(format!("{n}.rcfd")));
    let mut a = sim(t);
    a.save_restart(&begun).unwrap();
    let begun = Container::read_file(&begun).unwrap();
    steps(&mut a, 12);
    a.save_restart(&file).unwrap();
    steps(&mut a, 12);
    let c = Container::read_file(&file).unwrap();
    let mut idle = Vec::new();
    for name in c.names() {
        let Some((group, part)) = name.split_once('.') else {
            continue;
        };
        if !matches!(group, "lagged" | "driver" | "turb") {
            continue;
        }
        let fresh = match (begun.get(name), part.split_once('.')) {
            (Some(_), _) => begun.get_f64s(name).unwrap(),
            // a run that has just begun has no old levels: the present field, and half of each step size
            (None, Some((_, "steps"))) => c.get_f64s(name).unwrap().iter().map(|x| 0.5 * x).collect(),
            (None, Some((field, _))) => c.get_f64s(&format!("turb.{field}")).unwrap(),
            (None, None) => c.get_f64s(name).unwrap().iter().map(|x| 0.5 * x).collect(),
        };
        let mut d = Container::new();
        c.names().iter().for_each(|n| d.put(n, c.get(n).unwrap().to_vec()));
        d.put_f64s(name, &fresh);
        d.write_file(&changed).unwrap();
        let mut b = sim(t);
        b.load_restart(&changed).unwrap_or_else(|e| panic!("{id} {name}: {e}"));
        steps(&mut b, 12);
        let n = differing(&state(&a), &state(&b)).len();
        println!("N1 {id}: {name} of a run just begun: {n} parts differ");
        if n == 0 {
            idle.push(name.to_string());
        }
    }
    std::fs::remove_dir_all(&dir).unwrap();
    idle
}

#[test]
fn n1_every_section_that_a_sweep_reads_is_needed() {
    let steady_ke = in_the_dead_band(&text(&format!("{KE}{HYSTERESIS}"), STEADY));
    assert_eq!(without_effect("steady k_epsilon", &steady_ke), ["turb.change"]);
    assert_eq!(
        without_effect("steady sst", &text(SST, STEADY)),
        ["turb.change", "turb.f1", "turb.y_plus"]
    );
    assert_eq!(
        without_effect("driven sst", &channel(SST, true)),
        [
            "lagged.body_ratio",
            "lagged.wall_grad",
            "turb.change",
            "turb.f1",
            "turb.y_plus"
        ]
    );
}

#[test]
fn n1_the_old_levels_of_a_transient_run_are_needed() {
    let solver = format!("{PIMPLE}time_scheme = \"bdf2_bounded\"\n");
    // a transient sweep takes the new eddy viscosity as it is, so it does not read the old wall values nor `started`, and the
    // sweep of k-omega SST does not read the old eddy viscosity; every step drops the oldest level before it could read it
    let ke = [
        "turb.change",
        "turb.epsilon.oldest",
        "turb.k.oldest",
        "turb.started",
        "turb.wall_log",
        "turb.wall_nut",
    ];
    let sst = [
        "turb.change",
        "turb.f1",
        "turb.k.oldest",
        "turb.nut",
        "turb.omega.oldest",
        "turb.started",
        "turb.wall_nut",
        "turb.y_plus",
    ];
    assert_eq!(without_effect("k_epsilon", &text(KE, &solver)), ke);
    assert_eq!(without_effect("sst", &text(SST, &solver)), sst);
}

#[test]
fn n2_a_damaged_file_is_refused_and_changes_nothing() {
    let dir = tmp("damaged");
    let (file, bad) = (dir.join("r.rcfd"), dir.join("bad.rcfd"));
    for (model, solver) in [(KE, STEADY), (SST, STEADY), (SST, PIMPLE)] {
        let t = text(model, solver);
        let mut a = sim(&t);
        steps(&mut a, 3);
        a.save_restart(&file).unwrap();
        let c = Container::read_file(&file).unwrap();
        let mut b = sim(&t);
        let before = state(&b);
        let names: Vec<&str> = c.names().into_iter().filter(|n| n.contains('.')).collect();
        for name in names {
            for cut in [true, false] {
                // the pressure-velocity part of a transient file is as before F-1314 and not checked here
                if name.starts_with('h') {
                    continue;
                }
                let mut d = Container::new();
                for n in c.names().iter().filter(|n| !(cut && **n == name)) {
                    d.put(n, c.get(n).unwrap().to_vec());
                }
                if !cut {
                    if name == "turb.change" {
                        continue;
                    }
                    let v = [c.get_f64s(name).unwrap(), vec![0.0, 0.0]].concat();
                    d.put_f64s(name, &v);
                }
                d.write_file(&bad).unwrap();
                let e = b.load_restart(&bad).expect_err(name).to_string();
                let part = name.trim_start_matches("turb.");
                assert!(e.contains(part), "{name} (missing {cut}): {e}");
                assert_eq!(
                    differing(&before, &state(&b)),
                    Vec::<String>::new(),
                    "{name}: the refusal changed the run"
                );
            }
        }
        let mut meta: Value = serde_json::from_slice(c.get("meta").unwrap()).unwrap();
        meta["version"] = json!(2);
        let mut d = Container::new();
        c.names().iter().for_each(|n| d.put(n, c.get(n).unwrap().to_vec()));
        d.put("meta", meta.to_string().into_bytes());
        d.write_file(&bad).unwrap();
        let e = b.load_restart(&bad).unwrap_err().to_string();
        assert!(e.contains("version 2"), "{e}");
    }
    std::fs::remove_dir_all(&dir).unwrap();
}

fn meta(file: &Path) -> Value {
    serde_json::from_slice(Container::read_file(file).unwrap().get("meta").unwrap()).unwrap()
}

/// The keys and sections of a file without a turbulence state are those of before F-1314, and a turbulent file has a kind that no
/// earlier reader takes (each of them compares with `rcfd-sim-checkpoint` first).
#[test]
fn f1_f3_the_kinds_the_keys_and_the_sections() {
    let dir = tmp("kinds");
    let file = dir.join("r.rcfd");
    let write = |t: &str| {
        let mut a = sim(t);
        steps(&mut a, 2);
        a.save_restart(&file).unwrap();
        let mut keys: Vec<String> = meta(&file).as_object().unwrap().keys().cloned().collect();
        keys.sort();
        let sections = Container::read_file(&file).unwrap().names().join(" ");
        (meta(&file), keys.join(" "), sections)
    };
    let (m, keys, sections) = write(&text("", STEADY));
    assert_eq!((&m["kind"], &m["version"]), (&json!("rcfd-sim-checkpoint"), &json!(1)));
    assert_eq!(
        keys,
        "component_diagonal energy engine iteration kind mesh_hash n_cells n_faces version"
    );
    assert_eq!(sections, "lagged.body_ratio lagged.wall_grad mesh meta p phi u");
    let (m, keys, sections) = write(&text("", PIMPLE));
    assert_eq!((&m["kind"], &m["version"]), (&json!("rcfd-sim-checkpoint"), &json!(1)));
    assert_eq!(
        keys,
        "component_diagonal energy engine has_last iteration kind last_p_iters last_step mesh_hash n_cells n_faces step_no version"
    );
    assert!(!sections.contains("turb") && !sections.contains("lagged"), "{sections}");
    let (m, _, _) = write(&text(SST, STEADY));
    assert_eq!(
        (&m["kind"], &m["version"], &m["turbulence"]),
        (&json!("rcfd-turbulent-checkpoint"), &json!(1), &json!("k_omega_sst"))
    );
    std::fs::remove_dir_all(&dir).unwrap();
}

/// The cavity of the fixture: 5 iterations by the build of ea73601cf.
const CAVITY: &str = "[mesh]\ngenerator = \"cavity_2d\"\nnx = 6\nny = 6\n[physics]\nnu = 0.01\n[boundaries.lid]\nvelocity = \"fixed\"\nvelocity_value = [1.0, 0.0, 0.0]\n[boundaries.walls]\nvelocity = \"fixed\"\n[solver]\nalgorithm = \"simplec\"\nconvection = \"upwind\"\nmax_iterations = 400\n";

#[test]
fn f2_a_file_written_before_is_read_and_continued() {
    let old = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/laminar_restart_ea73601cf.rcfd");
    let mut b = sim(CAVITY);
    b.load_restart(&old).unwrap();
    steps(&mut b, 20);
    assert_eq!(b.iteration(), 25);
    let mut a = sim(CAVITY);
    steps(&mut a, 25);
    // the file comes from one machine; other machines may round the 5 iterations before it differently
    for f in ["ux", "uy", "p"] {
        let (x, y) = (a.field(f).unwrap(), b.field(f).unwrap());
        let most = x.iter().zip(&y).map(|(p, q)| (p - q).abs()).fold(0.0, f64::max);
        println!("F2 {f}: {most:e}, equal bits {}", x == y);
        assert!(most <= 1e-12, "{f}: {most:e}");
    }
}

#[test]
fn p3_run_headless_continues_a_turbulent_run() {
    let dir = tmp("service");
    let t = text(SST, STEADY);
    let svc = Service::new(ServiceConfig {
        root: Some(dir.clone()),
        ..ServiceConfig::default()
    });
    let run = |params: Value| -> Value {
        let s = svc.call("session.create", &json!({"toml": t})).unwrap();
        let mut p = params;
        p["session"] = s["session"].clone();
        svc.call("run.headless", &p).unwrap()
    };
    run(json!({"max_steps": 12, "checkpoint": "half.rcfd"}));
    run(json!({"max_steps": 12, "continue_from": "half.rcfd", "checkpoint": "two.rcfd"}));
    run(json!({"max_steps": 24, "checkpoint": "one.rcfd"}));
    assert_eq!(meta(&dir.join("half.rcfd"))["iteration"], 12);
    let [one, two] = ["one", "two"].map(|n| std::fs::read(dir.join(format!("{n}.rcfd"))).unwrap());
    assert!(one == two, "P3: the files of the two runs differ");
    std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn a_steady_file_starts_a_transient_run() {
    let dir = tmp("initialised");
    let file = dir.join("r.rcfd");
    for model in [KE, SST] {
        let mut a = sim(&text(model, STEADY));
        steps(&mut a, 12);
        a.save_restart(&file).unwrap();
        let mut b = sim(&text(model, PIMPLE));
        let r = b.restart_from(&file, RemapMethod::Gradient, None).unwrap();
        assert_eq!(r["restart"], "initialised", "{r}");
        assert_eq!(b.time(), 0.0);
        assert_eq!(differing(&state(&a), &state(&b)), Vec::<String>::new());
        steps(&mut b, 3);
    }
    std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn r1_what_is_refused_says_why() {
    let dir = tmp("refused");
    let write = |name: &str, t: &str| -> PathBuf {
        let file = dir.join(name);
        let mut a = sim(t);
        steps(&mut a, 2);
        a.save_restart(&file).unwrap();
        file
    };
    let laminar = write("laminar", &text("", STEADY));
    let sst = write("sst", &text(SST, STEADY));
    let transient = write("transient", &text(SST, PIMPLE));
    let load = |t: &str, file: &Path| {
        let [mut a, mut b] = [sim(t), sim(t)];
        let before = state(&a);
        let exact = a.load_restart(file).unwrap_err().to_string();
        let any = b
            .restart_from(file, RemapMethod::Gradient, None)
            .unwrap_err()
            .to_string();
        for s in [&a, &b] {
            assert_eq!(differing(&before, &state(s)), Vec::<String>::new());
        }
        (exact, any)
    };
    for (what, t, file, why) in [
        (
            "laminar file, SST case",
            text(SST, STEADY),
            &laminar,
            "no turbulence state",
        ),
        ("SST file, laminar case", text("", STEADY), &sst, "k_omega_sst"),
        ("SST file, k-epsilon case", text(KE, STEADY), &sst, "k_epsilon"),
        (
            "another mesh",
            text(SST, STEADY).replace("nz = 3", "nz = 4"),
            &sst,
            "mesh",
        ),
        (
            "transient file, steady case",
            text(SST, STEADY),
            &transient,
            "steady run",
        ),
    ] {
        let (exact, any) = load(&t, file);
        println!("R1 {what}: {exact} | {any}");
        assert!(any.contains(why), "{what}: {any}");
        if what != "transient file, steady case" {
            assert!(exact.contains(why), "{what}: {exact}");
        }
    }
    // the older pair of methods and the interpolation
    let e = sim(&text("", STEADY)).load_checkpoint(&sst).unwrap_err().to_string();
    assert!(e.contains("k_omega_sst"), "{e}");
    let src = case(&text(SST, STEADY));
    let mut target = sim(&text("", STEADY));
    let e = target
        .interpolate_from(&src, &sst, InterpMode::Conservative)
        .unwrap_err()
        .to_string();
    assert!(e.contains("k_omega_sst"), "{e}");
    // runs that write none
    let sa = "model = \"spalart_allmaras\"\n";
    let scalars = "[scalars.dye]\ndiffusivity = 1e-3\n";
    let periodic = |model: &str, solver: &str| channel(model, false).replace(STEADY, solver);
    for (what, t, why) in [
        ("Spalart-Allmaras", text(sa, STEADY), "spalart_allmaras"),
        (
            "mixing length",
            periodic("model = \"mixing_length\"\nlength_scale = 0.5\n", STEADY),
            "mixing_length",
        ),
        (
            "Smagorinsky",
            periodic("model = \"smagorinsky\"\n", &PIMPLE.replace("pimple", "piso")),
            "smagorinsky",
        ),
        ("steady with a scalar", text(SST, STEADY) + scalars, "scalars"),
        ("transient with a scalar", text(SST, PIMPLE) + scalars, "scalars"),
    ] {
        let s = sim(&t);
        assert!(!s.supports_restart(), "{what}");
        let e = s.save_restart(&dir.join("none")).unwrap_err().to_string();
        println!("R1 {what}: {e}");
        assert!(e.contains(why), "{what}: {e}");
        assert!(!dir.join("none").exists());
    }
    std::fs::remove_dir_all(&dir).unwrap();
}
