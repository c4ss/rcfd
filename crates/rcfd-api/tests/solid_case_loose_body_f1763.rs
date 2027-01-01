//! F-1763 (ADR 1819): a body that nothing holds and that slides over several cells ends the run with the reason and the remedy.
//! A ring in another, without friction. L1: a small push along the axis, which nothing holds; L2: the same with friction, and
//! with one point held; L3: the ring moved on purpose over the same way.

mod ring_fit;

use rcfd_api::solid_case::{run_solid_case_any, CaseRun, SolidRun};
use rcfd_fem::ElementKind;
use ring_fit::{Cells, Side, FIT, HEIGHT};
use std::path::Path;

/// What is done to the inner ring.
#[derive(Clone, Copy, PartialEq)]
enum Way {
    /// 10 N along the axis on its lower end, in a second stage.
    Push,
    /// The push with friction in the fit.
    Friction,
    /// The push with one node held along the axis.
    Point,
    /// Both ends moved by 10 mm in the second stage.
    Move,
}

fn run(name: &str, way: Way) -> Result<Box<SolidRun>, String> {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join("f1763").join(name);
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let ring = |side, round| {
        let cells = Cells::new([4, round, 4], ElementKind::Tet4).irregular(true);
        ring_fit::ring(&FIT, side, [0.0, HEIGHT], &cells)
    };
    let mesh = ring_fit::both(&ring(Side::Inner, 12), &ring(Side::Outer, 10));
    std::fs::write(dir.join("fit.msh"), ring_fit::msh(&mesh)).unwrap();
    let friction = if way == Way::Friction { "friction = 0.2\n" } else { "" };
    let second = if way == Way::Move {
        "\"low\", \"high\""
    } else {
        "\"push\""
    };
    let mut s = format!(
        "[mesh]\nsource = \"file\"\nfile = \"fit.msh\"\nquadratic = false\n\n[contacts.fit]\nsurfaces = [\"inner_fit\", \
         \"outer_fit\"]\ninterference = {:?}\ndrawn_distance = \"ignore\"\n{friction}\n[contact_solver]\nsliding = \
         \"small\"\nstages = [[], [{second}]]\nsteps = 2\n\n",
        FIT.interference
    );
    for (ring, m) in [("inner", FIT.inner), ("outer", FIT.outer)] {
        s += &format!(
            "[materials.{ring}]\nelement_set = \"{ring}\"\nyoungs_modulus = {:?}\npoisson_ratio = {:?}\n\n",
            m.youngs_modulus, m.poisson_ratio
        );
    }
    for (i, (set, k)) in ring_fit::held().into_iter().enumerate() {
        let (set, k) = (set.replace('.', "_"), ["x", "y", "z"][k]);
        let (name, value) = match (way, set.strip_prefix("inner_")) {
            (Way::Move, Some(end @ ("low" | "high"))) => (end.to_string(), "value = \"10 mm\"\n"),
            (_, Some("low" | "high")) => continue,
            _ => (format!("c{i}"), ""),
        };
        s += &format!("[constraints.{name}]\nset = \"{set}\"\ncomponents = [\"{k}\"]\n{value}\n");
    }
    if way != Way::Move {
        s += "[loads.push]\nkind = \"surface_force\"\nset = \"inner_low\"\nforce = [0.0, 0.0, 10.0]\n\n";
    }
    if way == Way::Point {
        s += "[node_sets.pin]\nbox_min = [0.0199, -1e-6, 0.0079]\nbox_max = [0.0201, 1e-6, 0.0081]\n\n\
              [constraints.pin]\nset = \"pin\"\ncomponents = [\"z\"]\n";
    }
    let file = dir.join("case.toml");
    std::fs::write(&file, s).unwrap();
    match run_solid_case_any(&file, None) {
        Ok(CaseRun::Solid(r)) => Ok(r),
        Ok(_) => panic!("{name}: not a plain run"),
        Err(d) => Err(format!("{d:?}")),
    }
}

#[test]
fn l1_a_loose_ring_ends_the_run_with_the_remedy() {
    let said = match run("push", Way::Push) {
        Ok(r) => panic!("L1 solved: {}", r.report["contacts"]["fit"]),
        Err(e) => e,
    };
    println!("L1: {said}");
    for part in [
        "body 'inner' is loose",
        "`friction`",
        "a small load",
        "holding one point",
    ] {
        assert!(said.contains(part), "L1: '{part}' is not in: {said}");
    }
}

#[test]
fn l2_each_remedy_cures_it() {
    for (name, way) in [("friction", Way::Friction), ("point", Way::Point)] {
        let r = run(name, way).unwrap_or_else(|e| panic!("L2 {name}: {e}"));
        let slid = r.report["contacts"]["fit"]["slid"]["length"].as_f64().unwrap();
        println!("L2 {name}: slid by {slid:.3e} m (limit <= 1e-4)");
        assert!(slid <= 1e-4, "L2 {name}: slid by {slid}");
    }
}

#[test]
fn l3_a_ring_moved_on_purpose_is_not_stopped() {
    let r = run("move", Way::Move).unwrap_or_else(|e| panic!("L3: {e}"));
    let slid = &r.report["contacts"]["fit"]["slid"];
    println!("L3: {slid}; {}", r.report["warnings"]);
    let of = |k: &str| slid[k].as_f64().unwrap();
    assert!((of("length") - 0.010).abs() < 1e-4, "L3: {slid}");
    assert!(of("length") > 3.0 * of("mean_edge_opposite"), "L3: {slid}");
    assert!(r.report["warnings"].to_string().contains("slid by"), "L3: no warning");
}
