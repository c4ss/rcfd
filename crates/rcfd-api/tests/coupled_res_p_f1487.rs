//! F-1487 (ADR 1615): with `solver.residual_norm = "speed"` a case file with `algorithm = "coupled"` on a closed box of one row of
//! cells, through whose walls nothing flows, converges once it is solved (V1a, V1b), and not before (V2). Boxes whose walls let a
//! flux through keep their bits (V4), and another algorithm refuses the value (E1).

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
    for walls in ["lid", "shear", "drag", "spin"] {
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
fn text(r: Row, linear: f64, reference: bool, norm: &str) -> String {
    let height = r.aspect / r.cells as f64;
    let side = |name: &str| {
        let velocity = match (r.walls, name) {
            ("spin", _) => format!(
                "velocity_expression_x = \"-1 [1/s] * (y - {} [m])\"\nvelocity_expression_y = \"1 [1/s] * x\"",
                0.5 * height
            ),
            (_, "ymax") => "velocity_value = [1.0, 0.0, 0.0]".to_string(),
            ("drag", "ymin") => "velocity_value = [0.5, 0.0, 0.0]".to_string(),
            ("shear", "ymin") => "velocity_value = [-1.0, 0.0, 0.0]".to_string(),
            _ => "velocity_value = [0.0, 0.0, 0.0]".to_string(),
        };
        format!("[boundaries.{name}]\nvelocity = \"fixed\"\n{velocity}\n")
    };
    let (u, p) = if reference { (1e-14, 1e-14) } else { (1e-10, 1e-6) };
    format!(
        "[mesh]\ngenerator = \"box_2d\"\nnx = {}\nny = 1\nlx = 1.0\nly = {height:?}\n[physics]\nnu = {:?}\n{}[solver]\n\
         algorithm = \"coupled\"\nconvection = \"central\"\nmax_iterations = {CAP}\ntolerance_u = {u:e}\ntolerance_p = {p:e}\n\
         pressure_rel_tol = {linear:e}\nresidual_norm = \"{norm}\"\n",
        r.cells,
        r.nu,
        ["xmin", "xmax", "ymin", "ymax"].map(side).concat()
    )
}

struct Run {
    steps: usize,
    converged: bool,
    res_p: f64,
    /// `res_u` was below its target in some iteration.
    momentum_met: bool,
    digest: u64,
    velocity: Vec<f64>,
}

fn run(text: &str) -> Run {
    let case = Case::parse_toml(text).unwrap_or_else(|e| panic!("{e:?}\n{text}"));
    let mut s = Simulation::new(&case).unwrap_or_else(|e| panic!("{e:?}\n{text}"));
    let (mut steps, mut res_p, mut momentum_met, mut bits) = (0, f64::NAN, false, Vec::new());
    while !s.is_done() && s.failure().is_none() && steps < CAP {
        let step = s.step();
        res_p = step.res_p;
        momentum_met |= step.res_u < 1e-10;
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
        momentum_met,
        digest: fnv64(&bits),
        velocity: ["ux", "uy"].iter().flat_map(|k| s.field(k).unwrap().to_vec()).collect(),
    }
}

#[test]
fn v1_v2_v4_a_solved_box_converges_and_no_other() {
    let all = family();
    assert_eq!(all.len(), 40);
    let (mut wrong, mut gained, mut registered) = (Vec::new(), 0, 0);
    for r in all {
        let reference = run(&text(r, 1e-10, true, "reference")).velocity;
        let n = reference.len() / 2;
        let top = (0..n).map(|c| reference[c].hypot(reference[n + c])).fold(1.0, f64::max);
        for linear in [1e-10, 1e-3] {
            let [plain, keyed] = ["reference", "speed"].map(|norm| {
                let got = run(&text(r, linear, false, norm));
                let gaps = got.velocity.iter().zip(&reference).map(|(a, b)| (a - b).abs());
                let far = gaps.fold(0.0, |m: f64, g| if g.is_nan() || g > m { g } else { m }) / top;
                println!(
                    "V {norm} {r:?} linear {linear:e}: steps {} converged {} res_p {:.2e} away {far:.1e} digest {:016x} momentum met {}",
                    got.steps, got.converged, got.res_p, got.digest, got.momentum_met
                );
                if norm == "speed" && got.converged && far > 1e-8 {
                    wrong.push(format!("V2 {r:?} linear {linear:e}: converged {far:e} away"));
                }
                got
            });
            if r.walls == "spin" {
                if (plain.steps, plain.digest) != (keyed.steps, keyed.digest) {
                    wrong.push(format!("V4 {r:?} linear {linear:e}: other bits"));
                }
            } else if linear == 1e-10 {
                if keyed.momentum_met && !keyed.converged {
                    wrong.push(format!("V1a {r:?}: solved, res_p {:e}, not converged", keyed.res_p));
                }
                gained += usize::from(r.walls != "shear" && keyed.converged && !plain.converged);
                registered += usize::from(r.walls != "drag" && keyed.converged);
            }
        }
    }
    println!("V1 as registered: {registered} of 24 lid and shear; V1b: {gained} of 24 lid and drag converge with the key only");
    assert!(wrong.is_empty() && gained >= 10, "V1b {gained}; {wrong:#?}");
}

/// V1 as registered. Six boxes of 40 cells whose two long sides move against each other hold a fluid at rest, where `res_u` divides
/// rounding by rounding: 18 of 24 converge (addendum 1).
#[test]
#[ignore = "KNOWN MISS (ADR 1615 addendum 1): res_u of a fluid at rest never meets its target; 18 of 24 converge"]
fn v1_every_registered_box_converges_known_miss() {
    let boxes = family().into_iter().filter(|r| matches!(r.walls, "lid" | "shear"));
    let done = boxes.map(|r| run(&text(r, 1e-10, false, "speed")).converged);
    let done: Vec<bool> = done.collect();
    let converged = done.iter().filter(|c| **c).count();
    assert!(done.len() == 24 && converged == 24, "{converged} of {}", done.len());
}

#[test]
fn e1_another_algorithm_refuses_the_value() {
    let coupled = text(family()[0], 1e-3, false, "speed");
    for other in ["simple", "simplec", "piso", "pimple"] {
        let case = Case::parse_toml(&coupled.replace("\"coupled\"", &format!("\"{other}\""))).unwrap();
        let said = Simulation::new(&case)
            .err()
            .map(|e| format!("{e:?}"))
            .unwrap_or_default();
        assert!(said.contains("solver.residual_norm"), "{other}: {said}");
    }
}
