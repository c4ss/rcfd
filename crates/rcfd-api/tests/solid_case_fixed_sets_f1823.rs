//! F-1823 (ADR 1879, part 1): what each fixed set bears at the end of each load step and in each state (R1, R4, R6), and the
//! warning where one node drags a body against the friction of its contact (R2, R3, R5).

use rcfd_api::solid_case::{run_solid_case_any, CaseRun};
use serde_json::Value;
use std::path::{Path, PathBuf};

const PRESS: f64 = 1.0e6;
const MU: f64 = 0.1;
/// The area of the top of the block.
const AREA: f64 = 4.0;

fn scratch(tag: &str) -> PathBuf {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join("f1823").join(tag);
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

fn report(tag: &str, text: &str) -> Value {
    let file = scratch(tag).join("case.toml");
    std::fs::write(&file, text).unwrap();
    let r = match run_solid_case_any(&file, None) {
        Ok(CaseRun::Solid(r)) => r.report.clone(),
        Ok(CaseRun::Part2(r)) => r.report.clone(),
        Ok(_) => panic!("{tag}: another kind of run"),
        Err(d) => panic!("{tag}: {d:?}\n{text}"),
    };
    println!("{tag} {r:#}");
    r
}

/// A block of 2 by 2 by 1 m on a floor held from below, and a load along x on its top beside the pressure.
fn block(push: f64, more: &str) -> String {
    format!(
        "[bodies.block]\nlengths = [2.0, 2.0, 1.0]\ndivisions = [4, 4, 2]\n\n\
         [bodies.floor]\norigin = [-1.0, -1.0, -1.0]\nlengths = [4.0, 4.0, 1.0]\ndivisions = [3, 3, 1]\n\n\
         [materials.steel]\nelement_set = \"all\"\nyoungs_modulus = 2.0e11\npoisson_ratio = 0.3\n\n\
         [constraints.floor]\nset = \"floor.zmin\"\ncomponents = [\"x\", \"y\", \"z\"]\n\n\
         [loads.press]\nkind = \"pressure\"\nset = \"block.zmax\"\npressure = {PRESS:?}\n\n\
         [loads.push]\nkind = \"traction\"\nset = \"block.zmax\"\ntraction = [{push:?}, 0.0, 0.0]\n\n{more}"
    )
}

fn contact(friction: f64) -> String {
    format!(
        "[contacts.seat]\nsurfaces = [\"block.zmin\", \"floor.zmax\"]\nfriction = {friction:?}\ninterference = 1.0e-9\n\n"
    )
}

const STAGES: &str = "[contact_solver]\nsteps = 2\nstages = [[\"press\"], [\"press\", \"push\"]]\n";
const NODE: &str = "[node_sets.one]\nby = \"box\"\nbox_min = [-0.01, 0.99, 0.49]\nbox_max = [0.01, 1.01, 0.51]\n\n\
                    [constraints.node]\nset = \"one\"\ncomponents = [\"x\"]\n\n";

fn force(v: &Value) -> [f64; 3] {
    let list = v.as_array().unwrap_or_else(|| panic!("no force: {v}"));
    std::array::from_fn(|c| list[c].as_f64().unwrap())
}

/// The largest component of `a - b` over `of`, within `limit`.
fn close(what: &str, a: [f64; 3], b: [f64; 3], of: f64, limit: f64) {
    let off = a.iter().zip(b).map(|(x, y)| (x - y).abs() / of);
    let off = off.fold(0.0, |m: f64, d| if m.is_nan() || d <= m { m } else { d });
    println!("{what}: {off:.3e} (limit {limit:.0e})");
    assert!(off <= limit, "{what}: {a:?} against {b:?}");
}

/// The warnings that name the constraint `node`.
fn warned(r: &Value) -> Vec<String> {
    let all = r["warnings"].as_array().into_iter().flatten().filter_map(Value::as_str);
    all.filter(|m| m.starts_with("constraints.node:"))
        .map(str::to_string)
        .collect()
}

/// R1: half of each load after half of its stage.
#[test]
fn r1_the_floor_bears_the_load_of_each_step() {
    let push = 0.5 * MU * PRESS;
    let r = report("r1", &block(push, &format!("{}{STAGES}", contact(MU))));
    let steps = r["contact_steps"].as_array().unwrap();
    assert_eq!(steps.len(), 4);
    for (k, (press, side)) in [(0.5, 0.0), (1.0, 0.0), (1.0, 0.5), (1.0, 1.0)].into_iter().enumerate() {
        let want = [-side * push * AREA, 0.0, press * PRESS * AREA];
        let found = force(&steps[k]["reactions"]["floor"]);
        close(&format!("R1 step {}", k + 1), found, want, PRESS * AREA, 1e-6);
    }
    assert_eq!(steps[3]["reactions"]["floor"], r["reactions"]["floor"], "the end");
}

/// R2: the node bears what friction cannot.
#[test]
fn r2_one_node_that_drags_is_named() {
    let push = 2.0 * MU * PRESS;
    let r = report("r2", &block(push, &format!("{NODE}{}{STAGES}", contact(MU))));
    let last = r["contact_steps"].as_array().unwrap().last().unwrap();
    let (node, floor) = (force(&last["reactions"]["node"]), force(&last["reactions"]["floor"]));
    let sum = std::array::from_fn(|c| node[c] + floor[c]);
    let want = [-push * AREA, 0.0, PRESS * AREA];
    close("R2 node and floor", sum, want, PRESS * AREA, 1e-6);
    let share = node[0].abs() / (MU * PRESS * AREA);
    println!("R2 share of the friction limit: {share:.4}");
    assert!(share > 0.5, "the node bears {share}");
    let said = warned(&r);
    assert_eq!(said.len(), 1, "{said:?}");
    let percent = format!("{:.1} %", 100.0 * share);
    for part in ["its node bears", "in load step 4", &percent] {
        assert!(said[0].contains(part), "'{part}' is not in: {}", said[0]);
    }
}

/// R3: a node without a push, on the plane of symmetry x = 1, where the widening of the pressed block does not move it.
#[test]
fn r3_a_node_that_bears_nothing_is_not() {
    let middle = NODE
        .replace("[-0.01, 0.99", "[0.99, 0.99")
        .replace("[0.01, 1.01", "[1.01, 1.01");
    let r = report("r3", &block(0.0, &format!("{middle}{}{STAGES}", contact(MU))));
    close("R3 node", force(&r["reactions"]["node"]), [0.0; 3], PRESS * AREA, 1e-6);
    assert!(warned(&r).is_empty(), "{:?}", warned(&r));
    assert!(r["contact_steps"][0]["reactions"]["node"].is_array());
}

/// R7: the node of R3 on a side that another constraint holds across the push. What that one bears there is not its own.
#[test]
fn r7_what_another_constraint_bears_at_the_node_is_not_counted() {
    let on_side = NODE
        .replace("[-0.01, 0.99", "[0.99, -0.01")
        .replace("[0.01, 1.01", "[1.01, 0.01");
    let side = "[constraints.side]\nset = \"block.ymin\"\ncomponents = [\"y\"]\n\n";
    let r = report("r7", &block(0.0, &format!("{on_side}{side}{}{STAGES}", contact(MU))));
    let node = force(&r["reactions"]["node"]);
    println!("R7 node {node:?}");
    close("R7 node along x", [node[0], 0.0, 0.0], [0.0; 3], PRESS * AREA, 1e-6);
    // the case tells the two apart: across the push it is above the share that gives a warning
    assert!(node[1].abs() > 0.02 * MU * PRESS * AREA, "{node:?}");
    assert!(warned(&r).is_empty(), "{:?}", warned(&r));
}

/// R4: two states, with a contact and with a tie in its place.
#[test]
fn r4_each_state_has_its_reactions() {
    let push = 0.5 * MU * PRESS;
    let states =
        "[fatigue]\nfrequency = 1.0\nfatigue_strength = 9.0e8\nfatigue_exponent = -0.09\nultimate_strength = 1.2e9\n\
                  design_life = 1.0e6\n\n\
                  [fatigue.states]\nrest = [\"press\"]\npushed = [\"press\", \"push\"]\n\n";
    let tie = "[ties.seat]\nsurfaces = [\"block.zmin\", \"floor.zmax\"]\n\n".to_string();
    let apart = contact(MU) + "[contact_solver]\nstate_path = \"separate\"\n\n";
    for (tag, joint) in [("r4_contact", apart), ("r4_tie", tie)] {
        let text = block(push, &format!("{joint}{states}"));
        let r = report(tag, &text);
        let found = r["states"].as_array().unwrap();
        assert_eq!(found.len(), 2);
        for s in found {
            let side = if s["name"] == "pushed" { push } else { 0.0 };
            let want = [-side * AREA, 0.0, PRESS * AREA];
            let what = format!("R4 {tag} {}", s["name"]);
            close(&what, force(&s["reactions"]["floor"]), want, PRESS * AREA, 1e-6);
        }
    }
}

/// R5: without friction there is no number to compare with. A side of the block is guided, as no friction holds it there.
#[test]
fn r5_without_friction_the_force_is_told_alone() {
    let push = 2.0 * MU * PRESS;
    let guide = "[constraints.guide]\nset = \"block.ymin\"\ncomponents = [\"y\"]\n\n";
    let r = report("r5", &block(push, &format!("{NODE}{guide}{}{STAGES}", contact(0.0))));
    let node = force(&r["contact_steps"][3]["reactions"]["node"]);
    close("R5 node", node, [-push * AREA, 0.0, 0.0], PRESS * AREA, 1e-6);
    assert!(warned(&r).is_empty(), "{:?}", warned(&r));
}

/// R6: in a cycle the forces and the warning name their pass.
#[test]
fn r6_a_cycle_names_the_pass() {
    let push = 2.0 * MU * PRESS;
    let more = "[contact_solver]\nstate_path = \"cycle\"\ncycle = [\"rest\", \"pushed\"]\n\n\
                [fatigue]\nfrequency = 1.0\nfatigue_strength = 9.0e8\nfatigue_exponent = -0.09\nultimate_strength = 1.2e9\n\
                  design_life = 1.0e6\n\n\
                [fatigue.states]\nrest = [\"press\"]\npushed = [\"press\", \"push\"]\n\n";
    let text = block(push, &format!("{NODE}{}{more}", contact(MU)));
    let r = report("r6", &text);
    let pass = r["passes"]["number"].as_u64().unwrap();
    for s in r["states"].as_array().unwrap() {
        assert_eq!(s["reactions_pass"].as_u64(), Some(pass), "{}", s["name"]);
        let side = if s["name"] == "pushed" { push } else { 0.0 };
        let (node, floor) = (force(&s["reactions"]["node"]), force(&s["reactions"]["floor"]));
        let sum = std::array::from_fn(|c| node[c] + floor[c]);
        let what = format!("R6 {}", s["name"]);
        close(&what, sum, [-side * AREA, 0.0, PRESS * AREA], PRESS * AREA, 1e-6);
    }
    let said = warned(&r);
    assert_eq!(said.len(), 1, "{said:?}");
    let want = format!("of the state pushed in pass {pass}");
    assert!(said[0].contains(&want), "'{want}' is not in: {}", said[0]);
}
