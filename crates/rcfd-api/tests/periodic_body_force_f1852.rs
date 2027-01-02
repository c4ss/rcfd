// ADR 1908: the record of this file, the primary ADR of its tests.
//! F-1852 (ADR 1908): a force across joined (periodic) ends whose cells differ. With `solver.periodic_body_force = "pair_mean"`
//! both ends carry the same flow and the answer does not depend on the cell that holds the pressure (P1 to P10); a steady run
//! whose ends carry different flows says so (W1 to W4).

use rcfd_api::case::Case;
use rcfd_api::runctl::{drive, RunOptions};
use rcfd_api::sim::Simulation;
use serde_json::Value;
use std::path::{Path, PathBuf};

const KEY: &str = "solver.periodic_body_force";
const MEAN: &str = "periodic_body_force = \"pair_mean\"\n";
const FORCE: &str = "body_force = [0.06, 0.0, 0.0]\n";
const N: usize = 10;

fn sim(t: &str) -> Simulation {
    let c = Case::parse_toml(t).unwrap_or_else(|e| panic!("{e:?}\n{t}"));
    Simulation::new(&c).unwrap_or_else(|e| panic!("{e:?}\n{t}"))
}

fn ended(t: &str) -> Simulation {
    let mut s = sim(t);
    while !s.is_done() {
        s.step();
        assert!(s.failure().is_none(), "{:?}", s.failure());
    }
    s
}

/// 10 by 10 bricks, one deep, in 0.6 x 0.5 x 0.1. Their length grows by `growth` from one end to the other, and they lean along the
/// flow by `lean` degrees. Cell `i + 10 j`.
fn bricks(growth: f64, lean: f64) -> PathBuf {
    let step = |i: usize| growth.powf(i as f64 / (N - 1) as f64);
    let all: f64 = (0..N).map(step).sum();
    let id = |i: usize, j: usize, k: usize| 1 + i + (N + 1) * (j + (N + 1) * k);
    let mut nodes = String::new();
    for k in 0..2 {
        for j in 0..=N {
            for i in 0..=N {
                let part = if i == N {
                    1.0
                } else {
                    (0..i).map(step).sum::<f64>() / all
                };
                let y = 0.5 * j as f64 / N as f64;
                let x = 0.6 * part + y * lean.to_radians().tan();
                nodes += &format!("{} {x:?} {y:?} {:?}\n", id(i, j, k), 0.1 * k as f64);
            }
        }
    }
    let mut cells = Vec::new();
    for j in 0..N {
        cells.push((3, 1, vec![id(0, j, 0), id(0, j, 1), id(0, j + 1, 1), id(0, j + 1, 0)]));
        cells.push((3, 2, vec![id(N, j, 0), id(N, j + 1, 0), id(N, j + 1, 1), id(N, j, 1)]));
    }
    for i in 0..N {
        cells.push((3, 3, vec![id(i, 0, 0), id(i + 1, 0, 0), id(i + 1, 0, 1), id(i, 0, 1)]));
        cells.push((3, 4, vec![id(i, N, 0), id(i, N, 1), id(i + 1, N, 1), id(i + 1, N, 0)]));
    }
    let ring = |i: usize, j: usize, k: usize| [id(i, j, k), id(i + 1, j, k), id(i + 1, j + 1, k), id(i, j + 1, k)];
    for j in 0..N {
        for i in 0..N {
            cells.push((3, 5, ring(i, j, 0).to_vec()));
            cells.push((3, 5, ring(i, j, 1).to_vec()));
        }
    }
    for j in 0..N {
        for i in 0..N {
            cells.push((5, 6, [ring(i, j, 0), ring(i, j, 1)].concat()));
        }
    }
    let mut text = String::from("$MeshFormat\n2.2 0 8\n$EndMeshFormat\n$PhysicalNames\n6\n");
    for (i, name) in ["in", "out", "wall", "top", "sides", "fluid"].into_iter().enumerate() {
        text += &format!("{} {} \"{name}\"\n", if name == "fluid" { 3 } else { 2 }, i + 1);
    }
    text += &format!(
        "$EndPhysicalNames\n$Nodes\n{}\n{nodes}$EndNodes\n",
        2 * (N + 1) * (N + 1)
    );
    text += &format!("$Elements\n{}\n", cells.len());
    for (i, (shape, tag, v)) in cells.iter().enumerate() {
        let v: Vec<String> = v.iter().map(usize::to_string).collect();
        text += &format!("{} {shape} 2 {tag} {tag} {}\n", i + 1, v.join(" "));
    }
    text += "$EndElements\n";
    let file = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("f1852-{}-{growth}-{lean}.msh", std::process::id()));
    // the tests of this file share a process: write beside it, then rename
    let part = file.with_extension(format!("{:?}", std::thread::current().id()).replace(['(', ')'], ""));
    std::fs::write(&part, text).unwrap();
    std::fs::rename(&part, &file).unwrap();
    file
}

const JOINED: &str =
    "[mesh.periodic_pairs.x]\na = \"in\"\nb = \"out\"\ntype = \"translational\"\noffset = [0.6, 0.0, 0.0]\n";

/// Half a laminar channel on `mesh`, wall at 1, with a heat source.
fn channel(mesh: &Path, force: &str, tables: &str, solver: &str) -> String {
    format!(
        "[mesh]\nsource = \"file\"\nfile = '{}'\n{JOINED}\
         [physics]\nnu = 0.005\nrho = 1.0\ncp = 1.0\nconductivity = 0.007\n{force}\
         [initial]\nvelocity = [1.0, 0.0, 0.0]\ntemperature = 2.0\n\
         [energy]\nenabled = true\nbuoyancy = false\nrelax = 1.0\n\
         [zone_sources.heat]\ntarget = \"temperature\"\nkind = \"source\"\nzone = \"all\"\nvalue = 0.05\n\
         [boundaries.wall]\nvelocity = \"fixed\"\ntemperature = \"fixed\"\ntemperature_value = 1.0\n\
         [boundaries.top]\nvelocity = \"symmetry\"\n[boundaries.sides]\nvelocity = \"symmetry\"\n{tables}\
         [reports.q]\ntype = \"heat_flow\"\npatch = \"wall\"\n\
         [solver]\nconvection = \"linear_upwind\"\ntolerance_u = 1e-13\ntolerance_p = 1e-13\n{solver}",
        mesh.display()
    )
}

/// The heat put in: 0.05 K/s in 0.6 x 0.5 x 0.1.
const PUT_IN: f64 = 0.05 * 0.6 * 0.5 * 0.1;
const SIMPLEC: &str = "algorithm = \"simplec\"\nalpha_u = 0.8\nmax_iterations = 4000\n";
const SIMPLE: &str = "algorithm = \"simple\"\nalpha_u = 0.7\nalpha_p = 0.3\nmax_iterations = 6000\n";
/// The driver does not settle on this channel, with equal bricks neither (ADR 1908, results by hand): 300 iterations, and only the sums.
const BULK: &str = "bulk_velocity = 1.0\nbulk_direction = [1.0, 0.0, 0.0]\n";

/// The sum of the pair and the largest sum over a cell, both over the flow.
fn sums(s: &Simulation) -> (f64, f64) {
    let solver = s.simple_solver().unwrap();
    let (g, phi) = (&solver.geom, &solver.phi);
    let (own, nei) = (g.mesh.owner(), g.mesh.neighbour());
    let mut cell = vec![0.0; g.n_cells()];
    for f in 0..phi.len() {
        cell[own[f]] += phi[f];
        if f < g.n_internal {
            cell[nei[f]] -= phi[f];
        }
    }
    let pair = g.joined_flows(phi);
    assert_eq!(pair.len(), 1);
    let most = cell.iter().fold(0.0, |m: f64, x| m.max(x.abs()));
    (pair[0].net.abs() / pair[0].through, most / pair[0].through)
}

fn speeds(s: &Simulation) -> Vec<[f64; 3]> {
    s.simple_solver().unwrap().u.values.clone()
}

/// The largest difference of two velocity fields over the largest speed.
fn apart(a: &[[f64; 3]], b: &[[f64; 3]]) -> f64 {
    let size = |v: [f64; 3]| (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt();
    let most = a.iter().fold(0.0, |m: f64, v| m.max(size(*v)));
    let far = a
        .iter()
        .zip(b)
        .map(|(a, b)| size([a[0] - b[0], a[1] - b[1], a[2] - b[2]]));
    far.fold(0.0, f64::max) / most
}

fn heat(s: &Simulation) -> f64 {
    s.monitors.last("q").unwrap().abs() / PUT_IN
}

fn said(s: &Simulation) -> Option<Value> {
    assert!(s.is_done());
    let found = s.time_notices().into_iter().find(|n| n.key == "joined_flow");
    found.map(|n| {
        println!("{}", n.message);
        n.fields
    })
}

/// P1, P3, P4, and W2 with the key.
#[test]
fn p1_p3_p4_both_ends_carry_the_same_flow() {
    let mesh = bricks(4.0, 0.0);
    for (what, force, solver) in [
        ("simplec, body_force", FORCE, format!("{SIMPLEC}{MEAN}")),
        ("simple, body_force", FORCE, format!("{SIMPLE}{MEAN}")),
        (
            "simplec, bulk_velocity",
            "",
            format!("{}{BULK}{MEAN}", SIMPLEC.replace("4000", "300")),
        ),
        (
            "simple, bulk_velocity",
            "",
            format!("{}{BULK}{MEAN}", SIMPLE.replace("6000", "300")),
        ),
    ] {
        let s = ended(&channel(&mesh, force, "", &solver));
        let (pair, cell) = sums(&s);
        println!("P1 {what}: pair {pair:.2e}, cell {cell:.2e}, heat {:.9}", heat(&s));
        assert!(pair <= 1e-9 && cell <= 1e-9, "P1 {what}: {pair:e}, {cell:e}");
        assert_eq!(said(&s), None, "W2 {what}");
        if force.is_empty() {
            continue;
        }
        assert!((heat(&s) - 1.0).abs() <= 1e-6, "P3 {what}: {}", heat(&s));
        let u = speeds(&s);
        let first: Vec<[f64; 3]> = (0..u.len()).map(|c| u[c - c % N]).collect();
        let along = apart(&u, &first);
        println!("P4 {what}: {along:.2e}");
        assert!(along <= 1e-8, "P4 {what}: {along:e}");
    }
}

/// P2 and its control: the place of the pressure reference.
#[test]
fn p2_the_place_of_the_pressure_reference_does_not_matter() {
    let mesh = bricks(4.0, 0.0);
    for (key, mean) in [(MEAN, true), ("", false)] {
        let at = |cell: usize| {
            let solver = format!("{SIMPLEC}p_ref_cell = {cell}\n{key}");
            speeds(&ended(&channel(&mesh, FORCE, "", &solver)))
        };
        let first = at(0);
        let far: Vec<f64> = [5, 55, 99].into_iter().map(|c| apart(&first, &at(c))).collect();
        let most = far.iter().copied().fold(0.0, f64::max);
        println!("P2 pair_mean {mean}: {far:?}");
        if mean {
            assert!(most <= 1e-8, "P2: {most:e}");
        } else {
            assert!(most > 1e-2, "P2o: no case: {most:e}");
        }
    }
}

/// P5 and P5t: the source that always takes the mean, and the wall pressure treatment it also brings.
#[test]
fn p5_the_acceleration_source_gives_the_same_flow() {
    let mesh = bricks(4.0, 0.0);
    for (what, a) in [("along", [0.06, 0.0, 0.0]), ("also at the wall", [0.06, -0.03, 0.0])] {
        let force = format!("body_force = {a:?}\n");
        let source = format!("[sources.push]\ntype = \"acceleration\"\nzone = \"all\"\nacceleration = {a:?}\n");
        let key = speeds(&ended(&channel(&mesh, &force, "", &format!("{SIMPLEC}{MEAN}"))));
        let src = speeds(&ended(&channel(&mesh, "", &source, SIMPLEC)));
        let today = speeds(&ended(&channel(&mesh, &force, "", SIMPLEC)));
        let (far, old) = (apart(&key, &src), apart(&key, &today));
        println!(
            "P5 {what}: key to source {far:.2e}, key to today {old:.2e}, source to today {:.2e}",
            apart(&src, &today)
        );
        if what == "along" {
            assert!(far <= 1e-8, "P5: {far:e}");
            assert!(old > 1e-3, "P5: the key changes nothing: {old:e}");
        }
    }
}

/// P6 and P7: slanted bricks, and equal ones.
#[test]
fn p6_p7_slanted_and_equal_bricks() {
    let s = ended(&channel(&bricks(4.0, 40.0), FORCE, "", &format!("{SIMPLEC}{MEAN}")));
    let (pair, cell) = sums(&s);
    println!("P6: pair {pair:.2e}, cell {cell:.2e}");
    assert!(pair <= 1e-9 && cell <= 1e-9, "P6: {pair:e}, {cell:e}");
    let mesh = bricks(1.0, 0.0);
    let run = |key: &str| ended(&channel(&mesh, FORCE, "", &format!("{SIMPLEC}{key}")));
    let (owner, mean) = (run(""), run(MEAN));
    let far = apart(&speeds(&owner), &speeds(&mean));
    println!("P7: {far:.2e}");
    assert!(far <= 1e-9, "P7: {far:e}");
    assert_eq!(said(&owner), None, "W2 equal bricks");
}

/// P10: equal bricks, and a porous block that touches one end only, so that the two cells differ by their resistance.
#[test]
fn p10_w4_a_porous_block_at_one_end() {
    let block =
        "[sources.block]\ntype = \"porous\"\nzone = \"box\"\nbox_min = [0.0, 0.2, -1.0]\nbox_max = [0.3, 0.3, 1.0]\n\
                 model = \"darcy_forchheimer\"\npermeability = 5e-4\ninertial_resistance = 0.0\n";
    let mesh = bricks(1.0, 0.0);
    let run = |key: &str| ended(&channel(&mesh, FORCE, block, &format!("{SIMPLEC}{key}")));
    let (owner_run, mean_run) = (run(""), run(MEAN));
    let (owner, mean) = (sums(&owner_run), sums(&mean_run));
    println!("P10: owner {owner:?}, pair_mean {mean:?}");
    assert!(owner.0 > 1e-4, "P10: no case: {:e}", owner.0);
    assert!(mean.0 <= 1e-9 && mean.1 <= 1e-9, "P10: {mean:?}");
    let told = said(&owner_run).expect("W4: equal bricks, and nothing said");
    assert!(told["gap"].as_f64().unwrap() > 1e-3, "W4: {told}");
    let text = told["message"].as_str().unwrap();
    assert!(text.contains("porous") && text.contains(KEY), "W4: {text}");
    assert_eq!(said(&mean_run), None, "W4 with the key");
}

/// P8: the default written is the default left out, in every bit, in the hash and in the text.
#[test]
fn p8_the_default_keeps_every_bit() {
    for growth in [4.0, 1.0] {
        let mesh = bricks(growth, 0.0);
        let of = |key: &str| {
            let solver = SIMPLEC.replace("4000", "60");
            let t = channel(&mesh, FORCE, "", &format!("{solver}{key}"));
            let c = Case::parse_toml(&t).unwrap();
            let s = ended(&t);
            let f = s.simple_solver().unwrap();
            let bits: Vec<u64> = (f.u.values.iter().flatten().chain(&f.p.values).chain(&f.phi))
                .map(|x| x.to_bits())
                .collect();
            (bits, c.tree.content_hash(), c.to_toml())
        };
        let (left_out, written, mean) = (of(""), of("periodic_body_force = \"owner\"\n"), of(MEAN));
        assert!(left_out == written, "P8 {growth}");
        assert!(mean.1 != left_out.1 && mean.2.contains("pair_mean"));
    }
}

/// The message at the key.
fn refusal(t: &str) -> Option<String> {
    let d = match Case::parse_toml(t) {
        Ok(c) => match Simulation::new(&c) {
            Ok(_) => return None,
            Err(d) => d,
        },
        Err(d) => d,
    };
    d.into_iter().find(|x| x.path == KEY).map(|x| x.message)
}

/// P9.
#[test]
fn p9_what_is_refused_at_the_key() {
    let mesh = bricks(4.0, 0.0);
    let with = |solver: &str, tables: &str| channel(&mesh, FORCE, tables, &format!("{solver}{MEAN}"));
    let apart = with(SIMPLEC, "").replace(JOINED, "");
    for (what, t) in [
        ("piso", with("algorithm = \"piso\"\n", "")),
        ("gas", with(SIMPLEC, "[fluid]\ndensity = \"ideal_gas\"\n")),
        ("two phases", with(SIMPLEC, "[multiphase]\nenabled = true\n")),
        ("frozen flow", with(&format!("{SIMPLEC}frozen_flow = true\n"), "")),
        ("overset", with(SIMPLEC, "[mesh.overset]\n")),
        (
            "no pair",
            format!("{apart}\n[boundaries.in]\nvelocity = \"symmetry\"\n[boundaries.out]\nvelocity = \"symmetry\"\n"),
        ),
    ] {
        println!(
            "P9 {what}: {}",
            refusal(&t).unwrap_or_else(|| panic!("{what}: nothing at {KEY}"))
        );
    }
    assert_eq!(refusal(&with(SIMPLEC, "")), None);
    assert_eq!(refusal(&with(SIMPLE, "")), None);
}

/// W1: the event, the reason and the fields of a run whose ends carry different flows.
#[test]
fn w1_a_run_with_different_flows_says_so_once() {
    let t = channel(&bricks(4.0, 0.0), FORCE, "", &format!("{SIMPLEC}p_ref_cell = 55\n"));
    let run = std::sync::Mutex::new(sim(&t));
    let mut events: Vec<Value> = Vec::new();
    let out = drive(&run, &RunOptions::default(), &|| false, &mut |e| events.push(e.clone()));
    let mine: Vec<&Value> = events
        .iter()
        .filter(|e| e["event"] == "warning" && e["kind"] == "joined_flow")
        .collect();
    assert_eq!(mine.len(), 1, "{events:#?}");
    println!("{}", mine[0]["message"]);
    for part in ["in and out", "cell 55", "solver.p_ref_cell", KEY, "pair_mean"] {
        assert!(out.reason.contains(part), "'{part}' is not in: {}", out.reason);
    }
    let end = &events.last().unwrap()["joined_flow"];
    assert!(end["gap"].as_f64().unwrap() > 1e-3, "{end}");
    assert_eq!(end["p_ref_cell"], 55);
}

/// W2 and W3: a fluid at rest, and a mesh where a side fixes the pressure.
#[test]
fn w2_w3_rest_and_an_opening() {
    let mesh = bricks(4.0, 0.0);
    let still = channel(&mesh, "", "", &SIMPLEC.replace("4000", "50"))
        .replace("velocity = [1.0, 0.0, 0.0]", "velocity = [0.0, 0.0, 0.0]");
    assert_eq!(said(&ended(&still)), None, "W2 at rest");
    // the top opens: the force still drives the flow through the ends
    let open = channel(&mesh, FORCE, "", SIMPLEC).replace(
        "[boundaries.top]\nvelocity = \"symmetry\"\n",
        "[boundaries.top]\nvelocity = \"zero_gradient\"\npressure = \"fixed\"\ntemperature = \"zero_gradient\"\n",
    );
    let s = ended(&open);
    let n = said(&s).expect("W3: no case");
    assert!(n["p_ref_cell"].is_null(), "{n}");
    assert!(!n["message"].as_str().unwrap().contains("p_ref_cell"), "{n}");
}
