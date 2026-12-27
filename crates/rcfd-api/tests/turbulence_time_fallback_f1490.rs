//! F-1490 (ADR 1619): the case key `turbulence.time_fallback`. P1 and P2 the sliding cases of ADR 1616 and their finer meshes stay
//! in range with k and omega above zero; P5 a stopped and continued run gives the bits of the uninterrupted one; P6 at its default
//! the key changes no bit, no hash and no text; P7 where nothing reads it, it is refused by name.
#[path = "f1452/mod.rs"]
mod f1452;

use f1452::{bdf2, change, piso, text, SST};
use rcfd_api::case::Case;
use rcfd_api::sim::Simulation;
use rcfd_post::remap::RemapMethod;
use rcfd_turb::sst::wall_omega;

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

fn fallbacks(s: &mut Simulation) -> [u64; 2] {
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
fn sliding(sector: bool, is_piso: bool, mesh: usize, time: usize) -> String {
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
    change(&t, "dt = 0.1553", &format!("dt = {}", 0.1553 / time as f64))
}

/// P1 and P2 to t = 3.106. After a step a value equal to the floor of the model would be one that was cut.
fn in_range(sector: bool, rows: &[(usize, usize)], keys: &str) {
    let mut bad = Vec::new();
    for is_piso in [false, true] {
        for &(mesh, time) in rows {
            let mut s = sim(&(sliding(sector, is_piso, mesh, time) + keys));
            let explained = wall_omega(0.01, 0.0625 / mesh as f64);
            let (mut top, mut low) = (0.0f64, [f64::INFINITY; 2]);
            for _ in 0..20 * time {
                step(&mut s);
                let lowest = |q: &str| s.field(q).unwrap().iter().copied().fold(f64::INFINITY, f64::min);
                low = [low[0].min(lowest("k")), low[1].min(lowest("omega"))];
                let w = s.field("omega").unwrap().iter().copied().fold(0.0, f64::max);
                top = top.max(w / explained);
            }
            let id = format!("sector {sector}, piso {is_piso}, cells x {mesh}, step / {time}");
            let n = fallbacks(&mut s);
            println!(
                "P1 {id}: omega at most {top:.3} Q, lowest k {:.2e}, omega {:.2e}, cells {n:?}",
                low[0], low[1]
            );
            if !(top <= 2.0 && low[0] > 1e-12 && low[1] > 1e-10 && s.turbulence_runaway().is_none()) {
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
        ("sliding", sliding(false, false, 1, 1) + ON),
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
        for _ in 0..5 {
            step(&mut a);
            step(&mut b);
        }
        assert_eq!(bits(&a), bits(&b), "P5 {id}");
        let n = fallbacks(&mut b);
        println!("P5 {id}: cells after the stop {n:?}");
        assert!(n[0] > 0, "P5 {id}: no cell took the Euler step after the stop");
    }
}

#[test]
fn p6_at_its_default_the_key_changes_nothing() {
    let with = |key: &str| [channel(&transient("bdf2"), key), sliding(true, true, 1, 1) + key];
    for ((left_out, default), on) in with("").into_iter().zip(with(DEFAULT)).zip(with(ON)) {
        let (a, b, c) = (case(&left_out), case(&default), case(&on));
        assert_eq!(a.tree.content_hash(), b.tree.content_hash());
        assert!(!b.to_toml().contains("time_fallback"));
        assert_ne!(a.tree.content_hash(), c.tree.content_hash());
        assert!(c.to_toml().contains(ON.trim()));
        let after = |t: &str| {
            let mut s = sim(t);
            (0..5).for_each(|_| step(&mut s));
            (bits(&s), fallbacks(&mut s))
        };
        let (x, y, z) = (after(&left_out), after(&default), after(&on));
        assert_eq!(x, y);
        assert_eq!(x.1, [0, 0]);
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
