// ADR 1601: the record of this file, the primary ADR of its tests.
//! F-1455 (ADR 1601): a run in time with `bc_kind` patches goes on from its restart file with the bits of the run that was not cut
//! (R1 to R4), a check that can fail (L), a run in time that starts from a steady file takes its outlet pressure (S1, S2) or not
//! (S3), and what is refused by name (E1), also on a mesh or in a frame that moves (M1 to M3, amendment 3). Limits as registered before this code ran.

mod f1452;
mod f1455;

use f1455::{four, others, passage, pimple_bdf2, PIMPLE, PISO, STEADY, STOPS, WHOLE};
use rcfd_api::case::Case;
use rcfd_api::sim::Simulation;
use rcfd_core::hash::fnv64;
use rcfd_io::container::Container;
use rcfd_post::remap::RemapMethod;
use serde_json::Value;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};

fn sim(t: &str) -> Simulation {
    let c = Case::parse_toml(t).unwrap_or_else(|e| panic!("{e:?}\n{t}"));
    Simulation::new(&c).unwrap_or_else(|e| panic!("{e:?}\n{t}"))
}

/// A folder that goes with the test, also when it fails.
struct Tmp(PathBuf);

impl Tmp {
    fn new() -> Tmp {
        static CALLS: AtomicUsize = AtomicUsize::new(0);
        let n = CALLS.fetch_add(1, Ordering::Relaxed);
        let d = std::env::temp_dir().join(format!("rcfd_f1455_{}_{n}", std::process::id()));
        std::fs::create_dir_all(&d).unwrap();
        Tmp(d)
    }
    fn file(&self, name: &str) -> PathBuf {
        self.0.join(name)
    }
}

impl Drop for Tmp {
    fn drop(&mut self) {
        if let Err(e) = std::fs::remove_dir_all(&self.0) {
            eprintln!("{}: {e}", self.0.display());
        }
    }
}

fn steps(s: &mut Simulation, n: usize) {
    for _ in 0..n {
        s.step();
        assert!(s.failure().is_none(), "{:?}", s.failure());
    }
}

type State = Vec<(String, Vec<f64>)>;

/// All cell fields, the flux, the boundary velocity and pressure, and the reports.
fn state(s: &Simulation) -> State {
    let mut out: State = ["ux", "uy", "uz", "p", "k", "omega", "nut", "y_plus"]
        .iter()
        .filter_map(|n| Some((n.to_string(), s.field(n).ok()?)))
        .collect();
    out.push(("flux".into(), s.flux().to_vec()));
    let ub = s.velocity().boundary_values(&s.geom);
    out.push(("boundary velocity".into(), ub.into_iter().flatten().collect()));
    out.push(("boundary pressure".into(), s.boundary_field("p").unwrap()));
    let reports = s.eval_all_reports().into_iter().map(|r| r.unwrap());
    out.push(("reports".into(), reports.collect()));
    out
}

fn bits(v: &[f64]) -> Vec<u64> {
    v.iter().map(|x| x.to_bits()).collect()
}

/// The names of the parts whose bits differ.
fn differing(a: &State, b: &State) -> Vec<String> {
    assert_eq!(a.len(), b.len());
    let pairs = a.iter().zip(b).filter(|(x, y)| bits(&x.1) != bits(&y.1));
    pairs.map(|(x, _)| x.0.clone()).collect()
}

/// The largest difference of a part over its largest value, over all parts.
fn apart(a: &State, b: &State) -> f64 {
    let of = |x: &[f64], y: &[f64]| {
        let top = x.iter().fold(1e-300_f64, |m, v| m.max(v.abs()));
        x.iter().zip(y).fold(0.0_f64, |m, (p, q)| m.max((p - q).abs())) / top
    };
    a.iter().zip(b).map(|(x, y)| of(&x.1, &y.1)).fold(0.0, f64::max)
}

/// Rows R1 to R4 for one case: right after loading, after every further step, and the file of the end.
fn row(id: &str, t: &str) -> Vec<String> {
    let dir = Tmp::new();
    let file = |n: usize| dir.file(&format!("{n}.rcfd"));
    let mut a = sim(t);
    let mut path = Vec::new();
    for n in 1..=WHOLE {
        steps(&mut a, 1);
        path.push(state(&a));
        if STOPS.contains(&n) || n == WHOLE {
            a.save_restart(&file(n)).unwrap_or_else(|e| panic!("{id}: {e}"));
        }
    }
    let mut bad = Vec::new();
    for n in STOPS {
        let mut b = sim(t);
        let r = b.restart_from(&file(n), RemapMethod::Gradient, None);
        let r = r.unwrap_or_else(|e| panic!("{id} at {n}: {e}"));
        assert_eq!(r["restart"], "exact", "{id}: {r}");
        if !r["missing"].is_null() {
            bad.push(format!("{id} at {n}: missing {}", r["missing"]));
        }
        let d = differing(&path[n - 1], &state(&b));
        if !d.is_empty() {
            bad.push(format!("{id} at {n}: {d:?} after loading"));
        }
        for (k, whole) in path.iter().enumerate().skip(n) {
            steps(&mut b, 1);
            let d = differing(whole, &state(&b));
            if !d.is_empty() {
                bad.push(format!("{id} at {n}: {d:?} at step {}", k + 1));
                break;
            }
        }
        let end = dir.file("end.rcfd");
        b.save_restart(&end).unwrap();
        if std::fs::read(&end).unwrap() != std::fs::read(file(WHOLE)).unwrap() {
            bad.push(format!("{id} at {n}: the file of the end"));
        }
    }
    let said = if bad.is_empty() { "equal bits, met" } else { "MISSED" };
    println!("{id}: stops {STOPS:?} of {WHOLE} steps: {said} {bad:?}");
    bad
}

fn rows(name: &str, cases: Vec<f1455::Case>) -> Vec<String> {
    let each = cases.iter().flat_map(|(kind, _, t)| row(&format!("{name}, {kind}"), t));
    each.collect()
}

#[test]
fn r1_r4_the_four_kinds() {
    let mut bad = Vec::new();
    // amendment 2: a case with piso and k_omega_sst is refused
    for (id, solver, sst) in [
        ("piso bdf2, laminar", PISO, false),
        ("pimple euler, laminar", PIMPLE, false),
        ("pimple euler, SST", PIMPLE, true),
    ] {
        bad.extend(rows(&format!("R1 {id}"), four(solver, sst)));
    }
    assert!(bad.is_empty(), "{bad:#?}");
}

#[test]
fn r2_r4_the_other_kinds() {
    let mut bad = Vec::new();
    for (model, sst) in [("laminar", false), ("SST", true)] {
        bad.extend(rows(&format!("R2 pimple bdf2, {model}"), others(&pimple_bdf2(), sst)));
    }
    assert!(bad.is_empty(), "{bad:#?}");
}

#[test]
fn r3_r4_the_passage_of_a_fan() {
    let (id, _, t) = passage();
    let bad = row(&format!("R3 {id}"), &t);
    assert!(bad.is_empty(), "{bad:#?}");
}

/// A copy of the file in which `edit` changes sections.
fn edited(from: &Path, to: &Path, edit: impl Fn(&str, &Container) -> Option<Vec<u8>>) {
    let c = Container::read_file(from).unwrap();
    let mut d = Container::new();
    for n in c.names() {
        d.put(n, edit(n, &c).unwrap_or_else(|| c.get(n).unwrap().to_vec()));
    }
    d.write_file(to).unwrap();
}

fn bytes(v: &[f64]) -> Vec<u8> {
    v.iter().flat_map(|x| x.to_bits().to_le_bytes()).collect()
}

/// L: the state of the boundaries in the file set to something else changes the next step.
#[test]
fn l_the_state_of_the_boundaries_counts() {
    let dir = Tmp::new();
    let (file, changed) = (dir.file("r"), dir.file("changed"));
    let mut silent = Vec::new();
    let all = four(PIMPLE, false).into_iter().chain(others(&pimple_bdf2(), false));
    for (kind, patch, t) in all {
        let mut a = sim(&t);
        steps(&mut a, 12);
        a.save_restart(&file).unwrap();
        let mut touched = Vec::new();
        for n in Container::read_file(&file).unwrap().names() {
            if n.starts_with(&format!("bc.{patch}.")) {
                touched.push(n.to_string());
            }
        }
        edited(&file, &changed, |n, c| {
            touched.iter().any(|x| x == n).then(|| {
                let turned = |x: &f64| if n.ends_with(".mask") { 1.0 - x } else { 0.0 };
                bytes(&c.get_f64s(n).unwrap().iter().map(turned).collect::<Vec<_>>())
            })
        });
        let mut b = sim(&t);
        b.load_restart(&changed).unwrap();
        steps(&mut a, 1);
        steps(&mut b, 1);
        let d = apart(&state(&a), &state(&b));
        println!("L {kind}: {touched:?} changed: {d:.3e} after one step");
        if d == 0.0 {
            silent.push(kind);
        }
    }
    println!("L no difference: {silent:?}");
    // the other kinds make their conditions anew from the cells and the flux before anything reads them
    for kind in [
        "vent",
        "total_pressure_inlet",
        "radial_equilibrium_outlet",
        "target_mass_flow_outlet",
        "opening",
    ] {
        assert!(!silent.contains(&kind), "{kind}");
    }
}

/// The steady file of a case, converged.
fn steady_file(t: &str, file: &Path) {
    let mut s = sim(t);
    while !s.is_done() {
        s.step();
    }
    assert!(s.is_converged() && s.failure().is_none());
    s.save_restart(file).unwrap();
}

/// The file without the entry that names the kinds, as an older rcfd writes it.
fn without_kinds(from: &Path, to: &Path) {
    edited(from, to, |n, c| {
        (n == "meta").then(|| {
            let mut m: Value = serde_json::from_slice(c.get(n).unwrap()).unwrap();
            assert!(m.as_object_mut().unwrap().remove("boundary_kinds").is_some());
            m.to_string().into_bytes()
        })
    });
}

fn started(t: &str, file: &Path) -> (Simulation, Value) {
    let mut s = sim(t);
    let r = s.restart_from(file, RemapMethod::Gradient, None).unwrap();
    assert_eq!(r["restart"], "initialised", "{r}");
    (s, r)
}

/// The boundary pressure on a patch.
fn on_patch(s: &Simulation, patch: &str) -> Vec<f64> {
    let p = s.boundary_field("p").unwrap();
    let faces = s.geom.mesh.patch(patch).unwrap().faces();
    faces.map(|f| p[f - s.geom.n_internal]).collect()
}

fn mean(v: &[f64]) -> f64 {
    v.iter().sum::<f64>() / v.len() as f64
}

/// S1 and S2: the outlet pressure of the steady file, and how far the mean pressure of the patch moves in the first 10 steps.
#[test]
fn s1_s2_a_run_in_time_starts_with_the_outlet_pressure_of_the_steady_file() {
    let dir = Tmp::new();
    let (file, old) = (dir.file("s"), dir.file("old"));
    let mut bad = Vec::new();
    for ((kind, patch, steady), (_, _, t)) in four(STEADY, false).into_iter().zip(four(PISO, false)) {
        steady_file(&steady, &file);
        without_kinds(&file, &old);
        let c = Container::read_file(&file).unwrap();
        let mut held = c.get_f64s(&format!("bc.{patch}.p")).unwrap();
        // amendment 2: every patch of the case with such a pressure, so the inlet of the target mass flow too
        let meta: Value = serde_json::from_slice(c.get("meta").unwrap()).unwrap();
        let mut all: Vec<&str> = meta["boundary_kinds"]
            .as_object()
            .unwrap()
            .keys()
            .map(|k| k.as_str())
            .collect();
        all.sort_unstable();
        assert!(all.contains(&patch));
        if kind == "target_mass_flow_outlet" {
            held.truncate(1);
        }
        let kick = |f: &Path| {
            let (mut s, r) = started(&t, f);
            let first = on_patch(&s, patch);
            let from = mean(&held);
            let mut top = 0.0_f64;
            for _ in 0..10 {
                steps(&mut s, 1);
                top = top.max((mean(&on_patch(&s, patch)) - from).abs());
            }
            let mut named = r["boundary_pressure"].clone();
            if let Some(n) = named.as_array_mut() {
                n.sort_by_key(|x| x.to_string());
            }
            (first, top, named)
        };
        let ((first, with, named), (_, without, none)) = (kick(&file), kick(&old));
        let held: Vec<f64> = (0..first.len()).map(|i| held[i % held.len()]).collect();
        let equal = bits(&first) == bits(&held);
        println!(
            "S1 {kind}: equal bits {equal}; S2: moves by {with:.3e} with the pressure of the file, {without:.3e} without, ratio {:.3e} (limit 0.1)",
            with / without
        );
        if !(equal && with <= 0.1 * without && named == serde_json::json!(all) && none.is_null()) {
            bad.push(kind);
        }
    }
    assert!(bad.is_empty(), "{bad:?}");
}

/// S3: without the entry, and with another kind on the patch, the start is the one of the code before: the fields and the flux.
#[test]
fn s3_not_the_same_boundary_starts_as_before() {
    let dir = Tmp::new();
    let (file, old) = (dir.file("s"), dir.file("old"));
    let at = |solver: &str, kind: &str| {
        let hit = four(solver, false).into_iter().find(|c| c.0 == kind);
        hit.unwrap().2
    };
    steady_file(&at(STEADY, "vent"), &file);
    without_kinds(&file, &old);
    let vent = at(PISO, "vent");
    let target = vent.replace(f1455::VENT, f1455::TARGET);
    let average = f1455::VENT.replace(
        "\"vent\"\nloss_coefficient = 0.5",
        "\"pressure_outlet\"\npressure_average = \"area\"",
    );
    let average = vent.replace(f1455::VENT, &average);
    for (id, t, f) in [
        ("no kinds in the file", &vent, &old),
        ("target mass flow", &target, &file),
        ("pressure outlet", &average, &file),
    ] {
        let (mut a, r) = started(t, f);
        assert!(r["boundary_pressure"].is_null(), "{id}: {r}");
        let c = Container::read_file(f).unwrap();
        let get = |n: &str| c.get_f64s(n).unwrap();
        let mut b = sim(t);
        let u = get("u").chunks_exact(3).map(|v| [v[0], v[1], v[2]]).collect();
        let s = b.pimple_solver_mut().unwrap();
        s.reinitialise(u, get("p"), Some(get("phi")), 0.0).unwrap();
        steps(&mut a, 5);
        steps(&mut b, 5);
        let digest = fnv64(&bytes(&state(&a).into_iter().flat_map(|x| x.1).collect::<Vec<_>>()));
        println!("S3 {id}: {digest:#018x}");
        assert_eq!(differing(&state(&a), &state(&b)), Vec::<String>::new(), "{id}");
    }
}

/// E1: another kind on a patch of a run in time, and a run with statistics.
#[test]
fn e1_what_is_refused_is_named() {
    let dir = Tmp::new();
    let file = dir.file("r");
    for sst in [false, true] {
        let (_, _, vent) = four(PIMPLE, sst).remove(0);
        let mut a = sim(&vent);
        steps(&mut a, 3);
        a.save_restart(&file).unwrap();
        for (run, other) in [
            ("none", f1455::P_OUT),
            ("target_mass_flow_outlet", f1455::TARGET),
            ("outflow", "bc_kind = \"outflow\""),
        ] {
            let mut b = sim(&vent.replace(f1455::VENT, other));
            let before = state(&b);
            let e = b
                .restart_from(&file, RemapMethod::Gradient, None)
                .unwrap_err()
                .to_string();
            println!("E1 {run}: {e}");
            assert!(
                e.contains("'outlet'") && e.contains("\"vent\"") && e.contains(&format!("\"{run}\"")),
                "{e}"
            );
            assert_eq!(differing(&before, &state(&b)), Vec::<String>::new());
        }
        let b = sim(&(vent.clone() + "\n[statistics]\nenabled = true\n"));
        assert!(!b.supports_restart());
        let e = b.save_restart(&dir.file("none")).unwrap_err().to_string();
        println!("E1 statistics: {e}");
        assert!(e.contains("statistics") && !dir.file("none").exists(), "{e}");
    }
}

/// M1: a sliding mesh takes no `bc_kind` patch, so no file of such a run can lack its state (F-1452 with F-1455).
#[test]
fn m1_a_sliding_mesh_takes_no_such_boundary() {
    let radial = "bc_kind = \"radial_equilibrium_outlet\"\nswirl_axis = [0.0, 0.0, 1.0]\nbc_pressure = 0.0";
    for sector in [false, true] {
        let wall = "[boundaries.outer]\nvelocity = \"fixed\"";
        let t = f1452::text(sector);
        sim(&t); // the case without it runs
        for (patch, kind) in [
            ("outer", f1455::VENT),
            ("outer", f1455::TOTAL),
            ("outer", f1455::TARGET),
            ("zmax", radial),
        ] {
            let was = wall
                .replace("outer", patch)
                .replace("fixed", if patch == "zmax" { "symmetry" } else { "fixed" });
            let t = f1452::change(&t, &was, &format!("[boundaries.{patch}]\n{kind}"));
            let said = match Case::parse_toml(&t) {
                Err(e) => format!("{e:?}"),
                Ok(c) => match Simulation::new(&c) {
                    Err(e) => format!("{e:?}"),
                    Ok(_) => panic!("sector {sector}: a sliding run with {kind}"),
                },
            };
            println!("M1 sector {sector}, {kind:?}: {said}");
            assert!(
                said.contains("boundary-catalogue conditions is not available with [mesh.sliding]"),
                "{said}"
            );
        }
    }
}

/// M2: a run with `bc_kind` patches on a moving mesh or in a frame that speeds up writes no file and continues from none, and says why.
#[test]
fn m2_a_motion_is_not_in_the_file() {
    let dir = Tmp::new();
    let file = dir.file("r");
    let still = f1455::vented_box(PIMPLE);
    for (id, rest, moving, words) in [
        (
            "dynamic mesh",
            still.clone(),
            still + f1455::MOVING_WALL,
            "dynamic mesh",
        ),
        (
            "frame, SST",
            passage().2,
            f1455::passage_that_speeds_up(),
            "a motion that turns a frame",
        ),
    ] {
        let mut a = sim(&moving);
        steps(&mut a, 3);
        assert!(!a.supports_restart(), "{id}");
        let e = a.save_restart(&dir.file("none")).unwrap_err().to_string();
        println!("M2 {id}, write: {e}");
        assert!(e.contains(words) && !dir.file("none").exists(), "{id}: {e}");
        let mut a = sim(&rest);
        steps(&mut a, 3);
        a.save_restart(&file).unwrap();
        let mut b = sim(&moving);
        let before = state(&b);
        let any = b
            .restart_from(&file, RemapMethod::Gradient, None)
            .unwrap_err()
            .to_string();
        let exact = b.load_restart(&file).unwrap_err().to_string();
        println!("M2 {id}, continue: {any}");
        assert!(
            any.contains(words) && any.contains("lacks the state of the motion"),
            "{id}: {any}"
        );
        assert_eq!(any, exact, "{id}");
        assert_eq!(differing(&before, &state(&b)), Vec::<String>::new(), "{id}");
    }
}

/// M3: a run on a moving mesh that starts from a steady file takes the outlet pressure of the file, as S1.
#[test]
fn m3_a_moving_mesh_starts_with_the_outlet_pressure_of_the_steady_file() {
    let dir = Tmp::new();
    let file = dir.file("s");
    steady_file(&f1455::vented_box(STEADY), &file);
    let held = Container::read_file(&file).unwrap().get_f64s("bc.xmax.p").unwrap();
    let (mut s, r) = started(&(f1455::vented_box(PIMPLE) + f1455::MOVING_WALL), &file);
    let first = on_patch(&s, "xmax");
    println!(
        "M3: {} faces, largest {:.3e}, report {r}",
        first.len(),
        held.iter().fold(0.0_f64, |m, v| m.max(v.abs()))
    );
    assert!(held.iter().any(|v| *v != 0.0));
    assert_eq!(bits(&first), bits(&held));
    assert_eq!(r["boundary_pressure"], serde_json::json!(["xmax"]));
    steps(&mut s, 5);
}
