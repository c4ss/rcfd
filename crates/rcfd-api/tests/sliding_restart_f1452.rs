// ADR 1591: the record of this file, the primary ADR of its tests.
//! F-1452 (ADR 1591): a run on a sliding mesh that is stopped, written and continued has the bits of the run that was not stopped.
//! R1, R2 (fields, reports and monitors for both pairs, algorithms, schemes, laminar and SST, three stops), R3 (the options), R5 (a
//! second file), E1, E2 (what is refused, by name), N1 (every old level counts). Limits as registered before this code ran.

mod f1452;

use f1452::{bdf2, change, piso, sliding, text, SST, STOPS, WHOLE};
use rcfd_api::case::Case;
use rcfd_api::runctl::{drive, RunOptions};
use rcfd_api::sim::Simulation;
use rcfd_io::container::Container;
use rcfd_io::native_mesh::{write_file, NativeMesh};
use rcfd_mesh::gen::{annulus_3d_sector, Grading};
use rcfd_mesh::{Mesh, PatchKind};
use rcfd_post::remap::RemapMethod;
use serde_json::Value;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Mutex;

fn sim(t: &str) -> Simulation {
    let c = Case::parse_toml(t).unwrap_or_else(|e| panic!("{e:?}\n{t}"));
    Simulation::new(&c).unwrap_or_else(|e| panic!("{e:?}\n{t}"))
}

fn tmp(tag: &str) -> PathBuf {
    static CALLS: AtomicUsize = AtomicUsize::new(0);
    let n = CALLS.fetch_add(1, Ordering::Relaxed);
    let d = std::env::temp_dir().join(format!("rcfd_f1452_{tag}_{}_{n}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    d
}

fn step(s: &mut Simulation) {
    s.step();
    assert!(s.failure().is_none(), "{:?}", s.failure());
}

/// The state and what a user reads from it, as bits.
type State = Vec<(String, Vec<u64>)>;

fn to_bits(v: &[f64]) -> Vec<u64> {
    v.iter().map(|x| x.to_bits()).collect()
}

/// The fields, the mesh and the reports.
fn state(s: &Simulation) -> State {
    let f = s.pimple_solver().unwrap();
    let flat = |v: &[[f64; 3]]| v.iter().flatten().map(|x| x.to_bits()).collect::<Vec<u64>>();
    let mut out = vec![
        ("time".to_string(), to_bits(&[f.time])),
        ("velocity".to_string(), flat(&f.u.values)),
        ("wall velocity".to_string(), flat(&f.u.boundary_values(&f.geom))),
        ("pressure".to_string(), to_bits(&f.p.values)),
        ("flux".to_string(), to_bits(&f.phi)),
        ("points".to_string(), flat(f.geom.mesh.points())),
        ("points of the run".to_string(), flat(s.geom.mesh.points())),
        (
            "face viscosity".to_string(),
            to_bits(f.nu_face.as_deref().unwrap_or(&[])),
        ),
    ];
    for q in ["k", "omega", "nut", "y_plus", "wall_distance"] {
        if let Ok(v) = s.field(q) {
            out.push((q.to_string(), to_bits(&v)));
        }
    }
    for (r, v) in s.eval_all_reports().into_iter().enumerate() {
        out.push((format!("report {r}"), to_bits(&[v.unwrap()])));
    }
    out
}

/// [`state`] and the last value of every monitor, which a step has written.
fn after_step(s: &Simulation) -> State {
    let mut out = state(s);
    for n in s.monitors.names() {
        out.push((format!("monitor {n}"), to_bits(&[s.monitors.last(n).unwrap()])));
    }
    out
}

/// The names of the parts that differ.
fn differing(a: &State, b: &State) -> Vec<String> {
    let names = |s: &State| s.iter().map(|x| x.0.clone()).collect::<Vec<_>>();
    assert_eq!(names(a), names(b));
    (a.iter().zip(b).filter(|(x, y)| x != y).map(|(x, _)| x.0.clone())).collect()
}

fn sections(f: &Path) -> Vec<(String, Vec<u8>)> {
    let c = Container::read_file(f).unwrap();
    (c.names().iter())
        .map(|n| (n.to_string(), c.get(n).unwrap().to_vec()))
        .collect()
}

/// R1, R2 and R5: the whole run once, and for every stop a new simulation from the file, compared right after loading and after
/// every step. The result names what differs.
fn row(id: &str, t: &str, stops: &[usize], whole: usize) -> Vec<String> {
    let dir = tmp("row");
    let file = |n: usize| dir.join(format!("{n}.rcfd"));
    let mut a = sim(t);
    let mut path = Vec::new();
    for n in 1..=whole {
        step(&mut a);
        path.push((after_step(&a), a.iteration()));
        if stops.contains(&n) {
            assert!(a.supports_restart(), "{id}: no restart file");
            a.save_restart(&file(n)).unwrap_or_else(|e| panic!("{id}: {e}"));
        }
    }
    let end = dir.join("end.rcfd");
    a.save_restart(&end).unwrap();
    let end = sections(&end);
    let mut bad = Vec::new();
    for &n in stops {
        let mut b = sim(t);
        let report = b.restart_from(&file(n), RemapMethod::Gradient, None);
        let report = report.unwrap_or_else(|e| panic!("{id} at {n}: {e}"));
        assert_eq!(report["restart"], "exact", "{id}: {report}");
        let loaded = state(&b);
        let at = |k: usize| &path[k - 1];
        let first = at(n).0[..loaded.len()].to_vec();
        bad.extend((differing(&first, &loaded).iter()).map(|f| format!("{id} at {n}: {f} after loading")));
        let second = dir.join("second.rcfd");
        b.save_restart(&second).unwrap();
        let (x, y) = (sections(&file(n)), sections(&second));
        bad.extend(
            (x.iter().zip(&y).filter(|(p, q)| p != q)).map(|(p, _)| format!("{id} at {n}: {} of a second file", p.0)),
        );
        if x.len() != y.len() {
            bad.push(format!("{id} at {n}: the sections of a second file"));
        }
        for k in n + 1..=whole {
            step(&mut b);
            let d = differing(&at(k).0, &after_step(&b));
            if !d.is_empty() || at(k).1 != b.iteration() {
                bad.push(format!(
                    "{id} at {n}: step {k}, iteration {} and {}: {d:?}",
                    at(k).1,
                    b.iteration()
                ));
                break;
            }
        }
        // amendment 2: what a step carries over and no field shows
        b.save_restart(&second).unwrap();
        let last = sections(&second);
        bad.extend(
            (end.iter().zip(&last).filter(|(p, q)| p != q))
                .map(|(p, _)| format!("{id} at {n}: {} of the last file", p.0)),
        );
        if end.len() != last.len() {
            bad.push(format!("{id} at {n}: the sections of the last file"));
        }
    }
    println!(
        "{id}: {} cells, {} reports and monitors, stops {stops:?} of {whole} steps: {}",
        a.geom.n_cells(),
        path[0]
            .0
            .iter()
            .filter(|x| x.0.starts_with("report") || x.0.starts_with("monitor"))
            .count(),
        if bad.is_empty() {
            "equal bits, met".to_string()
        } else {
            format!("MISSED {bad:#?}")
        }
    );
    std::fs::remove_dir_all(&dir).unwrap();
    bad
}

fn r1(sector: bool, sst: bool) {
    let mut bad = Vec::new();
    for (alg, is_piso) in [("piso", true), ("pimple", false)] {
        for (scheme, second) in [("euler", false), ("bdf2", true)] {
            let mut t = text(sector);
            if is_piso {
                t = piso(&t);
            }
            if second {
                t = bdf2(&t);
            }
            if sst {
                t += SST;
            }
            let pair = if sector { "sector" } else { "annulus" };
            let model = if sst { "SST" } else { "laminar" };
            bad.extend(row(&format!("R1 {pair}, {model}, {alg}, {scheme}"), &t, &STOPS, WHOLE));
        }
    }
    assert!(bad.is_empty(), "{bad:#?}");
}

#[test]
fn r1_r2_annulus_laminar() {
    r1(false, false);
}

#[test]
fn r1_r2_annulus_sst() {
    r1(false, true);
}

#[test]
fn r1_r2_sector_laminar() {
    r1(true, false);
}

#[test]
fn r1_r2_sector_sst() {
    r1(true, true);
}

const KEEP: &str = "keep_interface_flux = true";
const CARRY: &str = "carry_interface_defect = true";

/// The sector that is the annulus (ADR 1357).
fn as_annulus() -> String {
    let t = sliding(&bdf2(&text(true)), "sector_as_annulus = true");
    change(&t, "[solver]\n", "[solver]\nperiodic_partner = \"implicit\"\n")
}

/// Wall cells so thin that the height differs by rounding from step to step by more than 1e-12 of itself.
fn thin() -> String {
    let t = bdf2(&text(false)) + SST;
    change(&t, "ny = 4\nny_right = 4", "ny = 12\nny_right = 12\ngrading = 1e5")
}

#[test]
fn r3_the_options() {
    let steps = 20;
    let two = bdf2(&text(true));
    let coincident =
        change(&two, "dt = 0.1553", "dt = 0.1308996938995747") + "\n[mesh.sliding.coincidences]\ncoupled = true\n";
    let inlet = change(
        &text(false),
        "[boundaries.outer]\nvelocity = \"fixed\"",
        "[boundaries.outer]\nvelocity = \"zero_gradient\"\npressure = \"fixed\"",
    ) + "\n[mesh.sliding.radial_inlet]\nvelocity = 0.2\n";
    let mut bad = Vec::new();
    for (id, t) in [
        ("kept flux", sliding(&two, KEEP)),
        ("carried defect", sliding(&two, CARRY)),
        ("both, SST", sliding(&two, &format!("{KEEP}\n{CARRY}")) + SST),
        ("sector as annulus, laminar", as_annulus()),
        ("sector as annulus, SST", as_annulus() + SST),
        ("coupled coincidences", coincident),
        ("radial inlet", inlet),
        ("walls at rest", sliding(&two, "rotor_walls = \"rest\"")),
        ("thin wall cells, SST", thin()),
    ] {
        bad.extend(row(&format!("R3 {id}"), &t, &[13], steps));
    }
    assert!(bad.is_empty(), "{bad:#?}");
}

/// R3, amendment 3: rotor walls at rest beside a turning one (`resting_walls`), and the schemes of the disc of ADR 1589.
#[test]
fn r3_resting_walls() {
    let mut bad = Vec::new();
    for sector in [false, true] {
        for rest in ["inner", "zmax"] {
            for model in ["", SST] {
                let t = sliding(&bdf2(&text(sector)), &format!("resting_walls = [\"{rest}\"]")) + model;
                let t = change(
                    &t,
                    "[boundaries.zmax]\nvelocity = \"symmetry\"",
                    "[boundaries.zmax]\nvelocity = \"fixed\"",
                );
                let t = change(&t, "convection = \"upwind\"", "convection = \"linear_upwind\"");
                let t = change(&t, "n_outer = 2", "n_outer = 5\nn_correctors = 2");
                let pair = if sector { "sector" } else { "annulus" };
                let model = if model.is_empty() { "laminar" } else { "SST" };
                bad.extend(row(&format!("R3 {pair}, {model}, {rest} at rest"), &t, &[1, 13], 20));
            }
        }
    }
    assert!(bad.is_empty(), "{bad:#?}");
}

/// R3, amendment 2: omega on the wall is read with `wall_omega = "low_re"`. The wall cells go from ones whose height no step changes
/// by more than 1e-12 of itself to ones where every step does; in between a value stays for some steps.
#[test]
fn r3_the_wall_value_of_omega() {
    let mut bad = Vec::new();
    for grading in [20, 40, 60, 90, 130, 200, 300, 500] {
        let t = change(&thin(), "grading = 1e5", &format!("grading = {grading}.0"));
        let t = change(&t, "wall_omega = \"automatic\"", "wall_omega = \"low_re\"");
        bad.extend(row(&format!("R3 low_re, grading {grading}"), &t, &[7, 13], 20));
    }
    assert!(bad.is_empty(), "{bad:#?}");
}

/// A part of a patch of `two_blocks`: the block, its patch, its point and cell offsets.
type Part<'a> = (&'a Mesh, &'a str, usize, usize);

/// F-1031's `two_blocks` with the patches `parts` (name, kind, parts): a's points then b's, a's internal faces then b's,
/// zone `rotor` = a's cells.
fn two_blocks(a: &Mesh, b: &Mesh, parts: Vec<(&str, PatchKind, Vec<Part>)>) -> Mesh {
    let (npa, nca) = (a.n_points(), a.n_cells());
    let mut points = a.points().to_vec();
    points.extend_from_slice(b.points());
    let (mut faces, mut owner, mut neighbour) = (Vec::new(), Vec::new(), Vec::new());
    for (m, dp, dc) in [(a, 0, 0), (b, npa, nca)] {
        for f in 0..m.n_internal_faces() {
            faces.push(m.face_points(f).iter().map(|q| q + dp).collect::<Vec<usize>>());
            owner.push(m.owner()[f] + dc);
            neighbour.push(m.neighbour()[f] + dc);
        }
    }
    let mut patches = Vec::new();
    for (name, kind, list) in parts {
        let mut size = 0;
        for (m, p, dp, dc) in list {
            for f in m.patch(p).unwrap().faces() {
                faces.push(m.face_points(f).iter().map(|q| q + dp).collect());
                owner.push(m.owner()[f] + dc);
                size += 1;
            }
        }
        patches.push((name.to_string(), kind, size));
    }
    let mut out = Mesh::from_face_lists(points, faces, owner, neighbour, patches).unwrap();
    out.add_cell_zone("rotor", (0..nca).collect()).unwrap();
    out
}

/// The blocks of the sector case in one file, each with a periodic pair of its own, as the meshes of ADR 1571.
fn named_sector(dir: &Path) -> String {
    let angle = 60.0_f64.to_radians();
    let a = annulus_3d_sector(8, 4, 1, 1.0, 1.5, 0.1, angle, Grading::Uniform).unwrap();
    let b = annulus_3d_sector(7, 4, 1, 1.5, 2.0, 0.1, angle, Grading::Uniform).unwrap();
    let (np, nc) = (a.n_points(), a.n_cells());
    let (wall, pair) = (PatchKind::Wall, PatchKind::Generic);
    let mesh = two_blocks(
        &a,
        &b,
        vec![
            ("inner", wall.clone(), vec![(&a, "inner", 0, 0)]),
            ("rotor_side", wall.clone(), vec![(&a, "outer", 0, 0)]),
            ("stator_side", wall.clone(), vec![(&b, "inner", np, nc)]),
            ("outer", wall.clone(), vec![(&b, "outer", np, nc)]),
            ("zmin", wall.clone(), vec![(&a, "zmin", 0, 0), (&b, "zmin", np, nc)]),
            ("zmax", wall, vec![(&a, "zmax", 0, 0), (&b, "zmax", np, nc)]),
            ("rotor_lo", pair.clone(), vec![(&a, "theta_min", 0, 0)]),
            ("rotor_hi", pair.clone(), vec![(&a, "theta_max", 0, 0)]),
            ("stator_lo", pair.clone(), vec![(&b, "theta_min", np, nc)]),
            ("stator_hi", pair, vec![(&b, "theta_max", np, nc)]),
        ],
    );
    let file = dir.join("pair.rcfdmesh");
    let native = NativeMesh {
        mesh: Some(mesh),
        ..Default::default()
    };
    write_file(&file, &native).unwrap();
    let t = sliding(&bdf2(&text(true)), "interface = \"stage\"") + SST;
    let (start, end) = (t.find("generator").unwrap(), t.find("\n[mesh.sliding]").unwrap());
    let mut out = format!(
        "{}source = \"file\"\nfile = \"{}\"\n{}",
        &t[..start],
        file.to_string_lossy().replace('\\', "/"),
        &t[end..]
    );
    for side in ["rotor", "stator"] {
        out += &format!("\n[mesh.periodic_pairs.{side}]\na = \"{side}_lo\"\nb = \"{side}_hi\"\ntype = \"rotational\"\naxis = [0.0, 0.0, 1.0]\nangle = 60.0\n");
    }
    out + "\n[mesh.interfaces.stage]\nrotor_zone = \"rotor\"\nrotor_patch = \"rotor_side\"\nstator_patch = \"stator_side\"\naxis = [0.0, 0.0, 1.0]\n"
}

/// R3, amendment 1: a named pair from a mesh file, over more than one turn.
#[test]
fn r3_a_named_pair() {
    let dir = tmp("named");
    let bad = row("R3 named sector, SST", &named_sector(&dir), &STOPS, WHOLE);
    std::fs::remove_dir_all(&dir).unwrap();
    assert!(bad.is_empty(), "{bad:#?}");
}

const MOTION: &str = "motion = \"rotor\"\n\n[motions.rotor]\nregion = \"rotor\"\naxis = [0.0, 0.0, 1.0]\nkind = \"prescribed\"\nangular_velocity = 1.0\n";
const PLANAR: &str = "[mesh]\ngenerator = \"box_2d\"\nnx = 20\nny = 16\nlx = 1.0\nly = 1.0\nperiodic_x = true\n[mesh.sliding]\n[mesh.sliding.planar]\nslide_velocity = 1.0\nstator_nx = 16\n[physics]\nnu = 0.1\n[boundaries.ymin]\nvelocity = \"fixed\"\n[boundaries.ymax]\nvelocity = \"fixed\"\n[solver]\nalgorithm = \"piso\"\nconvection = \"central\"\ndt = 0.00493\nend_time = 10.0\n";
const DEFORMING: &str = "\n[dynamic_mesh]\nenabled = true\ndeformation = \"smoothing\"\nmoving_patches = [\"inner\"]\n\n[dynamic_mesh.wall_displacement]\nx = \"0.01 [m/s] * t * x / 1 [m]\"\ny = \"0.01 [m/s] * t * y / 1 [m]\"\nz = \"0 [m]\"\n";

/// E1: no file, and the reason in words.
#[test]
fn e1_a_run_that_cannot_be_continued_gives_the_reason() {
    let dir = tmp("refused");
    let turning = change(&text(false), "angular_velocity = 1.0\n", MOTION);
    let mut fails = Vec::new();
    for (id, t, word) in [
        ("motion", turning.clone(), "motion that turns the rotor"),
        ("motion, SST", turning.clone() + SST, "motion that turns the rotor"),
        ("planar", PLANAR.to_string(), "planar slider"),
        ("deforming", text(false) + DEFORMING, "deforming rotor walls"),
        (
            "time averages",
            text(false) + "\n[statistics]\nenabled = true\n",
            "statistics",
        ),
    ] {
        let c = Case::parse_toml(&t).unwrap_or_else(|e| panic!("{id}: {e:?}"));
        let mut s = match Simulation::new(&c) {
            Ok(s) => s,
            Err(e) => {
                // the case itself is refused
                let said = format!("{e:?}");
                println!("E1 {id}: the case is refused: {said}");
                if !(id == "time averages" && said.contains(word)) {
                    fails.push(id);
                }
                continue;
            }
        };
        step(&mut s);
        let f = dir.join("none.rcfd");
        let e = s.save_restart(&f).unwrap_err().to_string();
        let load = s.load_restart(&f).is_err();
        println!("E1 {id}: {e}");
        if s.supports_restart() || f.exists() || !load || !e.contains(word) {
            fails.push(id);
        }
    }
    // a run that diverged
    let mut s = sim(&text(false));
    step(&mut s);
    assert!(s.supports_restart());
    s.pimple_solver_mut().unwrap().u.values[0] = [f64::NAN; 3];
    s.step();
    let e = s.save_restart(&dir.join("none.rcfd")).unwrap_err().to_string();
    println!("E1 diverged: {e}");
    if !e.contains("diverged") {
        fails.push("diverged");
    }
    // the notice of the run
    let opts = RunOptions {
        max_steps: Some(2),
        checkpoint: Some(dir.join("run.rcfd")),
        checkpoint_every: 1,
        ..RunOptions::default()
    };
    let mut said: Vec<String> = Vec::new();
    let mut sink = |e: &Value| {
        if e["event"] == "warning" {
            said.push(e["message"].as_str().unwrap_or_default().to_string());
        }
    };
    drive(&Mutex::new(sim(&turning)), &opts, &|| false, &mut sink);
    println!("E1 notice: {said:?}");
    if !said
        .iter()
        .any(|m| m.contains("no restart file is written") && m.contains("motion that turns the rotor"))
        || opts.checkpoint.is_some_and(|f| f.exists())
    {
        fails.push("notice");
    }
    std::fs::remove_dir_all(&dir).unwrap();
    assert!(fails.is_empty(), "{fails:?}");
}

type Edit<'a> = &'a dyn Fn(&str, &Container) -> Option<Option<Vec<f64>>>;

/// A copy of the file in which `edit` replaces arrays; an empty answer drops the section.
fn edited(from: &Path, to: &Path, edit: Edit) {
    let c = Container::read_file(from).unwrap();
    let mut d = Container::new();
    for n in c.names() {
        match edit(n, &c) {
            None => d.put(n, c.get(n).unwrap().to_vec()),
            Some(Some(v)) => d.put_f64s(n, &v),
            Some(None) => {}
        }
    }
    d.write_file(to).unwrap();
}

/// E2: files that cannot start this run, each an error that leaves it as it was. The file of a run that does not slide has no new
/// section (O1).
#[test]
fn e2_a_file_of_another_run_is_refused() {
    let dir = tmp("files");
    let write = |name: &str, t: &str| {
        let mut s = sim(t);
        (0..3).for_each(|_| step(&mut s));
        let f = dir.join(name);
        s.save_restart(&f).unwrap();
        f
    };
    let case = bdf2(&text(true)) + SST;
    let frozen = change(&case, "[mesh.sliding]\nangular_velocity = 1.0\n", "");
    let (slid, still) = (write("sliding", &case), write("frozen", &frozen));
    let c = Container::read_file(&still).unwrap();
    assert!((c.names().iter()).all(|n| !n.starts_with("sliding.") && *n != "turb.omega_wall"));
    assert!(!String::from_utf8_lossy(c.get("meta").unwrap()).contains("sliding"));
    let cut = |name: &str, what: &'static str, longer: bool| {
        let f = dir.join(name);
        edited(&slid, &f, &|n, c| {
            (n == what).then(|| {
                longer.then(|| {
                    let mut v = c.get_f64s(n).unwrap();
                    v.push(0.0);
                    v
                })
            })
        });
        f
    };
    let (no_vol, no_wall) = (
        cut("no_vol", "sliding.last.vol", false),
        cut("no_wall", "turb.omega_wall", false),
    );
    let (long_flux, long_walls) = (
        cut("long_flux", "sliding.last.mesh_flux", true),
        cut("long_walls", "sliding.wall_velocity", true),
    );
    let mut fails = Vec::new();
    for (id, t, f, word) in [
        ("file of a run at rest", case.clone(), &still, "without a sliding mesh"),
        ("case at rest", frozen, &slid, "has no [mesh.sliding]"),
        (
            "another mesh",
            change(&case, "ny = 4\n", "ny = 5\n"),
            &slid,
            "different mesh",
        ),
        (
            "another speed",
            change(&case, "angular_velocity = 1.0", "angular_velocity = 1.1"),
            &slid,
            "angular_velocity = 1.1",
        ),
        ("no start volumes", case.clone(), &no_vol, "last.vol"),
        ("no wall omega", case.clone(), &no_wall, "omega_wall"),
        ("a long mesh flux", case.clone(), &long_flux, "last.mesh_flux"),
        ("long wall velocities", case.clone(), &long_walls, "wall_velocity"),
    ] {
        for exact in [true, false] {
            let mut s = sim(&t);
            step(&mut s);
            let before = state(&s);
            let e = if exact {
                s.load_restart(f).map(|_| ())
            } else {
                s.restart_from(f, RemapMethod::Gradient, None).map(|_| ())
            };
            let said = e.err().map(|e| e.to_string()).unwrap_or_default();
            println!("E2 {id}: {said}");
            if !said.contains(word) || !differing(&before, &state(&s)).is_empty() {
                fails.push(id);
            }
            // and it goes on
            step(&mut s);
        }
    }
    // amendment 3: a file without the velocity of the resting walls
    let rest = sliding(&case, "resting_walls = [\"inner\"]");
    let (whole, short) = (write("rest", &rest), dir.join("rest_short"));
    edited(&whole, &short, &|n, _| {
        (n == "sliding.wall_velocity").then(|| Some(Vec::new()))
    });
    let mut s = sim(&rest);
    let before = state(&s);
    let said = s.load_restart(&short).unwrap_err().to_string();
    println!("E2 no resting walls: {said}");
    assert!(said.contains("mesh.sliding.resting_walls (inner)"), "{said}");
    assert_eq!(differing(&before, &state(&s)), Vec::<String>::new());
    s.load_restart(&whole).unwrap();
    // the file itself is good, and one from before the first step too
    sim(&case).load_restart(&slid).unwrap();
    let start = dir.join("start");
    sim(&case).save_restart(&start).unwrap();
    let (mut a, mut b) = (sim(&case), sim(&case));
    b.load_restart(&start).unwrap();
    step(&mut a);
    step(&mut b);
    assert_eq!(differing(&after_step(&a), &after_step(&b)), Vec::<String>::new());
    std::fs::remove_dir_all(&dir).unwrap();
    assert!(fails.is_empty(), "{fails:?}");
}

/// N1: each array of the old levels set to zero in the file, one at a time, changes the run, but for the two that no step reads.
#[test]
fn n1_every_old_level_counts() {
    let dir = tmp("levels");
    let (file, changed) = (dir.join("r"), dir.join("changed"));
    let carried = sliding(&bdf2(&text(true)), CARRY) + SST;
    let mut silent = Vec::new();
    for (id, t) in [("sector as annulus", as_annulus() + SST), ("carried defect", carried)] {
        let mut a = sim(&t);
        (0..13).for_each(|_| step(&mut a));
        a.save_restart(&file).unwrap();
        (0..3).for_each(|_| step(&mut a));
        let c = Container::read_file(&file).unwrap();
        let mut n_arrays = 0;
        for name in c.names() {
            let level = name.ends_with(".older")
                || ["turb.k.old", "turb.omega.old"].contains(&name)
                || ["sliding.last.", "sliding.seam.", "sliding.wall_velocity"]
                    .iter()
                    .any(|p| name.starts_with(p));
            let v = if level { c.get_f64s(name).unwrap() } else { Vec::new() };
            if v.is_empty() {
                continue;
            }
            n_arrays += 1;
            edited(&file, &changed, &|n, _| (n == name).then(|| Some(vec![0.0; v.len()])));
            let mut b = sim(&t);
            b.load_restart(&changed).unwrap_or_else(|e| panic!("{id} {name}: {e}"));
            (0..3).for_each(|_| {
                b.step();
            });
            let d = differing(&state(&a), &state(&b)).len();
            println!("N1 {id}: {name} left out: {d} parts differ");
            if d == 0 {
                silent.push(format!("{id}: {name}"));
            }
        }
        assert!(n_arrays >= 11, "{id}: {n_arrays} arrays");
    }
    std::fs::remove_dir_all(&dir).unwrap();
    // amendment 2: the next step drops these two before a sweep could read them, as for a run at rest (ADR 1383)
    let dropped = |id: &str| ["k", "omega"].map(|q| format!("{id}: turb.{q}.older"));
    assert_eq!(
        silent,
        [dropped("sector as annulus"), dropped("carried defect")].concat()
    );
}
