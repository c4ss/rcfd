//! F-1490 (ADR 1619): the case key `turbulence.time_fallback`. P1 and P2 the sliding cases of ADR 1616 and their finer meshes stay
//! in range with k and omega above zero, and P9 five that the choice of the switch did not use; P5 a stopped and continued run gives
//! the bits of the uninterrupted one; P6 at its default the key changes no bit, no hash and no text; P7 where nothing reads it, it is
//! refused by name; P10 the run says once when cells take the Euler step, and P11 so does a session of the service.
#[path = "f1452/mod.rs"]
mod f1452;

use f1452::{bdf2, change, piso, text, SST};
use rcfd_api::case::Case;
use rcfd_api::service::{Service, ServiceConfig};
use rcfd_api::sim::Simulation;
use rcfd_post::remap::RemapMethod;
use rcfd_turb::sst::wall_omega;
use serde_json::{json, Value};

const KEY: &str = "turbulence.time_fallback";
const ON: &str = "time_fallback = \"euler\"\n";
const DEFAULT: &str = "time_fallback = \"none\"\n";
const BOUNDED: &str = "wall_omega_production = \"bounded\"\n";

fn case(text: &str) -> Case {
    Case::parse_toml(text).unwrap_or_else(|e| panic!("{e:?}\n{text}"))
}

fn sim(text: &str) -> Simulation {
    Simulation::new(&case(text)).unwrap_or_else(|e| panic!("{e:?}\n{text}"))
}

fn step(s: &mut Simulation) {
    s.step();
    assert!(s.failure().is_none(), "{:?}", s.failure());
}

fn fallbacks(s: &mut Simulation) -> [usize; 2] {
    s.turbulence_model_mut().unwrap().time_fallbacks().unwrap()
}

/// k, omega, eddy viscosity, velocity and pressure as bits.
fn bits(s: &Simulation) -> Vec<Vec<u64>> {
    ["k", "omega", "nut", "ux", "uy", "p"]
        .iter()
        .map(|q| s.field(q).unwrap().iter().map(|x| x.to_bits()).collect())
        .collect()
}

/// A sliding case with `bdf2`, `mesh` times the cells each way and a `time`-th of the step.
fn sliding(sector: bool, is_piso: bool, mesh: usize, time: f64) -> String {
    let mut t = bdf2(&text(sector)) + SST;
    if is_piso {
        t = piso(&t);
    }
    let (n, m) = if sector { (8, 7) } else { (48, 40) };
    t = change(
        &t,
        &format!("nx = {n}\nnx_right = {m}\nny = 4\nny_right = 4"),
        &format!(
            "nx = {}\nnx_right = {}\nny = {ny}\nny_right = {ny}",
            n * mesh,
            m * mesh,
            ny = 4 * mesh
        ),
    );
    change(&t, "dt = 0.1553", &format!("dt = {}", 0.1553 / time))
}

/// Whether the run `t` of `steps` steps stays in range with k and omega above their floors, on `mesh` times the cells each way.
fn stays(id: &str, t: &str, mesh: usize, steps: usize) -> bool {
    let mut s = sim(t);
    let explained = wall_omega(0.01, 0.0625 / mesh as f64);
    let (mut top, mut low) = (0.0f64, [f64::INFINITY; 2]);
    let (mut most, mut with, mut end) = ([0; 2], 0, None);
    for i in 1..=steps {
        s.step();
        if let Some(f) = s.failure() {
            end = Some(format!("step {i}: {f}"));
            break;
        }
        if s.turbulence_model_mut().unwrap().time_fallbacks().is_some() {
            let n = fallbacks(&mut s);
            most = [most[0].max(n[0]), most[1].max(n[1])];
            with += usize::from(n != [0, 0]);
        }
        let lowest = |q: &str| s.field(q).unwrap().iter().copied().fold(f64::INFINITY, f64::min);
        low = [low[0].min(lowest("k")), low[1].min(lowest("omega"))];
        let w = s.field("omega").unwrap().iter().copied().fold(0.0, f64::max);
        top = top.max(w / explained);
    }
    let ok = end.is_none() && top <= 2.0 && low[0] > 1e-12 && low[1] > 1e-10 && s.turbulence_runaway().is_none();
    println!(
        "{id}: {} omega at most {top:.3e} Q, lowest k {:.2e}, omega {:.2e}; Euler step in {with} of {steps} steps, at most {most:?} \
         of {} cells; {end:?}",
        if ok { "in range," } else { "OUT OF RANGE," },
        low[0],
        low[1],
        s.field("k").unwrap().len()
    );
    ok
}

/// P1 and P2 to t = 3.106. After a step a value equal to the floor of the model would be one that was cut.
fn in_range(sector: bool, rows: &[(usize, usize)], keys: &str) {
    let mut bad = Vec::new();
    for is_piso in [false, true] {
        for &(mesh, time) in rows {
            let id = format!("P1 sector {sector}, piso {is_piso}, cells x {mesh}, step / {time}");
            let t = sliding(sector, is_piso, mesh, time as f64) + keys;
            if !stays(&id, &t, mesh, 20 * time) {
                bad.push(id);
            }
        }
    }
    assert!(bad.is_empty(), "P1, P2 {bad:#?}");
}

const ROWS: [(usize, usize); 5] = [(1, 1), (2, 1), (4, 1), (2, 2), (4, 4)];

#[test]
fn p1_p2_the_ring_stays_in_range() {
    in_range(false, &ROWS, &format!("{BOUNDED}{ON}"));
}

#[test]
fn p1_p2_the_sector_stays_in_range() {
    in_range(true, &ROWS, &format!("{BOUNDED}{ON}"));
}

#[test]
fn p1b_the_base_meshes_need_the_fallback_only() {
    in_range(false, &[(1, 1)], ON);
    in_range(true, &[(1, 1)], ON);
}

/// P9: chosen before any run of them (amendment 2). The switch is not changed if one fails.
#[test]
fn p9_rows_that_the_choice_did_not_use() {
    let start = |t: String, k: &str, w: &str| {
        let new = format!("k_initial = {k}\nomega_initial = {w}");
        change(&t, "k_initial = 0.01\nomega_initial = 5.0", &new)
    };
    let mut bad = Vec::new();
    for (id, t, mesh, steps) in [
        ("B1", sliding(false, false, 3, 1.0), 3, 20),
        ("B2", sliding(true, true, 5, 2.0), 5, 40),
        ("B3", sliding(false, true, 2, 1.0 / 1.5), 2, 14),
        ("B4", start(sliding(true, false, 4, 1.0), "0.05", "50.0"), 4, 20),
        ("B5", start(sliding(false, true, 2, 1.0), "0.001", "2.0"), 2, 20),
    ] {
        stays(
            &format!("P9 {id} without the key"),
            &format!("{t}{BOUNDED}"),
            mesh,
            steps,
        );
        if !stays(&format!("P9 {id}"), &format!("{t}{BOUNDED}{ON}"), mesh, steps) {
            bad.push(id);
        }
    }
    assert!(bad.is_empty(), "P9 {bad:?}");
}

#[test]
fn p10_the_run_says_once_when_cells_take_the_euler_step() {
    let said = |key: &str| {
        let mut s = sim(&(sliding(false, false, 1, 1.0) + key));
        let (mut first, mut all) = (None, Vec::new());
        for i in 1..=6usize {
            step(&mut s);
            let n = fallbacks(&mut s);
            if n != [0, 0] && first.is_none() {
                first = Some((i, n));
            }
            let new = s.take_runtime_warnings();
            all.extend(new.into_iter().filter(|w| w["kind"] == "time_fallback"));
        }
        (first, all)
    };
    let (first, all) = said(ON);
    let (at, [k, omega]) = first.expect("P10: no cell took the Euler step");
    assert_eq!(all.len(), 1, "P10 {all:?}");
    println!("P10 {}", all[0]["message"]);
    let number = |q: &str| all[0][q].as_u64().unwrap() as usize;
    assert_eq!([number("step"), number("k"), number("omega")], [at, k, omega], "P10");
    let message = all[0]["message"].as_str().unwrap();
    assert!(message.contains(&format!("at step {at}, {k} of ")), "P10 {message}");
    assert!(message.contains("first order in time"), "P10 {message}");
    assert!(said("").1.is_empty(), "P10");
}

#[test]
fn p11_a_session_says_it_once_too() {
    let svc = Service::new(ServiceConfig::default());
    let call = |m: &str, p: Value| svc.call(m, &p).unwrap_or_else(|e| panic!("{m}: {e:?}"));
    for (key, want) in [(ON, vec![[2, 28, 0]]), ("", vec![])] {
        let text = change(&sliding(false, false, 1, 1.0), "end_time = 1000.0", "end_time = 0.9318") + key;
        for way in ["run.start", "run.step"] {
            let s = call("session.create", json!({ "toml": text }))["session"].clone();
            let args = if way == "run.step" {
                json!({"session": s, "count": 10})
            } else {
                json!({ "session": s })
            };
            call(way, args);
            let status = call("run.wait", json!({"session": s, "timeout_ms": 600_000}));
            assert_eq!(status["state"], "finished", "P11 {way}: {status}");
            let polled = call("events.poll", json!({"after": 0, "session": s, "limit": 5000}));
            let events = polled["events"].as_array().unwrap();
            let said: Vec<_> = events
                .iter()
                .filter(|e| e["kind"] == "warning" && e["data"]["kind"] == "time_fallback")
                .map(|e| ["step", "k", "omega"].map(|q| e["data"][q].as_u64().unwrap()))
                .collect();
            assert_eq!(said, want, "P11 {way}");
        }
    }
}

/// A resting channel whose k falls to less than a quarter in the first step.
fn channel(solver: &str, key: &str) -> String {
    format!(
        "[mesh]\ngenerator = \"box_2d\"\nnx = 6\nny = 12\nlx = 1.0\nly = 1.0\nperiodic_x = true\n[physics]\nnu = 4.6e-3\n\
         [initial]\nvelocity = [1.0, 0.0, 0.0]\n[boundaries.ymin]\nvelocity = \"fixed\"\nturbulence = \"wall\"\n\
         [boundaries.ymax]\nvelocity = \"fixed\"\nturbulence = \"wall\"\n[solver]\nconvection = \"upwind\"\n{solver}\
         [turbulence]\nmodel = \"k_omega_sst\"\nk_initial = 0.1\nomega_initial = 500.0\n{key}"
    )
}

fn transient(scheme: &str) -> String {
    format!("algorithm = \"pimple\"\nn_outer = 2\ntime_scheme = \"{scheme}\"\ndt = 0.2\nend_time = 100.0\n")
}

#[test]
fn p5_a_continued_run_gives_the_bits_of_the_uninterrupted_one() {
    for (id, t) in [
        ("sliding", sliding(false, false, 1, 1.0) + ON),
        ("resting", channel(&transient("bdf2"), ON)),
    ] {
        let dir = std::env::temp_dir().join(format!("rcfd_f1490_{id}_{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let file = dir.join("r.rcfd");
        let mut a = sim(&t);
        step(&mut a);
        a.save_restart(&file).unwrap_or_else(|e| panic!("P5 {id}: {e}"));
        let mut b = sim(&t);
        let report = b.restart_from(&file, RemapMethod::Gradient, None);
        std::fs::remove_dir_all(&dir).unwrap();
        assert_eq!(
            report.unwrap_or_else(|e| panic!("P5 {id}: {e}"))["restart"],
            "exact",
            "P5 {id}"
        );
        let mut n = [0; 2];
        for _ in 0..5 {
            step(&mut a);
            step(&mut b);
            let now = fallbacks(&mut b);
            assert_eq!(fallbacks(&mut a), now, "P5 {id}");
            n = [n[0] + now[0], n[1] + now[1]];
        }
        assert_eq!(bits(&a), bits(&b), "P5 {id}");
        println!("P5 {id}: cells after the stop {n:?}");
        assert!(n[0] > 0, "P5 {id}: no cell took the Euler step after the stop");
    }
}

#[test]
fn p6_at_its_default_the_key_changes_nothing() {
    let with = |key: &str| [channel(&transient("bdf2"), key), sliding(true, true, 1, 1.0) + key];
    for ((left_out, default), on) in with("").into_iter().zip(with(DEFAULT)).zip(with(ON)) {
        let (a, b, c) = (case(&left_out), case(&default), case(&on));
        assert_eq!(a.tree.content_hash(), b.tree.content_hash());
        assert!(!b.to_toml().contains("time_fallback"));
        assert_ne!(a.tree.content_hash(), c.tree.content_hash());
        assert!(c.to_toml().contains(ON.trim()));
        let after = |t: &str| {
            let mut s = sim(t);
            let mut n = 0;
            for _ in 0..5 {
                step(&mut s);
                n += fallbacks(&mut s).iter().sum::<usize>();
            }
            (bits(&s), n)
        };
        let (x, y, z) = (after(&left_out), after(&default), after(&on));
        assert_eq!(x, y);
        assert_eq!(x.1, 0);
        assert_ne!(x.0, z.0, "the key does nothing in this run");
    }
}

#[test]
fn p7_the_key_is_refused_where_nothing_reads_it() {
    let ok = channel(&transient("bdf2"), ON);
    let ke = ok
        .replace("k_omega_sst", "k_epsilon")
        .replace("omega_initial", "epsilon_initial");
    let steady = channel("algorithm = \"simplec\"\nmax_iterations = 1000\n", ON);
    for (id, t, why) in [
        ("k_epsilon", ke, "applies to k_omega_sst only, not to k_epsilon"),
        ("steady", steady, "needs a transient algorithm"),
        ("euler", channel(&transient("euler"), ON), "not \"euler\""),
        (
            "bdf2_bounded",
            channel(&transient("bdf2_bounded"), ON),
            "not \"bdf2_bounded\"",
        ),
    ] {
        let d = match Case::parse_toml(&t) {
            Err(d) => d,
            Ok(c) => c.semantic_errors(),
        };
        let own: Vec<_> = d.iter().filter(|d| d.path == KEY).collect();
        assert_eq!(own.len(), 1, "P7 {id}: {d:?}");
        assert!(
            own[0].message.contains(KEY) && own[0].message.contains(why),
            "P7 {id}: {}",
            own[0].message
        );
    }
}
