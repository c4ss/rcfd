//! ADR 1509 (F-1400): the case key `multiphase.pressure_amg_dominant_rows_out`: absent it changes nothing, set it is the library's
//! `LinearOptions::amg_dominant_rows_out`, it is refused where nothing reads it, and a cavitating case of 6900 cells runs fast
//! with its multigrid on.

use rcfd_api::case::Case;
use rcfd_api::sim::Simulation;
use rcfd_io::native_mesh::{write_file, NativeMesh};
use rcfd_mesh::gen::{box_2d, warp};
use std::f64::consts::PI;
use std::time::Instant;

const KEY: &str = "multiphase.pressure_amg_dominant_rows_out";
const ON: &str = "pressure_amg_dominant_rows_out = true\n";
const FALSE: &str = "pressure_amg_dominant_rows_out = false\n";
const CAV: &str = "\n[multiphase.cavitation]\nmodel = \"schnerr_sauer\"\nsaturation_pressure = 2339.0\nbubble_number_density = 1.0e11\nnucleus_radius = 1.0e-5\n";

/// A box of liquid without gravity whose top is open at p_rgh = 0, below the vapour pressure; `keys` go into `[multiphase]`.
fn low_pressure(nx: usize, ny: usize, keys: &str) -> String {
    let walls = "[boundaries.xmin]\nvelocity = \"fixed\"\n[boundaries.xmax]\nvelocity = \"fixed\"\n[boundaries.ymin]\nvelocity = \"fixed\"\n";
    format!(
        "[mesh]\ngenerator = \"box_2d\"\nnx = {nx}\nny = {ny}\nlx = 0.5\nly = 1.0\n[multiphase]\nenabled = true\ndensity_1 = 1000.0\ndensity_2 = 0.02\nviscosity_1 = 1.0e-3\nviscosity_2 = 1.0e-5\n{keys}{CAV}[multiphase.initial]\nshape = \"half_space\"\nnormal = [0.0, 1.0, 0.0]\npoint = [0.0, 10.0, 0.0]\n[solver]\nalgorithm = \"piso\"\nconvection = \"upwind\"\nn_correctors = 3\ndt = 1.0e-3\nend_time = 0.03\n{walls}[boundaries.ymax]\nvelocity = \"zero_gradient\"\npressure = \"fixed\"\n"
    )
}

const SMALL: (usize, usize) = (10, 20);
const LARGE: (usize, usize) = (40, 60);

fn parse(text: &str) -> Case {
    Case::parse_toml(text).unwrap_or_else(|d| panic!("{d:#?}"))
}

fn sim(text: &str) -> Simulation {
    Simulation::new(&parse(text)).unwrap_or_else(|d| panic!("{d:#?}"))
}

/// The bits of u, p, p_rgh, the flux and alpha.
fn bits(s: &Simulation) -> Vec<u64> {
    let v = s.vof_solver().unwrap();
    let all = v.u.values.iter().flatten().chain(&v.p).chain(&v.p_rgh.values);
    let bits = all.chain(&v.phi).chain(&v.transport.alpha.values).map(|x| x.to_bits());
    bits.collect()
}

/// The box after 3 steps.
fn run(size: (usize, usize), keys: &str) -> Simulation {
    let mut s = sim(&low_pressure(size.0, size.1, keys));
    for _ in 0..3 {
        s.step();
        assert!(s.failure().is_none(), "{:?}", s.failure());
    }
    s
}

#[test]
fn k1_absent_is_false() {
    let (absent, set) = (run(SMALL, ""), run(SMALL, FALSE));
    for s in [&absent, &set] {
        assert!(!s.vof_solver().unwrap().settings.linear.amg_dominant_rows_out);
    }
    assert!(bits(&absent) == bits(&set), "K1");
}

#[test]
#[ignore = "record of ADR 1509 K2: digests to compare with the base"]
fn k2_digests() {
    for size in [SMALL, LARGE] {
        let h = (bits(&run(size, "")).iter()).fold(0xcbf2_9ce4_8422_2325u64, |h, x| {
            (h ^ x).wrapping_mul(0x0000_0100_0000_01b3)
        });
        let c = parse(&low_pressure(size.0, size.1, ""));
        println!("K2 {size:?} {h:016x} hash {}", c.tree.content_hash());
    }
}

#[test]
fn k3_the_default_stays_out_of_the_hash_and_the_text() {
    let of = |keys: &str| {
        let c = parse(&low_pressure(SMALL.0, SMALL.1, keys));
        (c.tree.content_hash(), c.to_toml())
    };
    let without = of("");
    assert!(!without.1.contains("dominant_rows"));
    assert!(of(FALSE) == without);
    let on = of(ON);
    assert!(on.0 != without.0);
    assert_eq!(parse(&on.1).tree.content_hash(), on.0);
}

#[test]
fn k5_the_refusals_at_the_key() {
    let at = |text: &str| {
        let d = match Case::parse_toml(text) {
            Ok(c) => c.semantic_errors(),
            Err(d) => d,
        };
        d.into_iter().find(|x| x.path == KEY).map(|x| x.message)
    };
    let case = low_pressure(SMALL.0, SMALL.1, ON);
    let amg = |v: &str| case.replace(ON, &format!("{ON}pressure_amg = \"{v}\"\n"));
    for (what, text) in [
        ("disabled", case.replace("enabled = true", "enabled = false")),
        ("AMG off", amg("off")),
        ("cuda", format!("{case}[linear_solver]\ndevice = \"cuda\"\n")),
    ] {
        println!(
            "K5 {what}: {}",
            at(&text).unwrap_or_else(|| panic!("{what}: nothing at {KEY}"))
        );
    }
    assert_eq!(at(&amg("on")), None);
}

/// ADR 1482's mesh (345 x 20 cells, 2 degrees) with the side planes `empty`, in a file of its own.
struct MeshFile(std::path::PathBuf);

impl MeshFile {
    fn new(name: &str) -> Self {
        let (rp, rt) = (0.025f64, 0.0083f64);
        let (lc, ld) = (
            (rp - rt) / 18f64.to_radians().tan(),
            (rp - rt) / 8f64.to_radians().tan(),
        );
        let radius = |x: f64| {
            if x <= -lc || x >= ld {
                rp
            } else if x <= 0.0 {
                rt + (rp - rt) * (-x / lc)
            } else {
                rt + (rp - rt) * (x / ld)
            }
        };
        let m = box_2d(345, 20, 0.345, 1.0, false, false).unwrap();
        let thickness = m.points().iter().fold(0.0f64, |t, p| t.max(p[2]));
        let m = warp(&m, |p| {
            let x = p[0] - 0.075;
            let r = radius(x) * (0.01 + 0.99 * p[1]);
            let phi = (p[2] / thickness - 0.5) * 2.0 * PI / 180.0;
            [x, r * phi.cos(), r * phi.sin()]
        })
        .unwrap();
        let path = std::env::temp_dir().join(format!("rcfd_f1400_{}_{name}.rcfdmesh", std::process::id()));
        write_file(
            &path,
            &NativeMesh {
                mesh: Some(m),
                ..NativeMesh::default()
            },
        )
        .unwrap();
        MeshFile(path)
    }
}

impl Drop for MeshFile {
    fn drop(&mut self) {
        let _ = std::fs::remove_file(&self.0);
    }
}

/// Two steps of the venturi at sigma = 0.40 from a case with `keys`: the wall time of both and the run.
fn venturi(name: &str, keys: &str, library: bool) -> (f64, Simulation) {
    let file = MeshFile::new(name);
    let p_out = 2339.0 + 0.40 * 0.5 * 1000.0 * 14.0f64.powi(2);
    let u_in = 14.0 * (0.0166f64 / 0.05).powi(2);
    let text = format!(
        "[mesh]\nsource = \"file\"\nfile = '{}'\n[initial]\nvelocity = [{u_in:?}, 0.0, 0.0]\npressure = {p_out:?}\n[multiphase]\nenabled = true\ndensity_1 = 1000.0\ndensity_2 = 0.02\nviscosity_1 = 1.0e-3\nviscosity_2 = 1.0e-5\n{keys}{CAV}[multiphase.initial]\nshape = \"half_space\"\nnormal = [1.0, 0.0, 0.0]\npoint = [10.0, 0.0, 0.0]\n[solver]\nalgorithm = \"piso\"\nn_correctors = 3\ndt = 1.0e-5\nend_time = 1.0\n[boundaries.xmin]\nvelocity = \"fixed\"\nvelocity_value = [{u_in:?}, 0.0, 0.0]\n[boundaries.xmax]\nvelocity = \"zero_gradient\"\npressure = \"fixed\"\npressure_value = {p_out:?}\n[boundaries.ymin]\nvelocity = \"fixed\"\n[boundaries.ymax]\nvelocity = \"fixed\"\n",
        file.0.display()
    );
    let mut s = sim(&text);
    if library {
        s.vof_solver_mut().unwrap().settings.linear.amg_dominant_rows_out = true;
    }
    let mut wall = 0.0;
    for k in 1..=2 {
        let t = Instant::now();
        s.step();
        let step = t.elapsed().as_secs_f64();
        wall += step;
        assert!(s.failure().is_none(), "{:?}", s.failure());
        let v = s.vof_solver().unwrap();
        println!(
            "T1 {name}, step {k}: {step:.3} s, amg {}, re-linearisations {}, difference {:.3e}",
            v.settings.amg_pressure, v.cav_iters, v.cav_disc
        );
    }
    (wall, s)
}

#[test]
fn k4_k6_t1_the_venturi_with_its_multigrid_on() {
    let (wall, key) = venturi("key", ON, false);
    let (_, library) = venturi("library", "", true);
    let (_, off) = venturi("off", "pressure_amg = \"off\"\n", false);
    let v = key.vof_solver().unwrap();
    assert_eq!(v.p.len(), 6900);
    assert!(v.settings.amg_pressure, "K4: the multigrid is off");
    let most = v.p.iter().fold(0.0f64, |m, x| m.max(x.abs()));
    let other = &off.vof_solver().unwrap().p;
    let dp = v.p.iter().zip(other).fold(0.0f64, |m, (x, y)| m.max((x - y).abs())) / most;
    println!("K6 {dp:.3e}; T1 {wall:.3} s");
    assert!(bits(&key) == bits(&library), "K4: not the library option");
    assert!(dp <= 1e-7, "K6 {dp}");
    assert!(wall <= 10.0, "T1 {wall}");
}
