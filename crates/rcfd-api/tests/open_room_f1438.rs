// ADR 1570: the record of this file, the primary ADR of its tests.
//! F-1438 (ADR 1570): why the steady room around a fan that stands free diverges. In the suite: the recorder that says where and
//! when a run leaves its range, and the rule that says whether a run grows. The flow runs are one ignored test, `run_open_room`,
//! chosen by the environment: `F1438_RUN` (`room1`, `room2` for the room on a mesh coarser by that factor, `box`, `box20` with its cells a side, `boxstatic`,
//! with changes after `+`, see [`change`]), `F1438_CASE` (the case of the room, JSON), `F1438_START` (restart file, may be
//! missing), `F1438_OUT` (folder), `F1438_MOST` (iterations),
//! `F1438_WHOLE` (a growing run goes on until it breaks).

use rcfd_api::case::Case;
use rcfd_api::pressure_mode::Judge;
use rcfd_api::sim::Simulation;
use rcfd_fv::FvGeometry;
use rcfd_io::native_mesh::{write_file, NativeMesh};
use rcfd_mesh::fan_design::ComputerFan;
use rcfd_mesh::subset::remove_cells;
use rcfd_mesh::{gen, Mesh};
use rcfd_post::remap::RemapMethod;
use serde_json::{json, Value};
use std::fmt::Write as _;
use std::path::{Path, PathBuf};
use std::time::Instant;

const RHO: f64 = 1.2;
/// A run whose fastest air is faster [m/s] has diverged, after the first 100 iterations.
const FASTEST: f64 = 180.0;
/// Iterations that give the range of a cell, and what its pressure [Pa] and its speed [m/s] may leave it by, beside its own width.
const RANGE: (usize, usize) = (1001, 2000);
const EXTRA: [f64; 2] = [0.02, 0.001];
/// The start of a run, which the rule leaves out.
const SETTLE: usize = 800;

// ---------------------------------------------------------------- the recorder

/// The range of a value in every cell, and the cells that left it first.
struct Range {
    extra: f64,
    low: Vec<f64>,
    high: Vec<f64>,
    /// Iteration, cell and excess: one row for each of the first 20 iterations at which a cell not named before was farthest out.
    left: Vec<(usize, usize, f64)>,
}

impl Range {
    fn new(n: usize, extra: f64) -> Self {
        Range {
            extra,
            low: vec![f64::INFINITY; n],
            high: vec![f64::NEG_INFINITY; n],
            left: vec![],
        }
    }

    fn push(&mut self, iteration: usize, x: impl Iterator<Item = f64>) {
        if iteration < RANGE.0 {
            return;
        }
        if iteration <= RANGE.1 {
            for ((x, low), high) in x.zip(&mut self.low).zip(&mut self.high) {
                (*low, *high) = (low.min(x), high.max(x));
            }
            return;
        }
        let mut top = (0.0, 0);
        for (c, x) in x.enumerate() {
            let margin = self.high[c] - self.low[c] + self.extra;
            let out = (x - self.high[c]).max(self.low[c] - x) - margin;
            if out > top.0 && !self.left.iter().any(|l| l.1 == c) {
                top = (out, c);
            }
        }
        if top.0 > 0.0 && self.left.len() < 20 {
            self.left.push((iteration, top.1, top.0));
        }
    }
}

/// What swings from one iteration to the next in one iteration: its root mean square, the largest one and its cell.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
struct Swing {
    rms: f64,
    top: f64,
    cell: usize,
}

fn swing_of(values: impl Iterator<Item = f64>) -> Swing {
    let (mut s, mut n) = (Swing::default(), 0usize);
    for (c, v) in values.enumerate() {
        s.rms += v * v;
        n += 1;
        if v > s.top {
            (s.top, s.cell) = (v, c);
        }
    }
    s.rms = (s.rms / n as f64).sqrt();
    s
}

/// The pressure [Pa] and velocity [m/s] of the last two iterations, and the ranges.
struct Recorder {
    last: Vec<(Vec<f64>, Vec<[f64; 3]>)>,
    pressure: Range,
    speed: Range,
    judge: Judge,
    /// Iteration at which the watch of ADR 1421 was met, its growth and the iteration that counts from.
    met: Option<(usize, f64, usize)>,
    swings: Vec<f64>,
}

impl Recorder {
    fn new(n: usize) -> Self {
        Recorder {
            last: vec![],
            pressure: Range::new(n, EXTRA[0]),
            speed: Range::new(n, EXTRA[1]),
            judge: Judge::default(),
            met: None,
            swings: vec![],
        }
    }

    /// The swing of a cell: `(p, |u|)`.
    fn swing(&self, c: usize, p: &[f64], u: &[[f64; 3]]) -> (f64, f64) {
        let [(p1, u1), (p2, u2)] = [&self.last[0], &self.last[1]];
        let v = [0, 1, 2].map(|k| u[c][k] - 2.0 * u1[c][k] + u2[c][k]);
        (
            0.25 * (p[c] - 2.0 * p1[c] + p2[c]).abs(),
            0.25 * v[0].hypot(v[1]).hypot(v[2]),
        )
    }

    /// Takes one iteration; swings of pressure and velocity, and the product of ADR 1421.
    fn push(&mut self, iteration: usize, p: &[f64], u: &[[f64; 3]]) -> [Swing; 2] {
        self.pressure.push(iteration, p.iter().copied());
        self.speed
            .push(iteration, u.iter().map(|v| v[0].hypot(v[1]).hypot(v[2])));
        let mut both = [Swing::default(); 2];
        if self.last.len() == 2 {
            let n = p.len();
            both = [
                swing_of((0..n).map(|c| self.swing(c, p, u).0)),
                swing_of((0..n).map(|c| self.swing(c, p, u).1)),
            ];
            if iteration > SETTLE && self.met.is_none() {
                let (mut dd, mut ee, mut de) = (0.0, 0.0, 0.0);
                for ((x, a), b) in p.iter().zip(&self.last[0].0).zip(&self.last[1].0) {
                    let (d, e) = (x - a, a - b);
                    (dd, ee, de) = (dd + d * d, ee + e * e, de + d * e);
                }
                let product = de / (dd * ee).sqrt().max(1e-300);
                self.met = self
                    .judge
                    .push(iteration, product, both[0].rms)
                    .map(|(growth, since)| (iteration, growth, since));
            }
        }
        self.swings.push(both[0].rms);
        self.last.insert(0, (p.to_vec(), u.to_vec()));
        self.last.truncate(2);
        both
    }
}

fn mean(x: &[f64]) -> f64 {
    x.iter().sum::<f64>() / x.len() as f64
}

/// The rule of ADR 1570, from the swings of all iterations, whether the run was stopped, and whether the watch of ADR 1421 was met.
fn verdict(swings: &[f64], stopped: bool, met: bool) -> &'static str {
    let n = swings.len();
    if stopped || met {
        return "grows";
    }
    if n < SETTLE + 400 {
        return "too short";
    }
    let end = mean(&swings[n - 200..]);
    if end >= 10.0 * mean(&swings[SETTLE..SETTLE + 200]) {
        "grows"
    } else if end <= 0.1 * mean(&swings[..200]) {
        "holds"
    } else {
        "holds, not quiet"
    }
}

/// The patch of the boundary face nearest to a cell, and its distance [m].
fn nearest(g: &FvGeometry, cell: usize) -> (String, f64) {
    let (x, fc) = (g.mesh.cell_centres()[cell], g.mesh.face_centres());
    let d = |f: usize| (fc[f][0] - x[0]).hypot(fc[f][1] - x[1]).hypot(fc[f][2] - x[2]);
    let f = (g.n_internal..g.mesh.n_faces())
        .filter(|f| !g.empty[*f] && !g.coupled_face[*f - g.n_internal])
        .min_by(|a, b| d(*a).total_cmp(&d(*b)))
        .unwrap();
    (g.mesh.patch_of_face(f).unwrap().name.clone(), d(f))
}

fn place(g: &FvGeometry, cell: usize) -> Value {
    let x = g.mesh.cell_centres()[cell];
    let (patch, distance) = nearest(g, cell);
    json!({"cell": cell, "r": x[0].hypot(x[1]), "x": x, "patch": patch, "distance": distance})
}

// ---------------------------------------------------------------- the cases

/// Height of the room behind the fan, depth of the body, length before the fan, cell length and radii of the room of ADR 1548 [m].
const BEHIND: f64 = 0.2;
const DEPTH: f64 = 0.025;
const LENGTH: f64 = 0.5;
const DZ: f64 = 0.0025;
const EDGE: f64 = 0.0599;

/// The room of ADR 1548 with `coarser` times fewer cells over the radius and along the axis.
fn room_mesh(coarser: usize) -> Mesh {
    let dz = DZ * coarser as f64;
    let (nz, length) = (((LENGTH + BEHIND) / dz).round() as usize, LENGTH + BEHIND);
    let grading = gen::Grading::Expansion(8.0);
    let whole = gen::annulus_3d_sector(2, 160 / coarser, nz, 1e-3, 0.3, length, 10f64.to_radians(), grading).unwrap();
    let c = whole.cell_centres();
    let pick = |from: f64, to: f64| -> Vec<usize> {
        (0..whole.n_cells())
            .filter(|i| c[*i][0].hypot(c[*i][1]) < EDGE && c[*i][2] > from && c[*i][2] < to)
            .collect()
    };
    let exit = pick(BEHIND - dz, BEHIND);
    let intake = pick(BEHIND - DEPTH, BEHIND - DEPTH + dz);
    let rest = pick(BEHIND - DEPTH, BEHIND);
    remove_cells(&whole, &[("exit", &exit), ("intake", &intake), ("body", &rest)]).unwrap()
}

/// A plane box of 1 m with a jet and an equal suction of 1 m/s in one wall and three open sides, laminar.
fn open_box(kind: &str, n: usize) -> Value {
    let u = "if(y > 0.3 [m] && y < 0.4 [m], 1 [m/s], if(y > 0.6 [m] && y < 0.7 [m], -1 [m/s], 0 [m/s]))";
    json!({
        "title": "a box with three open sides, a jet and a suction (F-1438, not validated)",
        "mesh": {"source": "generator", "generator": "box_2d", "nx": n, "ny": n, "lx": 1.0, "ly": 1.0},
        "physics": {"nu": 1e-3, "rho": RHO},
        "boundaries": {
            "xmin": {"velocity": "fixed", "velocity_expression_x": u},
            "xmax": {"bc_kind": kind}, "ymin": {"bc_kind": kind}, "ymax": {"bc_kind": kind}
        },
        "solver": {
            "algorithm": "simplec", "convection": "upwind", "max_iterations": 100_000, "tolerance_u": 1e-9, "tolerance_p": 1e-9
        }
    })
}

/// One change of a case: a patch that becomes a plain fixed pressure, or a key of the solver.
fn change(case: &mut Value, what: &str) {
    if what == "thin" {
        case["physics"]["nu"] = json!(1e-4);
        return;
    }
    let solver = match what {
        "comp" => json!({"simplec_boundary_compensation": true}),
        "flux" => json!({"velocity_correction": "face_flux"}),
        "simple" => json!({"algorithm": "simple", "alpha_u": 0.7, "alpha_p": 0.3}),
        patch => {
            assert!(
                case["boundaries"][patch]["bc_kind"].is_string(),
                "unknown change {patch}"
            );
            case["boundaries"][patch] =
                json!({"velocity": "zero_gradient", "pressure": "fixed", "pressure_value": 0.0});
            return;
        }
    };
    for (k, v) in solver.as_object().unwrap() {
        case["solver"][k] = v.clone();
    }
}

/// The case of a run of ADR 1570; a mesh goes to a file in `out`.
fn case_of(run: &str, room: Option<&Path>, out: &Path) -> Value {
    let mut parts = run.split('+');
    let mut case = match parts.next().unwrap() {
        "boxstatic" => open_box("pressure_outlet", 40),
        name if name.starts_with("box") => open_box("opening", name[3..].parse().unwrap_or(40)),
        name => {
            let coarser: usize = name.strip_prefix("room").unwrap().parse().unwrap();
            let file = out.join(format!("{run}.rcfdmesh"));
            let native = NativeMesh {
                mesh: Some(room_mesh(coarser)),
                ..Default::default()
            };
            write_file(&file, &native).unwrap();
            let mut c: Value =
                serde_json::from_str(&std::fs::read_to_string(room.expect("F1438_CASE")).unwrap()).unwrap();
            c["mesh"]["file"] = json!(file.to_str().unwrap().replace('\\', "/"));
            c
        }
    };
    parts.for_each(|p| change(&mut case, p));
    case
}

fn build(c: &Value) -> Simulation {
    Simulation::new(&Case::from_json(c).unwrap_or_else(|e| panic!("{e:?}"))).unwrap_or_else(|e| panic!("{e:?}"))
}

// ---------------------------------------------------------------- a run

/// Mean pressure [Pa] of a patch, over the area.
fn patch_mean(sim: &Simulation, patch: &str) -> f64 {
    let (g, p) = (&sim.geom, sim.pressure().boundary_values(&sim.geom));
    let areas = g.mesh.face_area_vectors();
    let (mut sum, mut area) = (0.0, 0.0);
    for f in g.mesh.patch(patch).unwrap().faces() {
        let a = areas[f][0].hypot(areas[f][1]).hypot(areas[f][2]);
        (sum, area) = (sum + a * RHO * p[f - g.n_internal], area + a);
    }
    sum / area
}

/// Mean pressure [Pa] over the jet's part of the fan's exit plane, as in ADR 1548.
fn jet_mean(sim: &Simulation) -> f64 {
    let fan = ComputerFan::rom_reference();
    let (a, b) = (fan.r_hub, fan.r_tip + fan.tip_gap);
    let (g, p) = (&sim.geom, sim.pressure().boundary_values(&sim.geom));
    let (mut sum, mut area) = (0.0, 0.0);
    for f in g.mesh.patch("exit").unwrap().faces() {
        // the side of the body carries the patch too
        let n = g.mesh.face_area_vectors()[f];
        if n[2].abs() < 0.5 * n[0].hypot(n[1]).hypot(n[2]) {
            continue;
        }
        let r = g
            .mesh
            .face_points(f)
            .iter()
            .map(|v| g.mesh.points()[*v])
            .map(|x| x[0].hypot(x[1]));
        let (low, high) = r.fold((f64::INFINITY, 0.0f64), |(l, h), r| (l.min(r), h.max(r)));
        let part = (high.min(b).powi(2) - low.max(a).powi(2)).max(0.0);
        (sum, area) = (sum + part * RHO * p[f - g.n_internal], area + part);
    }
    sum / area
}

/// Makes a run and writes its series, its record and the swings of all cells when it left its range.
fn run(name: &str, case: &Value, start: Option<&Path>, out: &Path, most: usize) -> Value {
    let mut sim = build(case);
    if let Some(p) = start {
        sim.restart_from(p, RemapMethod::Gradient, None).unwrap();
    }
    let g = sim.geom.clone();
    let boundaries = case["boundaries"].as_object().unwrap();
    let open: Vec<String> = boundaries
        .iter()
        .filter(|b| b.1["bc_kind"].is_string() || b.1["pressure"] == "fixed")
        .map(|b| b.0.clone())
        .collect();
    let source = if boundaries.contains_key("exit") {
        "exit"
    } else {
        "xmin"
    };
    println!("RUN {name}: {} cells, open {open:?}, from {start:?}", g.n_cells());
    let mut rec = Recorder::new(g.n_cells());
    let mut csv =
        format!("iteration,res_u,res_p,continuity,p_{source},max_speed,swing_p,top_p,cell_p,swing_u,top_u,cell_u");
    for p in &open {
        let _ = write!(csv, ",in_{p},out_{p},changed_{p},p_{p},top_{p},face_{p}");
    }
    csv.push('\n');
    let mut inward: Vec<Vec<bool>> = vec![vec![]; open.len()];
    let mut at_faces: Vec<Vec<f64>> = vec![];
    let (t0, mut stop, mut limit, mut after) = (Instant::now(), None, most, None);
    let (mut maps, mut converged) = (0, false);
    for i in 1..=most {
        let st = sim.step();
        let p: Vec<f64> = sim.pressure().values.iter().map(|p| RHO * p).collect();
        let u = sim.velocity().values.to_vec();
        let speed = u.iter().map(|v| v[0].hypot(v[1]).hypot(v[2])).fold(0.0, f64::max);
        let [sp, su] = rec.push(i, &p, &u);
        let _ = write!(
            csv,
            "{i},{:e},{:e},{:e},{:e},{speed:e},{:e},{:e},{},{:e},{:e},{}",
            st.res_u,
            st.res_p,
            st.continuity,
            if source == "exit" {
                jet_mean(&sim)
            } else {
                patch_mean(&sim, source)
            },
            sp.rms,
            sp.top,
            sp.cell,
            su.rms,
            su.top,
            su.cell
        );
        let now = sim.pressure().boundary_values(&g);
        let flux = sim.flux();
        for (k, name) in open.iter().enumerate() {
            let faces: Vec<usize> = g.mesh.patch(name).unwrap().faces().collect();
            let q = |sign: f64| faces.iter().map(|f| (sign * flux[*f]).max(0.0)).sum::<f64>();
            let new: Vec<bool> = faces.iter().map(|f| flux[*f] < 0.0).collect();
            let changed = new.iter().zip(&inward[k]).filter(|(a, b)| a != b).count();
            inward[k] = new;
            let s = if at_faces.len() == 2 {
                swing_of(faces.iter().map(|f| {
                    let b = f - g.n_internal;
                    0.25 * RHO * (now[b] - 2.0 * at_faces[0][b] + at_faces[1][b]).abs()
                }))
            } else {
                Swing::default()
            };
            let _ = write!(
                csv,
                ",{:e},{:e},{changed},{:e},{:e},{}",
                q(-1.0),
                q(1.0),
                patch_mean(&sim, name),
                s.top,
                faces[s.cell]
            );
        }
        csv.push('\n');
        at_faces.insert(0, now);
        at_faces.truncate(2);
        if maps < rec.pressure.left.len().min(1) + usize::from(rec.met.is_some()) {
            maps += 1;
            // the last swing needs the iteration before the one that was just taken
            let mut map = String::from("cell,r,z,p,ux,uy,uz\n");
            for (c, x) in g.mesh.cell_centres().iter().enumerate() {
                let _ = writeln!(
                    map,
                    "{c},{:.5},{:.5},{:.5e},{:.4e},{:.4e},{:.4e}",
                    x[0].hypot(x[1]),
                    x[2],
                    p[c] - rec.last[1].0[c],
                    u[c][0] - rec.last[1].1[c][0],
                    u[c][1] - rec.last[1].1[c][1],
                    u[c][2] - rec.last[1].1[c][2]
                );
            }
            std::fs::write(out.join(format!("{name}-change-at-{i}.csv")), map).unwrap();
        }
        if i % 500 == 0 {
            println!(
                "{name} {i:5}: swing p {:.2e} u {:.2e}, u {:.1e} p {:.1e}, speed {speed:.2} | {:.0} s",
                sp.rms,
                su.rms,
                st.res_u,
                st.res_p,
                t0.elapsed().as_secs_f64()
            );
        }
        let guard = sim.steady_divergence_message();
        let finite = p.iter().chain([&st.res_u, &st.res_p, &speed]).all(|x| x.is_finite());
        if guard.is_some() || !finite || (speed > FASTEST && i > 100) || sim.failure().is_some() {
            stop = Some(guard.unwrap_or_else(|| format!("stopped by the rule, speed {speed:.1}")));
            break;
        }
        if after.is_none() && rec.met.is_some() && sp.rms > 5.0 && std::env::var("F1438_WHOLE").is_err() {
            after = Some(i);
            limit = limit.min(i + 200);
        }
        converged = st.done;
        if i >= limit || converged {
            break;
        }
    }
    std::fs::write(out.join(format!("{name}.csv")), &csv).unwrap();
    let left = |r: &Range| -> Vec<Value> {
        r.left
            .iter()
            .map(|(i, c, e)| json!({"iteration": i, "excess": e, "at": place(&g, *c)}))
            .collect()
    };
    let n = rec.swings.len();
    let done = json!({
        "run": name, "cells": g.n_cells(), "iterations": n, "seconds": t0.elapsed().as_secs_f64(),
        "verdict": verdict(&rec.swings, stop.is_some(), rec.met.is_some()), "converged": converged, "stop": stop, "watch": rec.met,
        "swing_start": mean(&rec.swings[..n.min(200)]), "swing_801": rec.swings.get(SETTLE..SETTLE + 200).map(mean),
        "swing_end": mean(&rec.swings[n.saturating_sub(200)..]), "largest_non_orthogonality": rcfd_mesh::quality::check_mesh(&g.mesh).max_non_orthogonality,
        "notice": sim.pressure_mode().map(|m| m.message()), "pressure_left": left(&rec.pressure), "speed_left": left(&rec.speed)
    });
    std::fs::write(
        out.join(format!("{name}.json")),
        serde_json::to_string_pretty(&done).unwrap(),
    )
    .unwrap();
    println!("RESULT {done}");
    done
}

// ---------------------------------------------------------------- tests

/// Fields of 50 cells: every cell swings by `a` Pa and wanders by 0.05 Pa; cell 7 grows by 1 % an iteration after `from`.
fn made_up(iterations: usize, from: usize) -> Recorder {
    let mut rec = Recorder::new(50);
    for i in 1..=iterations {
        let sign = if i % 2 == 0 { 1.0 } else { -1.0 };
        let p: Vec<f64> = (0..50)
            .map(|c| {
                let grown = if c == 7 {
                    1.01f64.powi(i.saturating_sub(from) as i32)
                } else {
                    1.0
                };
                c as f64 + 0.05 * (i as f64 / 300.0).sin() + 0.1 * sign * grown
            })
            .collect();
        let u = vec![[1.0, 0.0, 1e-4 * sign]; 50];
        let [sp, _] = rec.push(i, &p, &u);
        if i > from + 20 {
            assert_eq!(sp.cell, 7);
        }
    }
    rec
}

#[test]
fn k1_the_recorder_finds_where_and_when_a_run_leaves_its_range() {
    let quiet = made_up(3000, 5000);
    assert!(quiet.pressure.left.is_empty() && quiet.speed.left.is_empty() && quiet.met.is_none());
    assert!((quiet.swings[1500] - 0.1).abs() < 1e-4);
    // the range of cell 7 is about 0.3 Pa wide with the slow part, so 0.32 Pa more swing is out: 1.01^n = 4.2, n = 145
    let grows = made_up(2750, 2200);
    let (i, cell, _) = grows.pressure.left[0];
    println!("K1 left at {i}, cell {cell}");
    assert_eq!(cell, 7);
    assert!((2320..2380).contains(&i), "{i}");
    assert!(grows.speed.left.is_empty());
    assert!(grows.met.is_some());
}

#[test]
fn k1_the_rule_that_says_whether_a_run_grows() {
    let run = |f: &dyn Fn(f64) -> f64| (0..3000).map(|i| f(f64::from(i))).collect::<Vec<_>>();
    let dies = run(&|i| 1e-5 + 0.99f64.powf(i));
    assert_eq!(verdict(&dies, false, false), "holds");
    assert_eq!(verdict(&run(&|_| 0.1), false, false), "holds, not quiet");
    assert_eq!(verdict(&run(&|i| 1.002f64.powf(i)), false, false), "grows");
    assert_eq!(verdict(&dies, true, false), "grows");
    assert_eq!(verdict(&dies, false, true), "grows");
    assert_eq!(verdict(&dies[..1000], false, false), "too short");
}

#[test]
fn k1_every_run_is_a_valid_case() {
    let out = std::env::temp_dir().join(format!("rcfd-f1438-{}", std::process::id()));
    std::fs::create_dir_all(&out).unwrap();
    let most = 3;
    for name in ["box", "boxstatic", "box+xmax", "box+comp", "box+flux", "box+simple"] {
        let done = run(name, &case_of(name, None, &out), None, &out, most);
        assert_eq!(done["iterations"], most);
        assert_eq!(done["verdict"], "too short");
    }
    std::fs::remove_dir_all(&out).unwrap();
}

/// The small case of the divergence: 400 cells, less than a second.
#[test]
fn s1_an_open_box_diverges_and_comes_to_rest_with_the_flux_correction_at_its_openings() {
    let out = std::env::temp_dir().join(format!("rcfd-f1438-s1-{}", std::process::id()));
    std::fs::create_dir_all(&out).unwrap();
    let of = |name: &str| run(name, &case_of(name, None, &out), None, &out, 3000);
    let plain = of("box20");
    assert_eq!(plain["verdict"], "grows");
    assert!(plain["iterations"].as_u64().unwrap() < 300);
    let compensated = of("box20+comp");
    assert_eq!(
        (&compensated["converged"], &compensated["stop"]),
        (&json!(true), &Value::Null)
    );
    std::fs::remove_dir_all(&out).unwrap();
}

#[test]
#[ignore = "the flow runs of ADR 1570, chosen by the environment"]
fn run_open_room() {
    let env = |k: &str| std::env::var(k).ok().filter(|v| !v.is_empty());
    let out = PathBuf::from(env("F1438_OUT").expect("F1438_OUT"));
    std::fs::create_dir_all(&out).unwrap();
    let name = env("F1438_RUN").expect("F1438_RUN");
    let case = case_of(&name, env("F1438_CASE").map(PathBuf::from).as_deref(), &out);
    let most = env("F1438_MOST").map_or(6000, |v| v.parse().unwrap());
    run(
        &name,
        &case,
        env("F1438_START").map(PathBuf::from).as_deref(),
        &out,
        most,
    );
}
