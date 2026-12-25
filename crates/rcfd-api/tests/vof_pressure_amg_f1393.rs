//! ADR 1499 (F-1393): the case key `multiphase.pressure_amg`: absent it changes nothing, `on` and `off` are the library's
//! `VofSettings::amg_pressure`, it is refused where nothing reads it, and a cavitating case of 6900 cells runs fast with `off`.

use rcfd_api::case::Case;
use rcfd_api::sim::Simulation;
use rcfd_io::native_mesh::{write_file, NativeMesh};
use rcfd_mesh::gen::{box_2d, warp};
use std::f64::consts::PI;
use std::time::Instant;

const KEY: &str = "multiphase.pressure_amg";
const CAV: &str = "\n[multiphase.cavitation]\nmodel = \"schnerr_sauer\"\nsaturation_pressure = 2339.0\nbubble_number_density = 1.0e11\nnucleus_radius = 1.0e-5\n";

/// A box of liquid without gravity whose top is open at p_rgh = 0, below the vapour pressure; `keys` go into `[multiphase]`.
fn low_pressure(nx: usize, ny: usize, keys: &str) -> String {
    let walls = "[boundaries.xmin]\nvelocity = \"fixed\"\n[boundaries.xmax]\nvelocity = \"fixed\"\n[boundaries.ymin]\nvelocity = \"fixed\"\n";
    format!(
        "[mesh]\ngenerator = \"box_2d\"\nnx = {nx}\nny = {ny}\nlx = 0.5\nly = 1.0\n[multiphase]\nenabled = true\ndensity_1 = 1000.0\ndensity_2 = 0.02\nviscosity_1 = 1.0e-3\nviscosity_2 = 1.0e-5\n{keys}{CAV}[multiphase.initial]\nshape = \"half_space\"\nnormal = [0.0, 1.0, 0.0]\npoint = [0.0, 10.0, 0.0]\n[solver]\nalgorithm = \"piso\"\nconvection = \"upwind\"\nn_correctors = 3\ndt = 1.0e-3\nend_time = 0.03\n{walls}[boundaries.ymax]\nvelocity = \"zero_gradient\"\npressure = \"fixed\"\n"
    )
}

/// The box half full with a tilted surface under gravity and no cavitation, whose multigrid is cheap (ADR 1499 amendment 1).
fn sloshing(text: &str) -> String {
    text.replace(CAV, "\n")
        .replace("normal = [0.0, 1.0, 0.0]", "normal = [0.3, 1.0, 0.0]")
        .replace("point = [0.0, 10.0, 0.0]", "point = [0.25, 0.5, 0.0]")
        .replace("[solver]\n", "[physics]\ngravity = [0.0, -9.81, 0.0]\n[solver]\n")
}

const SMALL: (usize, usize) = (10, 20);
const LARGE: (usize, usize) = (40, 60);

fn parse(text: &str) -> Case {
    Case::parse_toml(text).unwrap_or_else(|d| panic!("{d:#?}"))
}

fn sim(text: &str) -> Simulation {
    Simulation::new(&parse(text)).unwrap_or_else(|d| panic!("{d:#?}"))
}

/// The bits after 3 steps and the setting of the solver; `library` sets it without the key.
fn run(size: (usize, usize), keys: &str, library: Option<bool>) -> (Vec<u64>, bool) {
    let text = low_pressure(size.0, size.1, keys);
    let mut s = sim(&if size == LARGE { sloshing(&text) } else { text });
    if let Some(on) = library {
        s.vof_solver_mut().unwrap().settings.amg_pressure = on;
    }
    for _ in 0..3 {
        s.step();
        assert!(s.failure().is_none(), "{:?}", s.failure());
    }
    let v = s.vof_solver().unwrap();
    let all = v.u.values.iter().flatten().chain(&v.p).chain(&v.p_rgh.values);
    let bits = all.chain(&v.phi).chain(&v.transport.alpha.values).map(|x| x.to_bits());
    (bits.collect(), v.settings.amg_pressure)
}

const AUTO: &str = "pressure_amg = \"auto\"\n";
const ON: &str = "pressure_amg = \"on\"\n";
const OFF: &str = "pressure_amg = \"off\"\n";

#[test]
fn k1_without_the_key_the_rule_of_2000_cells_stays() {
    for (size, amg) in [(SMALL, false), (LARGE, true)] {
        let (absent, auto) = (run(size, "", None), run(size, AUTO, None));
        println!("K1 {size:?}: amg {} and {}", absent.1, auto.1);
        assert_eq!((absent.1, auto.1), (amg, amg));
        assert!(absent.0 == auto.0, "K1 {size:?}");
    }
}

#[test]
fn k3_the_default_stays_out_of_the_hash_and_the_text() {
    let of = |keys: &str| {
        let c = parse(&low_pressure(SMALL.0, SMALL.1, keys));
        (c.tree.content_hash(), c.to_toml())
    };
    let without = of("");
    assert!(!without.1.contains("pressure_amg"));
    assert!(of(AUTO) == without);
    let off = of(OFF);
    assert!(off.0 != without.0);
    assert_eq!(parse(&off.1).tree.content_hash(), off.0);
}

#[test]
fn k4_on_and_off_are_the_library_setting() {
    for (size, key, set) in [(LARGE, OFF, false), (SMALL, ON, true)] {
        let (key, library, default) = (run(size, key, None), run(size, "", Some(set)), run(size, "", None));
        assert_eq!(key.1, set, "K4 {size:?}");
        assert!(key.0 == library.0, "K4 {size:?}: not the library setting");
        assert!(key.0 != default.0, "K4 {size:?}: the key changes nothing");
    }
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
    let case = low_pressure(SMALL.0, SMALL.1, OFF);
    let device = |name: &str| format!("{case}[linear_solver]\ndevice = \"{name}\"\n");
    for (what, text) in [
        ("disabled", case.replace("enabled = true", "enabled = false")),
        ("cuda", device("cuda")),
        ("unknown value", case.replace(OFF, "pressure_amg = \"yes\"\n")),
    ] {
        println!(
            "K5 {what}: {}",
            at(&text).unwrap_or_else(|| panic!("{what}: nothing at {KEY}"))
        );
    }
    assert_eq!(at(&case), None);
    assert_eq!(at(&device("auto")), None);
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
        let path = std::env::temp_dir().join(format!("rcfd_f1393_{}_{name}.rcfdmesh", std::process::id()));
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
fn venturi(name: &str, keys: &str) -> (f64, Simulation) {
    let file = MeshFile::new(name);
    let p_out = 2339.0 + 0.40 * 0.5 * 1000.0 * 14.0f64.powi(2);
    let u_in = 14.0 * (0.0166f64 / 0.05).powi(2);
    let text = format!(
        "[mesh]\nsource = \"file\"\nfile = '{}'\n[initial]\nvelocity = [{u_in:?}, 0.0, 0.0]\npressure = {p_out:?}\n[multiphase]\nenabled = true\ndensity_1 = 1000.0\ndensity_2 = 0.02\nviscosity_1 = 1.0e-3\nviscosity_2 = 1.0e-5\n{keys}{CAV}[multiphase.initial]\nshape = \"half_space\"\nnormal = [1.0, 0.0, 0.0]\npoint = [10.0, 0.0, 0.0]\n[solver]\nalgorithm = \"piso\"\nn_correctors = 3\ndt = 1.0e-5\nend_time = 1.0\n[boundaries.xmin]\nvelocity = \"fixed\"\nvelocity_value = [{u_in:?}, 0.0, 0.0]\n[boundaries.xmax]\nvelocity = \"zero_gradient\"\npressure = \"fixed\"\npressure_value = {p_out:?}\n[boundaries.ymin]\nvelocity = \"fixed\"\n[boundaries.ymax]\nvelocity = \"fixed\"\n",
        file.0.display()
    );
    let mut s = sim(&text);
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
fn t1_the_venturi_from_a_case_file() {
    let (wall, s) = venturi("off", OFF);
    let v = s.vof_solver().unwrap();
    assert_eq!(v.p.len(), 6900);
    assert!(v.p.iter().chain(v.u.values.iter().flatten()).all(|x| x.is_finite()));
    let vapour = v.transport.alpha.values.iter().fold(0.0f64, |m, a| m.max(1.0 - a));
    let nuclei = v.settings.cavitation.unwrap().alpha_floor();
    println!("T1: 2 steps in {wall:.3} s, largest vapour fraction {vapour:.4e}, nuclei {nuclei:.4e}");
    assert!(vapour > 1.01 * nuclei, "T1: no cavity");
    assert!(wall <= 10.0, "T1 {wall}");
}

#[test]
#[ignore = "heavy record of ADR 1499: the same two steps with the AMG, about 2 min"]
fn recorded_the_venturi_with_the_amg() {
    let ((on, a), (off, b)) = (venturi("auto", ""), venturi("off2", OFF));
    let (a, b) = (&a.vof_solver().unwrap().p, &b.vof_solver().unwrap().p);
    let dp = a.iter().zip(b).fold(0.0f64, |m, (x, y)| m.max((x - y).abs()));
    let most = a.iter().fold(0.0f64, |m, x| m.max(x.abs()));
    println!("recorded: {on:.2} s with the AMG, {off:.2} s without; largest difference of p {dp:.3e} Pa, {:.3e} of the largest", dp / most);
}
