//! F-559 (ADR 0511): residual vectors of load patterns given by the caller and the harmonic acceptance of the bar at
//! resonance, options of the reduction of ADR 0474 (`rcfd_fem::cms`). The checks of ADR 0511 with their registered limits;
//! every measured number is printed. Every aggregated error is required finite before it is compared.

mod common;
use rcfd_fem::builders::hex_box;
use rcfd_fem::cms::{reduce, CmsOptions};
use rcfd_fem::loads::nodal_load_vector;
use rcfd_fem::{FemError, Load, Material, SolidMesh, SolidModel};

/// The registered cutoff (ADR 0474, kept by ADR 0511).
const CUTOFF: f64 = 32964.0;

struct Checks {
    failed: Vec<String>,
}

impl Checks {
    fn new() -> Checks {
        Checks { failed: Vec::new() }
    }
    fn holds(&mut self, id: &str, ok: bool, detail: &str) {
        println!("{id}: {} ({detail})", if ok { "met" } else { "MISSED" });
        if !ok {
            self.failed.push(format!("{id}: {detail}"));
        }
    }
    fn finish(self) {
        assert!(self.failed.is_empty(), "{:?}", self.failed);
    }
}

fn steel() -> Material {
    Material::isotropic_elastic(2.1e11, 0.3, 7850.0, 0.0).unwrap()
}

fn add_point_set(mesh: &mut SolidMesh, name: &str, p: [f64; 3]) {
    let s: Vec<usize> = (0..mesh.nodes().len()).filter(|&i| mesh.nodes()[i] == p).collect();
    assert_eq!(s.len(), 1, "one node at {p:?}");
    mesh.add_node_set(name, s).unwrap();
}

/// Part B with the corner force `force`.
fn part_b_with(force: [f64; 3]) -> SolidModel {
    let mut mesh = hex_box([0.5, 0.0, 0.0], [0.5, 0.1, 0.08], [8, 2, 2]).unwrap();
    add_point_set(&mut mesh, "corner", [1.0, 0.1, 0.08]);
    let mut m = SolidModel::new(mesh);
    m.add_material("all", steel()).unwrap();
    m.add_load(Load::nodal_force("corner", force)).unwrap();
    m
}

fn part_b_model() -> SolidModel {
    part_b_with([1.0, 1.0, 1.0])
}

fn unit(c: usize) -> [f64; 3] {
    let mut f = [0.0; 3];
    f[c] = 1.0;
    f
}

/// The pattern of component `c` of the corner force on B (a vector over B's mesh equations).
fn pattern_b(c: usize) -> Vec<f64> {
    nodal_load_vector(&part_b_with(unit(c)), &[]).unwrap()
}

fn cutoff_only() -> CmsOptions {
    CmsOptions::new(0).cutoff(CUTOFF).threads(1)
}

// ------------------------------------------------------------------------------------------------------------- defaults

// ------------------------------------------------------------------------------------------------------- the vectors

/// X4 (b1): refusals.
#[test]
fn x4_refusals() {
    let mut c = Checks::new();
    let bm = part_b_model();
    let n = bm.dof_map().n_equations();
    let good = pattern_b(0);
    let mut short = good.clone();
    short.pop();
    let mut long = good.clone();
    long.push(0.0);
    for (name, p) in [("one entry short", short), ("one entry long", long)] {
        let r = reduce(&bm, "xmin", &cutoff_only().load_pattern(p));
        c.holds(
            &format!("X4 {name} refused"),
            matches!(
                r,
                Err(FemError::FieldLength {
                    key: "load pattern",
                    ..
                })
            ),
            &format!("{:?}", r.err()),
        );
    }
    for (name, v) in [("NaN", f64::NAN), ("+inf", f64::INFINITY), ("-inf", f64::NEG_INFINITY)] {
        let mut p = vec![0.0; n];
        p[n / 2] = v;
        let r = reduce(&bm, "xmin", &cutoff_only().load_pattern(p));
        c.holds(
            &format!("X4 {name} refused"),
            matches!(
                r,
                Err(FemError::InvalidValue {
                    key: "load_patterns",
                    ..
                })
            ),
            &format!("{:?}", r.err()),
        );
    }
    c.finish();
}

// ------------------------------------------------------------------------------------------------------------- statics

// ---------------------------------------------------------------------------------------------------------- frequencies

// ------------------------------------------------------------------------------------------------------------ harmonic

// ------------------------------------------------------------------------------------------------------------------ file
