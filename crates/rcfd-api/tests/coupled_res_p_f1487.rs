//! F-1487 (ADR 1615): a case file with `algorithm = "coupled"` on a closed box of one row of cells, through whose walls nothing flows,
//! converges once it is solved (V1), and not before (V2). V4: boxes whose walls let a flux through keep their bits; compared in the gate.

use rcfd_api::case::Case;
use rcfd_api::sim::Simulation;
use rcfd_core::hash::fnv64;

const CAP: usize = 400;

#[derive(Clone, Copy, Debug)]
struct Row {
    cells: usize,
    aspect: f64,
    nu: f64,
    walls: &'static str,
}

fn family() -> Vec<Row> {
    let mut all = Vec::new();
    for walls in ["lid", "shear", "spin"] {
        for cells in [16, 40] {
            for aspect in [1.5, 3.0] {
                for nu in [1.0, 100.0, 1e4] {
                    if walls != "spin" || (cells == 16 && nu < 1e4) {
                        all.push(Row {
                            cells,
                            aspect,
                            nu,
                            walls,
                        });
                    }
                }
            }
        }
    }
    all
}

/// The case, with targets that nothing meets for the reference.
fn text(r: Row, linear: f64, reference: bool) -> String {
    let height = r.aspect / r.cells as f64;
    let side = |name: &str| {
        let velocity = match (r.walls, name) {
            ("spin", _) => format!(
                "velocity_expression_x = \"-1 [1/s] * (y - {} [m])\"\nvelocity_expression_y = \"1 [1/s] * x\"",
                0.5 * height
            ),
            (_, "ymax") => "velocity_value = [1.0, 0.0, 0.0]".to_string(),
            ("shear", "ymin") => "velocity_value = [-1.0, 0.0, 0.0]".to_string(),
            _ => "velocity_value = [0.0, 0.0, 0.0]".to_string(),
        };
        format!("[boundaries.{name}]\nvelocity = \"fixed\"\n{velocity}\n")
    };
    let (u, p) = if reference { (1e-14, 1e-14) } else { (1e-10, 1e-6) };
    format!(
        "[mesh]\ngenerator = \"box_2d\"\nnx = {}\nny = 1\nlx = 1.0\nly = {height:?}\n[physics]\nnu = {:?}\n{}[solver]\n\
         algorithm = \"coupled\"\nconvection = \"central\"\nmax_iterations = {CAP}\ntolerance_u = {u:e}\ntolerance_p = {p:e}\n\
         pressure_rel_tol = {linear:e}\n",
        r.cells,
        r.nu,
        ["xmin", "xmax", "ymin", "ymax"].map(side).concat()
    )
}

struct Run {
    steps: usize,
    converged: bool,
    res_p: f64,
    digest: u64,
    velocity: Vec<f64>,
}

fn run(text: &str) -> Run {
    let case = Case::parse_toml(text).unwrap_or_else(|e| panic!("{e:?}\n{text}"));
    let mut s = Simulation::new(&case).unwrap_or_else(|e| panic!("{e:?}\n{text}"));
    let (mut steps, mut res_p, mut bits) = (0, f64::NAN, Vec::new());
    while !s.is_done() && s.failure().is_none() && steps < CAP {
        res_p = s.step().res_p;
        bits.extend(res_p.to_bits().to_le_bytes());
        steps += 1;
    }
    for name in ["ux", "uy", "p"] {
        bits.extend(s.field(name).unwrap().iter().flat_map(|x| x.to_bits().to_le_bytes()));
    }
    Run {
        steps,
        converged: s.is_converged(),
        res_p,
        digest: fnv64(&bits),
        velocity: ["ux", "uy"].iter().flat_map(|k| s.field(k).unwrap().to_vec()).collect(),
    }
}

#[test]
fn v1_v2_a_solved_box_converges_and_no_other() {
    let all = family();
    assert_eq!(all.len(), 28);
    let mut wrong = Vec::new();
    for r in all {
        let reference = run(&text(r, 1e-10, true)).velocity;
        let n = reference.len() / 2;
        let top = (0..n).map(|c| reference[c].hypot(reference[n + c])).fold(1.0, f64::max);
        for linear in [1e-10, 1e-3] {
            let got = run(&text(r, linear, false));
            let gaps = got.velocity.iter().zip(&reference).map(|(a, b)| (a - b).abs());
            let far = gaps.fold(0.0, |m: f64, g| if g.is_nan() || g > m { g } else { m }) / top;
            println!(
                "V {r:?} linear {linear:e}: steps {} converged {} res_p {:.2e} away {far:.1e} digest {:016x}",
                got.steps, got.converged, got.res_p, got.digest
            );
            let near = far <= 1e-8;
            if (got.converged && !near) || (!got.converged && linear == 1e-10) {
                wrong.push(format!(
                    "{r:?} linear {linear:e}: converged {}, {far:e} away",
                    got.converged
                ));
            }
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}
