// ADR 1606: the record of this file, the primary ADR of its tests.
//! F-1473 (ADR 1606): a run whose mesh or frame moves does not continue silently from the file of a run without that motion. Every pair
//! of run and file is refused by name with nothing changed, or taken over as a start and said so (M1), never `exact` (M2); a
//! start from a file at rest stays possible with the numbers of before (T1 to T3); such a run writes no file (W). Limits as
//! registered before this code ran.

mod f1452;
mod f1455;
mod f1473;

use f1455::{PIMPLE, STEADY};
use f1473::{background, frozen, moves_later, overset, ring, sector, still_box, BODY, CUT, MOVED, OVERSET_PISO};
use rcfd_api::case::Case;
use rcfd_api::sim::Simulation;
use rcfd_core::hash::fnv64;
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
        let d = std::env::temp_dir().join(format!("rcfd_f1473_{}_{n}", std::process::id()));
        std::fs::create_dir_all(&d).unwrap();
        Tmp(d)
    }
    fn file(&self, name: &str) -> PathBuf {
        self.0.join(name)
    }
    /// The file of `t` after `n` steps or iterations.
    fn of(&self, name: &str, t: &str, n: usize) -> PathBuf {
        let mut s = sim(t);
        steps(&mut s, n);
        s.save_restart(&self.file(name))
            .unwrap_or_else(|e| panic!("{name}: {e}"));
        self.file(name)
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

type State = Vec<(&'static str, Vec<f64>)>;

/// All cell fields, the flux, and the boundary velocity and pressure.
fn state(s: &Simulation) -> State {
    let mut out: State = ["ux", "uy", "uz", "p", "k", "omega", "nut", "y_plus"]
        .into_iter()
        .filter_map(|n| Some((n, s.field(n).ok()?)))
        .collect();
    assert!(out.len() >= 4);
    out.push(("flux", s.flux().to_vec()));
    let ub = s.velocity().boundary_values(&s.geom);
    out.push(("boundary velocity", ub.into_iter().flatten().collect()));
    out.push(("boundary pressure", s.boundary_field("p").unwrap()));
    out
}

fn bytes(v: &[f64]) -> Vec<u8> {
    v.iter().flat_map(|x| x.to_bits().to_le_bytes()).collect()
}

/// The names of the parts whose bits differ.
fn differing(a: &State, b: &State) -> Vec<&'static str> {
    assert_eq!(a.len(), b.len());
    let pairs = a.iter().zip(b).filter(|(x, y)| bytes(&x.1) != bytes(&y.1));
    pairs.map(|(x, _)| x.0).collect()
}

fn digest(s: &Simulation) -> u64 {
    fnv64(&state(s).iter().flat_map(|x| bytes(&x.1)).collect::<Vec<u8>>())
}

fn restart(s: &mut Simulation, f: &Path) -> Result<Value, String> {
    s.restart_from(f, RemapMethod::Gradient, None)
        .map_err(|e| e.to_string())
}

fn moved_box(sst: bool) -> String {
    still_box(PIMPLE, sst) + MOVED
}

fn later_box(sst: bool) -> String {
    still_box(PIMPLE, sst) + &moves_later()
}

/// What `restart_from` has to do with a file: refuse it with these words, or take it as this `restart` from this kind of file.
enum Due {
    Refused(&'static str),
    Start(&'static str, &'static str),
}
use Due::{Refused, Start};

/// Every pair of a run with a motion and a file of a run without it, or with another one.
fn pairs(dir: &Tmp) -> Vec<(String, String, PathBuf, Due)> {
    let mut out = Vec::new();
    let mut add =
        |id: &str, run: &str, file: &PathBuf, due: Due| out.push((id.to_string(), run.to_string(), file.clone(), due));
    let slid = dir.of("slid", &f1452::text(false), 3);
    let lacks = "lacks the state of the motion";
    let other_mesh = still_box(PIMPLE, false).replace("nx = 20\n", "nx = 16\n");
    let coarse = dir.of("coarse", &other_mesh, CUT);
    for (sst, name) in [(false, "laminar"), (true, "SST")] {
        let rest = dir.of(&format!("box {name}"), &still_box(PIMPLE, sst), CUT);
        let steady = dir.of(&format!("steady box {name}"), &still_box(STEADY, sst), 20);
        let (moved, later) = (moved_box(sst), later_box(sst));
        add(
            &format!("moved wall {name}, at rest"),
            &moved,
            &rest,
            Refused("all of it in the first step"),
        );
        add(
            &format!("wall that moves later {name}, at rest"),
            &later,
            &rest,
            Start("initialised", "transient"),
        );
        add(
            &format!("moved wall {name}, steady"),
            &moved,
            &steady,
            Start("initialised", "steady"),
        );
        let rest = dir.of(&format!("sector {name}"), &sector(false, sst, false), CUT);
        let steady = dir.of(&format!("steady sector {name}"), &sector(false, sst, true), 20);
        let turning = sector(true, sst, false);
        add(
            &format!("frame {name}, at constant speed"),
            &turning,
            &rest,
            Refused(lacks),
        );
        add(
            &format!("frame {name}, steady"),
            &turning,
            &steady,
            Start("initialised", "steady"),
        );
    }
    add(
        "moved wall, other mesh",
        &moved_box(false),
        &coarse,
        Refused("all of it in the first step"),
    );
    add(
        "wall that moves later, other mesh",
        &later_box(false),
        &coarse,
        Start("transferred", "transient"),
    );
    let rest = dir.of("ring", &ring(), CUT);
    add(
        "body, at rest",
        &(ring() + BODY),
        &rest,
        Start("initialised", "transient"),
    );
    for (name, solver, n) in [("at rest", OVERSET_PISO, CUT), ("steady", STEADY, 20)] {
        let f = dir.of(&format!("background {name}"), &background(solver), n);
        add(
            &format!("overset, {name}"),
            &overset(),
            &f,
            Refused("overset component"),
        );
    }
    for (id, run) in [
        ("dynamic mesh", moved_box(false)),
        ("body", ring() + BODY),
        ("frame", sector(true, false, false)),
        ("overset", overset()),
    ] {
        add(
            &format!("{id}, sliding"),
            &run,
            &slid,
            Refused("the case has no [mesh.sliding]"),
        );
    }
    let still = dir.of("frozen", &frozen(false), 3);
    add(
        "sliding, at rest",
        &f1452::text(false),
        &still,
        Refused("a run without a sliding mesh"),
    );
    let steady = dir.of("steady frozen", &frozen(true), 20);
    add(
        "sliding, steady",
        &f1452::text(false),
        &steady,
        Start("initialised", "steady"),
    );
    out
}

#[test]
fn m1_every_pair_is_refused_by_name_or_taken_as_a_start() {
    let dir = Tmp::new();
    let mut bad = Vec::new();
    for (id, run, file, due) in pairs(&dir) {
        let mut s = sim(&run);
        let before = state(&s);
        // to continue: refused in every pair, with nothing changed
        let e = s.load_restart(&file).map_err(|e| e.to_string());
        println!("M1 {id}, continue: {e:?}");
        if e.is_ok() || !differing(&before, &state(&s)).is_empty() {
            bad.push(format!("{id}, continue"));
        }
        let named = ["lacks the state of the motion", "sliding mesh"];
        let at_rest = matches!(&due, Refused(_)) || matches!(&due, Start(_, "transient"));
        if at_rest && !id.ends_with("steady") && !named.iter().any(|w| e.as_ref().is_err_and(|e| e.contains(w))) {
            bad.push(format!("{id}, words of continue"));
        }
        let mut s = sim(&run);
        let got = restart(&mut s, &file);
        println!("M1 {id}: {got:?}");
        let fits = match (&due, &got) {
            (Refused(words), Err(e)) => e.contains(words) && differing(&before, &state(&s)).is_empty(),
            (Start(kind, from), Ok(r)) => {
                r["restart"] == *kind
                    && r["from"] == *from
                    && r["motion"].is_string() == (*from == "transient")
                    && r["time"] == if *from == "steady" { 0.0 } else { s.time() }
            }
            _ => false,
        };
        if !fits {
            bad.push(id);
            continue;
        }
        steps(&mut s, 2);
    }
    assert!(bad.is_empty(), "{bad:?}");
}

#[test]
fn m2_no_pair_is_exact() {
    let dir = Tmp::new();
    let mut bad = Vec::new();
    for (id, run, file, _) in pairs(&dir) {
        if restart(&mut sim(&run), &file).is_ok_and(|r| r["restart"] == "exact")
            || sim(&run).load_restart(&file).is_ok()
        {
            bad.push(id);
        }
    }
    assert!(bad.is_empty(), "taken as the same run: {bad:?}");
}

/// The three runs of T1: a name, the run at rest and the tail of the motion.
fn starts() -> [(&'static str, String, String); 3] {
    [
        ("wall, laminar", still_box(PIMPLE, false), moves_later()),
        ("wall, SST", still_box(PIMPLE, true), moves_later()),
        ("body", ring(), BODY.into()),
    ]
}

#[test]
fn t1_a_start_from_a_run_at_rest_has_its_state() {
    let dir = Tmp::new();
    for (id, rest, motion) in starts() {
        let mut a = sim(&rest);
        steps(&mut a, CUT);
        a.save_restart(&dir.file("r")).unwrap();
        let mut b = sim(&(rest + &motion));
        let r = restart(&mut b, &dir.file("r")).unwrap();
        println!("T1 {id}: {r}");
        assert_eq!(differing(&state(&a), &state(&b)), Vec::<&str>::new(), "{id}");
        assert_eq!(a.time(), b.time(), "{id}");
    }
}

/// T2: prints digests, which the gate compares with those of the code before F-1473.
#[test]
fn t2_digests_of_the_starts() {
    let dir = Tmp::new();
    let mut runs: Vec<(&str, String, PathBuf)> = Vec::new();
    for (k, (id, rest, motion)) in starts().into_iter().enumerate() {
        let f = dir.of(&format!("r{k}"), &rest, CUT);
        runs.push((id, rest + &motion, f));
    }
    let steady = [
        ("wall from steady", moved_box(false), still_box(STEADY, false)),
        (
            "frame from steady, SST",
            sector(true, true, false),
            sector(false, true, true),
        ),
        ("sliding from steady", f1452::text(false), frozen(true)),
    ];
    for (id, run, rest) in steady {
        let f = dir.of(id, &rest, 20);
        runs.push((id, run, f));
    }
    for (id, run, file) in runs {
        let mut s = sim(&run);
        restart(&mut s, &file).unwrap_or_else(|e| panic!("{id}: {e}"));
        for n in 1..=5 {
            steps(&mut s, 1);
            println!("T2 {id}, step {n}: {:016x}", digest(&s));
        }
    }
}

/// T3, reported: a wall that starts to move at the cut, against the run that had the moving mesh from the start.
#[test]
fn t3_the_start_against_the_uninterrupted_run() {
    let dir = Tmp::new();
    let f = dir.of("r", &still_box(PIMPLE, false), CUT);
    let (mut a, mut b) = (sim(&later_box(false)), sim(&later_box(false)));
    steps(&mut a, CUT);
    restart(&mut b, &f).unwrap();
    for n in 1..=12 {
        steps(&mut a, 1);
        steps(&mut b, 1);
        let (u, v) = (a.field("ux").unwrap(), b.field("ux").unwrap());
        let far = u.iter().zip(&v).fold(0.0_f64, |m, (x, y)| m.max((x - y).abs()));
        if n == 1 || n == 12 {
            println!("T3 step {n}: largest difference of ux {far:.3e} m/s (inflow 1 m/s)");
        }
    }
}

#[test]
fn w_a_moving_run_writes_no_file_and_says_why() {
    let dir = Tmp::new();
    let none = dir.file("none");
    for (id, run, words) in [
        ("dynamic mesh", moved_box(false), "dynamic mesh"),
        ("dynamic mesh, SST", moved_box(true), "dynamic mesh"),
        ("body", ring() + BODY, "dynamic mesh"),
        ("frame", sector(true, false, false), "a motion that turns a frame"),
        ("frame, SST", sector(true, true, false), "a motion that turns a frame"),
        ("overset", overset(), "overset"),
    ] {
        let mut s = sim(&run);
        steps(&mut s, 2);
        let e = s.save_restart(&none).unwrap_err().to_string();
        println!("W {id}: {e}");
        assert!(
            !s.supports_restart() && e.contains(words) && !none.exists(),
            "{id}: {e}"
        );
    }
}
