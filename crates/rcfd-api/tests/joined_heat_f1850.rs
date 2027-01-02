// ADR 1906: the record of this file, the primary ADR of its tests.
//! F-1850 (ADR 1906), request 1: a steady run on joined ends whose heat does not add up says so at its end, and which part is
//! missing: heat still on its way, or flows of the two ends that differ. Rows W1, W2, W4 to W8; W3 is in `joined_heat.rs`.

use rcfd_api::case::Case;
use rcfd_api::sim::Simulation;
use serde_json::Value;
use std::path::PathBuf;

const SOURCE: f64 = 0.05;
const HEAT: &str = "[zone_sources.heat]\nvalue = 0.05\n";

fn sim(t: &str) -> Simulation {
    let c = Case::parse_toml(t).unwrap_or_else(|e| panic!("{e:?}\n{t}"));
    Simulation::new(&c).unwrap_or_else(|e| panic!("{e:?}\n{t}"))
}

fn to_the_end(s: &mut Simulation) {
    while !s.is_done() {
        s.step();
        assert!(s.failure().is_none(), "{:?}", s.failure());
    }
}

/// The notice of an ended run.
fn said(s: &Simulation) -> Option<Value> {
    assert!(s.is_done());
    let found = s.time_notices().into_iter().find(|n| n.key == "joined_heat");
    found.map(|n| {
        println!("{}", n.message);
        n.fields
    })
}

fn last(s: &Simulation, name: &str) -> f64 {
    s.monitors.last(name).unwrap()
}

/// A laminar channel of bricks between a wall at 1 and, above, `top`; the ends are joined or an inlet and an outlet.
fn channel(joined: bool, conductivity: f64, top: &str, more: &str, solver: &str) -> String {
    let ends = if joined {
        ""
    } else {
        "[boundaries.xmin]\nvelocity = \"fixed\"\nvelocity_value = [1.0, 0.0, 0.0]\ntemperature = \"fixed\"\ntemperature_value = 1.0\n\
         [boundaries.xmax]\nvelocity = \"zero_gradient\"\npressure = \"fixed\"\n"
    };
    let force = if joined { "body_force = [0.06, 0.0, 0.0]\n" } else { "" };
    format!(
        "[mesh]\ngenerator = \"box_2d\"\nnx = 4\nny = 16\nlx = 0.25\nly = 0.5\nperiodic_x = {joined}\n\
         [physics]\nnu = 0.005\nrho = 1.0\ncp = 1.0\nconductivity = {conductivity:?}\n{force}\
         [energy]\nenabled = true\nbuoyancy = false\nrelax = 1.0\n\
         [initial]\nvelocity = [1.0, 0.0, 0.0]\ntemperature = 1.0\n{ends}\
         [boundaries.ymin]\nvelocity = \"fixed\"\ntemperature = \"fixed\"\ntemperature_value = 1.0\n\
         [boundaries.ymax]\n{top}{more}\
         [reports.q]\ntype = \"heat_flow\"\npatch = \"ymin\"\n\
         [solver]\nconvection = \"linear_upwind\"\n{solver}"
    )
}

const MIRROR: &str = "velocity = \"symmetry\"\n";

fn steady(tolerance: f64) -> String {
    format!("algorithm = \"simplec\"\nalpha_u = 0.8\nmax_iterations = 20000\ntolerance_u = {tolerance:?}\ntolerance_p = {tolerance:?}\n")
}

/// The heat of the source in the channel, whose depth is the width of one cell.
const PUT_IN: f64 = SOURCE * 0.25 * 0.5 * (0.25 / 4.0);

/// A block that slows the flow, so that no part of it is zero and the run can stop by its residuals.
const BLOCK: &str =
    "[sources.block]\ntype = \"porous\"\nzone = \"box\"\nbox_min = [0.07, 0.2, -1.0]\nbox_max = [0.18, 0.3, 1.0]\n\
                     model = \"darcy_forchheimer\"\npermeability = 5e-4\ninertial_resistance = 0.0\n";

/// W1 and W5: a run that stops as converged with much of its heat still on its way says so; asking changes nothing.
#[test]
fn w1_w5_a_converged_run_that_lacks_heat_says_so() {
    let t = channel(true, 1e-5, MIRROR, &format!("{HEAT}{BLOCK}"), &steady(1e-4));
    let (mut s, mut asked) = (sim(&t), sim(&t));
    to_the_end(&mut s);
    while !asked.is_done() {
        asked.step();
        assert_eq!(
            asked.time_notices().iter().any(|n| n.key == "joined_heat"),
            asked.is_done()
        );
    }
    assert!(s.is_converged(), "the run has to stop by its residuals");
    let q = last(&s, "q");
    let gap = (PUT_IN - q) / q.max(PUT_IN);
    println!(
        "W1: {} iterations, res_T {:.1e}, gap {gap}",
        s.iteration(),
        last(&s, "res_T")
    );
    let n = said(&s).expect("a notice");
    let of = |k: &str| n[k].as_f64().unwrap();
    assert!(of("unsettled") > 0.1, "no case: {n}");
    assert!((of("unsettled") + of("by_flow") - gap).abs() <= 1e-9, "{n}");
    assert!((of("heat_in") - PUT_IN).abs() <= 1e-9 * PUT_IN, "{n}");
    assert!(n["message"].as_str().unwrap().contains("still on their way"), "{n}");
    for name in ["T", "ux", "p"] {
        let bits = |s: &Simulation| s.field(name).unwrap().iter().map(|x| x.to_bits()).collect::<Vec<_>>();
        assert!(bits(&s) == bits(&asked), "{name}");
    }
    assert_eq!(last(&s, "q").to_bits(), last(&asked, "q").to_bits());
}

/// W2 on bricks, and W6. Neither stops by its residuals: the flow along straight walls has parts that are zero, and the residual of
/// those is rounding over rounding.
#[test]
fn w2_w6_a_settled_run_says_nothing() {
    let mut s = sim(&channel(true, 0.007, MIRROR, HEAT, &steady(1e-9)));
    to_the_end(&mut s);
    let gap = last(&s, "q") / PUT_IN - 1.0;
    println!("W2: {} iterations, gap {gap:e}", s.iteration());
    assert!(gap.abs() < 1e-3);
    assert_eq!(said(&s), None);
    let warm = "velocity = \"fixed\"\ntemperature = \"fixed\"\ntemperature_value = 2.0\n";
    let mut s = sim(&channel(true, 0.007, warm, "", &steady(1e-9)));
    to_the_end(&mut s);
    assert!(last(&s, "q").abs() > 1e-4, "W6: no heat flows");
    assert_eq!(said(&s), None);
}

/// W4: what is not judged, each ended far from settled or without heat.
#[test]
fn w4_what_is_not_judged() {
    let short = "algorithm = \"simplec\"\nalpha_u = 0.8\nmax_iterations = 20\n";
    let in_time = "algorithm = \"piso\"\ndt = 0.001\nend_time = 0.02\n";
    let control = channel(true, 1e-5, MIRROR, HEAT, short);
    let held = "[zone_sources.held]\ntarget = \"temperature\"\nkind = \"fixed_value\"\nzone = \"box\"\nbox_min = [0.0, 0.2, -1.0]\nbox_max = [0.25, 0.3, 1.0]\nvalue = 2.0\n";
    for (what, t, speaks) in [
        ("the control", control.clone(), true),
        ("an opening", channel(false, 1e-5, MIRROR, HEAT, short), false),
        (
            "a run in time",
            channel(true, 1e-5, MIRROR, HEAT, in_time).replace("body_force = [0.06, 0.0, 0.0]\n", ""),
            false,
        ),
        (
            "cells held at a temperature",
            channel(true, 1e-5, MIRROR, &format!("{HEAT}{held}"), short),
            false,
        ),
        ("no heat", channel(true, 1e-5, MIRROR, "", short), false),
        (
            "no temperature",
            channel(true, 1e-5, MIRROR, "", short).replace("enabled = true", "enabled = false"),
            false,
        ),
    ] {
        // the sixth has neither the heat report nor a source
        let t = if what == "no temperature" {
            t.replace("[reports.q]\ntype = \"heat_flow\"\npatch = \"ymin\"\n", "")
        } else {
            t
        };
        let mut s = sim(&t);
        to_the_end(&mut s);
        assert_eq!(said(&s).is_some(), speaks, "W4 {what}");
    }
}

/// 8 by 8 bricks whose inner nodes are shifted, so that the cells at the joined ends are slanted and those at the wall stand
/// straight on it: a Gmsh file.
fn slanted(tag: &str) -> PathBuf {
    let (n, l, h) = (8usize, 0.6, 0.5);
    let size = (l / n as f64, h / n as f64);
    let id = |i: usize, j: usize, k: usize| 1 + i + (n + 1) * (j + (n + 1) * k);
    let mut nodes = String::new();
    for k in 0..2 {
        for j in 0..=n {
            for i in 0..=n {
                let (a, b) = (i as f64, j as f64);
                let (mut x, mut y) = (size.0 * a, size.1 * b);
                if i > 0 && i < n && j > 1 {
                    x += 0.3 * size.0 * (1.7 * a + 2.9 * b).sin();
                    if j < n {
                        y += 0.3 * size.1 * (2.3 * a + 1.3 * b).cos();
                    }
                }
                nodes += &format!("{} {x:?} {y:?} {:?}\n", id(i, j, k), 0.1 * k as f64);
            }
        }
    }
    let mut cells = Vec::new();
    let mut quad = |tag: usize, v: [usize; 4]| {
        cells.push(format!("3 2 {tag} {tag} {} {} {} {}", v[0], v[1], v[2], v[3]));
    };
    for j in 0..n {
        quad(1, [id(0, j, 0), id(0, j, 1), id(0, j + 1, 1), id(0, j + 1, 0)]);
        quad(2, [id(n, j, 0), id(n, j + 1, 0), id(n, j + 1, 1), id(n, j, 1)]);
    }
    for i in 0..n {
        quad(3, [id(i, 0, 0), id(i + 1, 0, 0), id(i + 1, 0, 1), id(i, 0, 1)]);
        quad(4, [id(i, n, 0), id(i, n, 1), id(i + 1, n, 1), id(i + 1, n, 0)]);
        for j in 0..n {
            for k in 0..2 {
                quad(5, [id(i, j, k), id(i + 1, j, k), id(i + 1, j + 1, k), id(i, j + 1, k)]);
            }
        }
    }
    for i in 0..n {
        for j in 0..n {
            let ring = |k: usize| {
                format!(
                    "{} {} {} {}",
                    id(i, j, k),
                    id(i + 1, j, k),
                    id(i + 1, j + 1, k),
                    id(i, j + 1, k)
                )
            };
            cells.push(format!("5 2 6 6 {} {}", ring(0), ring(1)));
        }
    }
    let names = ["xa", "xb", "wall", "top", "sides", "fluid"];
    let mut out = String::from("$MeshFormat\n2.2 0 8\n$EndMeshFormat\n$PhysicalNames\n6\n");
    for (i, name) in names.iter().enumerate() {
        out += &format!("{} {} \"{name}\"\n", if *name == "fluid" { 3 } else { 2 }, i + 1);
    }
    out += &format!(
        "$EndPhysicalNames\n$Nodes\n{}\n{nodes}$EndNodes\n$Elements\n{}\n",
        2 * (n + 1) * (n + 1),
        cells.len()
    );
    for (i, c) in cells.iter().enumerate() {
        out += &format!("{} {c}\n", i + 1);
    }
    let dir = std::env::temp_dir().join(format!("rcfd_f1850_{tag}_{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let file = dir.join("slanted.msh");
    std::fs::write(&file, out + "$EndElements\n").unwrap();
    file
}

/// W2 on slanted cells, W7 and W8: at rest a part of the heat stays missing, since the two ends carry different flows. It goes with
/// the level of the temperature, and the run names it once it is above the limit.
#[test]
fn w7_w8_flows_of_the_ends_that_differ_are_named() {
    let file = slanted("flow");
    for (wall, speaks) in [(1.0, false), (900.0, true)] {
        let t = format!(
            "[mesh]\nsource = \"file\"\nfile = {:?}\n\
             [mesh.periodic_pairs.x]\na = \"xa\"\nb = \"xb\"\ntype = \"translational\"\noffset = [0.6, 0.0, 0.0]\n\
             [physics]\nnu = 0.005\nrho = 1.0\ncp = 1.0\nconductivity = 0.007\nbody_force = [0.06, 0.0, 0.0]\n\
             [energy]\nenabled = true\nbuoyancy = false\nrelax = 1.0\n\
             [initial]\nvelocity = [1.0, 0.0, 0.0]\ntemperature = {:?}\n{HEAT}\
             [boundaries.wall]\nvelocity = \"fixed\"\ntemperature = \"fixed\"\ntemperature_value = {wall:?}\n\
             [boundaries.top]\nvelocity = \"symmetry\"\n[boundaries.sides]\nvelocity = \"symmetry\"\n\
             [reports.q]\ntype = \"heat_flow\"\npatch = \"wall\"\n\
             [reports.a]\ntype = \"mass_flow\"\npatch = \"xa\"\n[reports.b]\ntype = \"mass_flow\"\npatch = \"xb\"\n\
             [solver]\nconvection = \"linear_upwind\"\nalgorithm = \"simplec\"\nalpha_u = 0.8\nmax_iterations = 3000\n\
             tolerance_u = 1e-11\ntolerance_p = 1e-11\n",
            file.to_str().unwrap().replace('\\', "/"),
            wall + 1.0
        );
        let mut s = sim(&t);
        to_the_end(&mut s);
        let put_in = SOURCE * 0.6 * 0.5 * 0.1;
        let (gap, [a, b]) = (last(&s, "q") / put_in - 1.0, ["a", "b"].map(|n| last(&s, n)));
        println!("W7 wall at {wall}: gap {gap:.4}, flows {a} and {b}");
        assert!(gap.abs() > 1e-3, "no case");
        let n = said(&s);
        assert_eq!(n.is_some(), speaks, "{n:?}");
        let Some(n) = n else { continue };
        let of = |k: &str| n[k].as_f64().unwrap();
        let words = n["message"].as_str().unwrap();
        assert!(
            words.contains("flows that differ") && !words.contains("still on their way"),
            "{words}"
        );
        assert!((of("flow_gap").abs() - ((a + b) / b).abs()).abs() < 1e-9, "{n}");
        // W8: both parts together are the difference, over the larger of the two
        let (x, y) = (of("heat_in"), of("heat_out"));
        let parts = of("unsettled") + of("by_flow");
        println!("W8: {} against {parts}", (x - y) / x.max(y));
        assert!(((x - y) / x.max(y) - parts).abs() <= 1e-9, "{n}");
    }
    std::fs::remove_dir_all(file.parent().unwrap()).unwrap();
}
