//! F-1632, amendment 6 of ADR 1713: the memory of a run with `cg` and of a conduction before it. Q1 and Q2: the entries of
//! the incomplete factor and the room of its lists against the factor and the pattern really made; Q3: the conduction against
//! the factor that its solve tells; Q6: the time of the estimate; Q7: the lines of a run; Q8: the same bits with a listener.

use rcfd_api::solid_case::cost::{say, Cost};
use rcfd_api::solid_case::{run, watching, SolidCase, SolidOutcome, SolidRun, SolidSetup, SolveLine};
use rcfd_fem::assemble::stiffness;
use rcfd_fem::constraint::{prescribed_equations, reduce};
use rcfd_fem::model::SolidResult;
use rcfd_fem::solve::node_blocks;
use rcfd_linalg::precond::{ic_fill_count, ic_fill_pattern, IcOptions, IncompleteCholesky};
use rcfd_linalg::reorder::block_rcm_order;
use serde_json::{json, Value};
use std::cell::RefCell;
use std::path::Path;
use std::rc::Rc;
use std::time::Instant;

fn setup(text: &str) -> SolidSetup {
    let built = SolidCase::parse_toml_in(text, Path::new(".")).and_then(|c| c.build());
    built.unwrap_or_else(|d| panic!("{d:#?}\n{text}"))
}

/// A block of Tet10 held at `xmin`, in one component at `ymin` and in another at `zmin`, with a film on one side and a
/// flux on the other, a conductivity over temperature, and `solver`.
fn block(divisions: [usize; 3], solver: &str) -> String {
    let [a, b, c] = divisions;
    let lengths = [a, b, c].map(|n| 0.01 * n as f64);
    format!(
        "[mesh]\nelement = \"tet10\"\nlengths = {lengths:?}\ndivisions = [{a}, {b}, {c}]\n\n\
         [materials.m]\nyoungs_modulus = 2.0e11\npoisson_ratio = 0.3\nexpansion = 1.2e-5\n\n\
         [constraints.root]\nset = \"xmin\"\ncomponents = [\"x\", \"y\", \"z\"]\n\n\
         [constraints.side]\nset = \"ymin\"\ncomponents = [\"y\"]\n\n\
         [constraints.base]\nset = \"zmin\"\ncomponents = [\"z\"]\n\n\
         [temperature]\nreference = 300.0\n\n\
         [temperature.materials.m]\ntemperatures = [200.0, 1500.0]\nconductivity = [10.0, 40.0]\n\n\
         [temperature.boundaries.gas]\nsurface = \"xmax\"\nfilm_coefficient = 700.0\ngas_temperature = 900.0\n\n\
         [temperature.boundaries.wall]\nsurface = \"xmin\"\ntemperature = 320.0\n\n\
         [solver]\nmethod = \"cg\"\n{solver}"
    )
}

/// Runs `text` and gives the values of its lines.
fn told(text: &str) -> (SolidRun, Vec<Value>) {
    let lines: Rc<RefCell<Vec<Value>>> = Rc::default();
    let kept = lines.clone();
    let sink = move |l: &SolveLine| kept.borrow_mut().push(l.value.clone());
    let r = watching(sink, || run(setup(text))).unwrap_or_else(|d| panic!("{d:#?}"));
    let lines = lines.take();
    (r, lines)
}

#[test]
fn q1_q2_the_factor_and_its_lists() {
    let s = setup(&block([5, 3, 2], ""));
    let k = stiffness(&s.model).unwrap();
    let fixed = prescribed_equations(&s.model, &[]).unwrap();
    let system = reduce(&k, &vec![0.0; k.n], &fixed).unwrap();
    let blocks = node_blocks(system.free(), &s.model.dof_map());
    let sizes: Vec<usize> = blocks.windows(2).map(|w| w[1] - w[0]).collect();
    assert!(
        (1..=3).all(|n| sizes.contains(&n)),
        "nodes with 1, 2 and 3 free components"
    );
    for rcm in [false, true] {
        let a = match rcm {
            true => system
                .matrix
                .permute_symmetric(&block_rcm_order(&system.matrix, &blocks)),
            false => system.matrix.clone(),
        };
        for level in 0..=2 {
            let (_, col) = ic_fill_pattern(&a, level);
            let mut columns = vec![0usize; a.n];
            col.iter().for_each(|&j| columns[j] += 1);
            let room: usize = columns
                .iter()
                .filter(|&&n| n > 0)
                .map(|n| n.next_power_of_two().max(4))
                .sum();
            let made = IncompleteCholesky::with_fill(&a, level, &IcOptions::default()).unwrap();
            let c = ic_fill_count(&system.matrix, &blocks, level, rcm);
            println!(
                "Q1 Q2 level {level}, node_rcm {rcm}: {c:?}, made {}, {room}",
                made.fill_entries()
            );
            assert_eq!(
                (c.entries, c.room),
                (made.fill_entries(), room),
                "level {level}, node_rcm {rcm}"
            );
            // and the case file reaches that count
            let order = if rcm { "node_rcm" } else { "natural" };
            let text = block([5, 3, 2], &format!("fill_level = {level}\nordering = \"{order}\"\n"));
            let p = Cost::of(&setup(&text)).unwrap().preconditioned.unwrap();
            assert_eq!((p.name, p.entries, p.counted), ("ic_fill", made.fill_entries(), true));
        }
    }
}

#[test]
fn q3_the_conduction() {
    // two halves that meet in a resistance, one of them held at a temperature, the other in a gas
    let half = |n: &str, x: f64| {
        format!("[bodies.{n}]\norigin = [{x:?}, 0.0, 0.0]\nlengths = [0.04, 0.03, 0.03]\ndivisions = [4, 3, 3]\n\n")
    };
    let two = format!(
        "{}{}[materials.m]\nyoungs_modulus = 2.0e11\npoisson_ratio = 0.3\nexpansion = 1.2e-5\n\n\
         [constraints.a]\nset = \"left.xmin\"\ncomponents = [\"x\", \"y\", \"z\"]\n\n\
         [constraints.b]\nset = \"right.xmax\"\ncomponents = [\"x\", \"y\", \"z\"]\n\n\
         [temperature]\nreference = 300.0\n\n[temperature.materials.m]\nconductivity = [40.0]\n\n\
         [temperature.boundaries.wall]\nsurface = \"left.xmin\"\ntemperature = 320.0\n\n\
         [temperature.boundaries.gas]\nsurface = \"right.xmax\"\nfilm_coefficient = 700.0\ngas_temperature = 900.0\n\n\
         [temperature.contacts.joint]\nsurfaces = [\"left.xmax\", \"right.xmin\"]\nresistance = 1.0e-4\n",
        half("left", 0.0),
        half("right", 0.04)
    );
    for (name, text, times) in [("one body", block([6, 4, 4], ""), None), ("two bodies", two, Some(1))] {
        let c = Cost::of(&setup(&text)).unwrap();
        let f = c.conduction.clone().unwrap();
        let (_, lines) = told(&text);
        let step = lines.iter().find(|l| l["stage"] == "conduction").unwrap();
        println!("Q3 {name}: {f:?}, told {step}");
        let of = json!([f.unknowns, f.entries, f.bytes]);
        assert_eq!(of, json!([step["unknowns"], step["entries"], step["bytes"]]), "{name}");
        assert_eq!(f.times, times, "{name}");
        assert!(c.memory_bytes > (64 << 20) + f.bytes + f.matrices, "{name}");
        assert_eq!(c.to_json(None)["conduction"]["entries"], json!(f.entries), "{name}");
    }
    // a body that moves in one direction only: its conduction takes more than its solve
    let guided = block([6, 4, 4], "preconditioner = \"block_jacobi\"\n")
        + "\n[node_sets.every]\nbox_min = [-1.0, -1.0, -1.0]\nbox_max = [1.0, 1.0, 1.0]\n\n\
           [constraints.guide]\nset = \"every\"\ncomponents = [\"x\", \"y\"]\n";
    let c = Cost::of(&setup(&guided)).unwrap();
    let f = c.conduction.clone().unwrap();
    let (solve, heat) = (c.preconditioned.as_ref().unwrap().bytes, f.bytes + f.matrices);
    println!("Q3 guided: solve {solve}, conduction {heat}, memory {}", c.memory_bytes);
    assert!(heat > solve && c.memory_bytes > (64 << 20) + heat);
    assert!(c.warning(Some(1)).unwrap().contains("the conduction"));
}

#[test]
fn q6_the_estimate_is_quick() {
    let s = setup(&block([30, 22, 22], ""));
    let nodes = s.model.mesh().nodes().len();
    let t = Instant::now();
    let reply = Cost::of(&s).unwrap().reply().unwrap();
    let took = t.elapsed().as_secs_f64();
    println!("Q6: {nodes} nodes in {took:.2} s (limit 10 s): {}", say(&reply));
    assert_eq!(reply["preconditioner"]["name"], "ic_fill");
    assert!(nodes > 110_000 && took <= 10.0, "{took} s");
}

fn result(r: &SolidRun) -> &SolidResult {
    match &r.outcome {
        SolidOutcome::Static { result, .. } => result,
        _ => panic!("not a static case"),
    }
}

#[test]
fn q7_q8_the_lines_of_a_run() {
    let text = block([5, 3, 2], "");
    let (r, lines) = told(&text);
    let of = |stage: &str| -> Vec<&Value> { lines.iter().filter(|l| l["stage"] == stage).collect() };
    let steps = of("conduction");
    let report = &r.report["temperature"]["heat"]["steps"];
    let numbers: Vec<u64> = steps.iter().map(|l| l["step"].as_u64().unwrap()).collect();
    assert_eq!(numbers, (1..=report.as_u64().unwrap()).collect::<Vec<_>>());
    let cg = of("cg");
    assert_eq!(cg.iter().filter(|l| l["solver"].is_string()).count(), 1);
    let done: Vec<&&Value> = cg.iter().filter(|l| l["iteration"].is_u64()).collect();
    println!("Q7: {lines:?}");
    assert_eq!(done[0]["iteration"], 1);
    let last = done.last().unwrap();
    assert_eq!(last["converged"], true);
    assert_eq!(last["iteration"], json!(result(&r).stats().unwrap().iterations()));
    // Q8: listening changes nothing
    let quiet = run(setup(&text)).unwrap();
    let bits = |v: &[f64]| v.iter().map(|x| x.to_bits()).collect::<Vec<_>>();
    assert_eq!(
        bits(result(&quiet).displacement_values()),
        bits(result(&r).displacement_values())
    );
    assert_eq!(
        quiet.report["temperature"].to_string(),
        r.report["temperature"].to_string()
    );
}

/// The levels of a multigrid are the one part that is not counted, and that is said.
#[test]
fn what_is_not_counted_is_said() {
    let c = Cost::of(&setup(&block([3, 2, 2], "preconditioner = \"amg\"\n"))).unwrap();
    let v = c.to_json(None);
    assert_eq!(v["preconditioner"]["counted"], false);
    assert!(v["iterative"].as_str().unwrap().contains("is not"), "{v}");
    let c = Cost::of(&setup(&block([3, 2, 2], ""))).unwrap();
    let w = c.warning(Some(1)).unwrap();
    assert!(w.contains("ic_fill") && w.contains("fill_level = 0"), "{w}");
}
