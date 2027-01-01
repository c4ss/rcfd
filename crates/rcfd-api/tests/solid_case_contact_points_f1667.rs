//! F-1667 (ADR 1749): the pressure at single nodes of a contact whose faces do not match, with `symmetric_points`. Q1: the 12
//! points; Q2 to Q5, Q9: a press fit of a shaft in a ring against its closed form, on several meshes and with the nodes of the
//! cells in several orders; Q6: mean pressures; Q7: a joint with friction; Q8: hexahedra. Every value is printed.

#[path = "f1643/cases.rs"]
mod cases;
mod curved_ring;

use curved_ring::{rings, Ring};
use rcfd_api::solid_case::{run_solid_case_any, CaseRun, SolidRun};
use rcfd_fem::contact::points::rule;
use std::path::Path;

const EVEN: &str = "symmetric_points = true\n";
/// Bore and rim of the shaft, rim of the ring, width; moduli and Poisson's ratios of shaft and ring (ADR 1677).
const RADII: [f64; 3] = [0.02, 0.04, 0.07];
const WIDTH: f64 = 0.005;
const E: [f64; 2] = [2.1e11, 7.0e10];
const NU: [f64; 2] = [0.3, 0.33];
const FIT: f64 = 2.0e-5;

struct Checks(Vec<String>);

impl Checks {
    fn holds(&mut self, name: &str, ok: bool, detail: &str) {
        println!("{name}: {detail} {}", if ok { "met" } else { "MISSED" });
        if !ok {
            self.0.push(format!("{name}: {detail}"));
        }
    }
    fn at_most(&mut self, name: &str, value: f64, limit: f64) {
        self.holds(name, value <= limit, &format!("{value:.3e} (limit <= {limit:e})"));
    }
    fn finish(self) {
        assert!(self.0.is_empty(), "missed: {:?}", self.0);
    }
}

/// The largest of the values; infinite if one is not a number.
fn worst(values: impl IntoIterator<Item = f64>) -> f64 {
    values
        .into_iter()
        .fold(0.0, |m, v| if v.is_nan() { f64::INFINITY } else { v.max(m) })
}

/// The pressure of the fit for the interference `i`.
fn fit_pressure(i: f64) -> f64 {
    let [a, b, c] = RADII.map(|r| r * r);
    let shaft = ((b + a) / (b - a) - NU[0]) / E[0];
    let ring = ((c + b) / (c - b) + NU[1]) / E[1];
    i / (RADII[1] * (ring + shaft))
}

/// How far the rim of the free shaft moves out under the pressure `q` in its bore.
fn growth(q: f64) -> f64 {
    let [a, b, _] = RADII.map(|r| r * r);
    2.0 * q * a * RADII[1] / (E[0] * (b - a))
}

/// The mid-edge nodes of a 10-node tetrahedron of Gmsh, by the corners of their edges.
const EDGES: [[usize; 2]; 6] = [[0, 1], [1, 2], [2, 0], [3, 0], [2, 3], [1, 3]];

/// The orders of four corners that keep the volume positive.
fn even_orders() -> Vec<[usize; 4]> {
    let all = (0..256).map(|n| [n / 64, n / 16 % 4, n / 4 % 4, n % 4]);
    let turned = |p: &[usize; 4]| {
        (0..4)
            .flat_map(|i| (i + 1..4).map(move |j| (i, j)))
            .filter(|&(i, j)| p[i] > p[j])
            .count()
    };
    all.filter(|p| (0..4).all(|k| p.contains(&k)) && turned(p) % 2 == 0)
        .collect()
}

/// The mesh file `text` with the nodes of every 10-node tetrahedron in an order drawn at random; as it is for `seed` 0.
fn shuffled(text: &str, seed: u64) -> String {
    if seed == 0 {
        return text.into();
    }
    let orders = even_orders();
    assert_eq!(orders.len(), 12);
    let mut state = seed;
    let mut out = String::new();
    for line in text.lines() {
        let words: Vec<&str> = line.split_whitespace().collect();
        if words.len() == 15 && words[1] == "11" {
            // the generator of Knuth's MMIX, only to draw an order
            state = state
                .wrapping_mul(6364136223846793005)
                .wrapping_add(1442695040888963407);
            let p = orders[(state >> 33) as usize % orders.len()];
            let (head, old) = words.split_at(5);
            let mut new: Vec<&str> = p.iter().map(|&k| old[k]).collect();
            for [a, b] in EDGES {
                let (a, b) = (p[a], p[b]);
                let edge = EDGES.iter().position(|e| *e == [a, b] || *e == [b, a]).unwrap();
                new.push(old[4 + edge]);
            }
            out += &format!("{} {}\n", head.join(" "), new.join(" "));
        } else {
            out += line;
            out.push('\n');
        }
    }
    out
}

#[derive(Clone, Copy)]
struct Fit {
    tets: bool,
    /// Cells through the wall, round the quarter and along the axis, of the shaft and of the ring.
    cells: [[usize; 3]; 2],
    seed: u64,
    /// The keys of `[contact_solver]`.
    keys: &'static str,
    /// Added to the radius of the bore of the ring.
    clearance: f64,
    interference: f64,
    /// The pressure in the bore of the shaft.
    inside: f64,
    ring_first: bool,
}

/// C5 of ADR 1732.
const C5: Fit = Fit {
    tets: true,
    cells: [[4, 32, 2], [5, 32, 1]],
    seed: 0,
    keys: EVEN,
    clearance: 0.0,
    interference: FIT,
    inside: 0.0,
    ring_first: false,
};

struct Solved {
    run: Box<SolidRun>,
    /// The nodal pressures of the first surface by the place of the node, sorted.
    pressures: Vec<([u64; 3], f64)>,
    /// The mean pressure of the report.
    mean: f64,
}

impl Fit {
    /// The fit with other cells round the quarter and along the axis.
    fn on(round: [usize; 2], along: [usize; 2]) -> Fit {
        Fit {
            cells: [[4, round[0], along[0]], [5, round[1], along[1]]],
            ..C5
        }
    }

    fn solve(&self, name: &str) -> Solved {
        let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join("f1667").join(name);
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let ring = |name, radii, cells| Ring {
            name,
            radii,
            high: WIDTH,
            cells,
        };
        let parts = [
            ring("ring", [RADII[1] + self.clearance, RADII[2]], self.cells[1]),
            ring("shaft", [RADII[0], RADII[1]], self.cells[0]),
        ];
        std::fs::write(dir.join("fit.msh"), shuffled(&rings(&parts, self.tets), self.seed)).unwrap();
        let mut text = String::from(
            "[mesh]\nsource = \"file\"\nfile = \"fit.msh\"\nelement_order = \"file\"\n\n[output]\nvtu = \"fit.vtu\"\n\n",
        );
        for (k, part) in ["shaft", "ring"].into_iter().enumerate() {
            text += &format!(
                "[materials.{part}]\nelement_set = \"{part}\"\nyoungs_modulus = {:?}\npoisson_ratio = {:?}\n\n",
                E[k], NU[k]
            );
            for (side, c) in [("y0", "y"), ("x0", "x"), ("low", "z")] {
                text += &format!("[constraints.{part}_{side}]\nset = \"{part}_{side}\"\ncomponents = [\"{c}\"]\n\n");
            }
        }
        if self.inside > 0.0 {
            text += &format!(
                "[loads.inside]\nkind = \"pressure\"\nset = \"shaft_bore\"\npressure = {:?}\n\n",
                self.inside
            );
        }
        let mut surfaces = ["ring_bore", "shaft_rim"];
        if !self.ring_first {
            surfaces.reverse();
        }
        text += &format!("[contacts.fit]\nsurfaces = {surfaces:?}\n");
        if self.interference > 0.0 {
            text += &format!("interference = {:?}\n", self.interference);
        }
        text += &format!("\n[contact_solver]\n{}", self.keys);
        let file = dir.join("case.toml");
        std::fs::write(&file, &text).unwrap();
        let run = match run_solid_case_any(&file, None) {
            Ok(CaseRun::Solid(r)) => r,
            Ok(_) => panic!("not a plain run"),
            Err(d) => panic!("{name}: {d:?}\n{text}"),
        };
        let vtu = std::fs::read_to_string(dir.join("fit.vtu")).unwrap();
        let body = &vtu[vtu.find("Name=\"contact_pressure\"").unwrap()..];
        let body = &body[body.find('>').unwrap() + 1..];
        let all: Vec<f64> = body[..body.find('<').unwrap()]
            .split_whitespace()
            .map(|x| x.parse().unwrap())
            .collect();
        let mesh = run.setup.model.mesh();
        let nodes = mesh.surface_set_nodes(surfaces[0]).unwrap();
        let mut pressures: Vec<_> = nodes
            .iter()
            .map(|&n| (mesh.nodes()[n].map(f64::to_bits), all[n]))
            .collect();
        pressures.sort_by_key(|p| p.0);
        let faces = mesh.surface_set(surfaces[0]).unwrap();
        let area: f64 = faces.iter().map(|&f| mesh.face_area(f)).sum();
        let mean = run.report["contacts"]["fit"]["normal_force"].as_f64().unwrap() / area;
        Solved { run, pressures, mean }
    }

    /// The largest distance of a nodal pressure from the closed form, over it.
    fn worst_node(&self, name: &str) -> (f64, Solved) {
        let s = self.solve(name);
        let exact = fit_pressure(FIT);
        let off = worst(s.pressures.iter().map(|p| (p.1 / exact - 1.0).abs()));
        println!("{name}: worst node {off:.3e}, mean {:.3e} off", s.mean / exact - 1.0);
        (off, s)
    }
}

/// The largest difference of a nodal pressure between two runs on the same geometry, over the closed form.
fn apart(a: &Solved, b: &Solved) -> f64 {
    assert!(a.pressures.iter().map(|p| p.0).eq(b.pressures.iter().map(|p| p.0)));
    let pairs = a.pressures.iter().zip(&b.pressures);
    worst(pairs.map(|(x, y)| (x.1 - y.1).abs())) / fit_pressure(FIT)
}

#[test]
fn q1_the_rule_is_exact_to_degree_six_and_treats_the_corners_alike() {
    let mut c = Checks(Vec::new());
    let points = rule(6, true).unwrap();
    assert_eq!(points.len(), 12);
    let factorial = |n: i32| (1..=n).map(f64::from).product::<f64>();
    for (i, j) in (0..=6).flat_map(|i| (0..=6 - i).map(move |j| (i, j))) {
        let sum: f64 = points.iter().map(|([u, v], w)| w * u.powi(i) * v.powi(j)).sum();
        let exact = factorial(i) * factorial(j) / factorial(i + j + 2);
        c.at_most(&format!("Q1 u^{i} v^{j}"), (sum - exact).abs(), 1e-15);
    }
    for (name, moved) in [
        ("corners 1 and 2", (|[u, v]| [v, u]) as fn([f64; 2]) -> [f64; 2]),
        ("corners 0 and 1", |[u, v]| [1.0 - u - v, v]),
    ] {
        let near = |at: [f64; 2], w: f64| {
            let far = |([u, v], own): &([f64; 2], f64)| (at[0] - u).abs().max((at[1] - v).abs()).max((w - own).abs());
            points.iter().map(far).fold(f64::INFINITY, f64::min)
        };
        let off = worst(points.iter().map(|&(at, w)| near(moved(at), w)));
        c.at_most(&format!("Q1 {name} exchanged"), off, 1e-15);
    }
    c.finish();
}

#[test]
fn q2_q3_q9_every_nodal_pressure_in_every_order_of_the_nodes() {
    let mut c = Checks(Vec::new());
    let [first, second, third] = [0, 1, 2].map(|seed| {
        let (off, s) = Fit { seed, ..C5 }.worst_node(&format!("q2-{seed}"));
        c.at_most(&format!("Q2 order {seed}"), off, 0.025);
        s
    });
    for (name, a, b) in [
        ("0 and 1", &first, &second),
        ("0 and 2", &first, &third),
        ("1 and 2", &second, &third),
    ] {
        c.at_most(&format!("Q3 orders {name}"), apart(a, b), 1e-6);
    }
    let condensed = Fit {
        keys: "symmetric_points = true\ncondense = \"on\"\n",
        ..C5
    };
    let on = condensed.solve("q9");
    let told = on.run.report["contact_condensation"]["condensed"] == true;
    c.holds("Q9 condensed", told, "said");
    c.at_most("Q9", apart(&first, &on), 1e-6);
    c.finish();
}

#[test]
fn q4_q5_faces_that_match_and_other_meshes() {
    let mut c = Checks(Vec::new());
    for (name, round, along, limit) in [
        ("Q4 2 on 2", [32, 32], [2, 2], 0.01),
        ("Q5 1 on 2", [32, 32], [1, 2], 0.05),
        ("Q5 3 on 2", [32, 32], [3, 2], 0.05),
        ("Q5 28 on 32", [28, 32], [2, 1], 0.05),
    ] {
        let off = Fit::on(round, along).worst_node(&name.replace(' ', "-")).0;
        c.at_most(name, off, limit);
    }
    c.finish();
}

#[test]
fn q6_the_mean_pressures_of_a_coarse_fit() {
    let mut c = Checks(Vec::new());
    // C1 and C4 of ADR 1732
    let coarse = Fit {
        cells: [[3, 8, 1], [4, 10, 2]],
        ring_first: true,
        ..C5
    };
    let pressed = coarse.solve("q6-c1").mean / fit_pressure(FIT) - 1.0;
    c.at_most("Q6 C1", pressed.abs(), 0.01);
    let inside = 3.0e8;
    let closed = Fit {
        clearance: FIT,
        interference: 0.0,
        inside,
        ..coarse
    };
    let exact = fit_pressure(growth(inside) - FIT);
    c.at_most("Q6 C4", (closed.solve("q6-c4").mean / exact - 1.0).abs(), 0.02);
    c.finish();
}

#[test]
fn q7_a_joint_with_friction() {
    let mut c = Checks(Vec::new());
    let of = |keys: &str| {
        let dir = Path::new(env!("CARGO_TARGET_TMPDIR"))
            .join("f1667")
            .join(format!("q7-{}", keys.len()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let file = dir.join("case.toml");
        std::fs::write(&file, cases::case("F", cases::cells("1"), keys)).unwrap();
        let r = match run_solid_case_any(&file, None) {
            Ok(CaseRun::Solid(r)) => r,
            Ok(_) => panic!("not a plain run"),
            Err(d) => panic!("{d:?}"),
        };
        let number = |v: &serde_json::Value| v.as_f64().unwrap();
        [
            number(&r.report["contacts"]["split"]["normal_force"]),
            number(&r.report["preloads"]["bolt"]["force"]),
        ]
    };
    let (today, even) = (of(""), of(EVEN));
    println!("Q7 {today:?} {even:?}");
    c.holds("Q7", today != even, "other points");
    for (name, a, b) in [("normal force", today[0], even[0]), ("bolt", today[1], even[1])] {
        c.at_most(&format!("Q7 {name}"), (b / a - 1.0).abs(), 0.01);
    }
    c.finish();
}

#[test]
fn q8_hexahedra_keep_their_bits() {
    let mut c = Checks(Vec::new());
    let coarse = Fit {
        tets: false,
        cells: [[3, 8, 1], [4, 10, 2]],
        ..C5
    };
    let [with, without] = [EVEN, ""].map(|keys| Fit { keys, ..coarse }.solve(&format!("q8-{}", keys.len())));
    let bits = |s: &Solved| -> Vec<u64> { s.pressures.iter().map(|p| p.1.to_bits()).collect() };
    c.holds("Q8", bits(&with) == bits(&without), "equal bits");
    c.finish();
}
