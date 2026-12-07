//! F-528 (ADR 0543): the direct harmonic solve on the transformation path and with a pre-stress. Checks K1, FD1, RS1, RS2,
//! RY1, P1 to P3, Z1, T1, F1, the controls N1 to N3, the refusals RT1 to RT5 and the copy R1 to R11' of the refusals of
//! ADR 0448 (amendment 2) with R9 superseded.

mod common;
use rcfd_fem::builders::hex_box;
use rcfd_fem::harmonic::{HarmonicLoad, HarmonicResponse};
use rcfd_fem::harmonic_direct::{DirectHarmonic, DirectHarmonicOptions, LossFactor};
use rcfd_fem::{Constraint, ElementKind, Material, SolidMesh, SolidModel};
use rcfd_linalg::complex::C64;
use std::f64::consts::PI;

const E_MOD: f64 = 2e11;
const RHO: f64 = 7850.0;
const B: f64 = 0.04;
const L: f64 = 1.0;
const ETA: f64 = 0.02;
/// The bar of ADR 0448.
const N: usize = 80;

struct Checks(Vec<String>);

impl Checks {
    fn new() -> Checks {
        Checks(Vec::new())
    }
    fn at_most(&mut self, name: &str, value: f64, limit: f64) {
        let ok = value.is_finite() && value <= limit;
        println!(
            "{name}: {value:.6e} (limit <= {limit:e}) {}",
            if ok { "met" } else { "MISSED" }
        );
        if !ok {
            self.0.push(format!("{name} = {value:e} against <= {limit:e}"));
        }
    }
    fn finish(self) {
        assert!(self.0.is_empty(), "missed: {:?}", self.0);
    }
}

fn steel(e: f64, nu: f64) -> Material {
    Material::isotropic_elastic(e, nu, RHO, 0.0).unwrap()
}

fn w1() -> f64 {
    PI * (E_MOD / RHO).sqrt() / (2.0 * L)
}

// ------------------------------------------------------------------------------------------------------------ meshes

/// `mesh` cut at `x = cut`: the nodes there duplicated, the elements right of the cut on the copies. Returns the mesh (node
/// sets `all`, `xmin`, `xmax`, `junction` = the nodes at the cut and their copies; element set `all`) and the map of each
/// node to its node of `mesh`.
fn split(mesh: &SolidMesh, cut: f64) -> (SolidMesh, Vec<usize>) {
    let mut nodes = mesh.nodes().to_vec();
    let n0 = nodes.len();
    let at_cut: Vec<usize> = (0..n0).filter(|&a| (nodes[a][0] - cut).abs() < 1e-12).collect();
    let mut copy = vec![usize::MAX; n0];
    let mut map: Vec<usize> = (0..n0).collect();
    for &a in &at_cut {
        copy[a] = nodes.len();
        nodes.push(mesh.nodes()[a]);
        map.push(a);
    }
    let mut conn = Vec::new();
    for e in 0..mesh.n_elements() {
        let en = mesh.element_nodes(e);
        let xc: f64 = en.iter().map(|&a| mesh.nodes()[a][0]).sum::<f64>() / en.len() as f64;
        for &a in en {
            conn.push(if xc > cut && copy[a] != usize::MAX { copy[a] } else { a });
        }
    }
    let total = nodes.len();
    let mut m = SolidMesh::new(nodes).unwrap();
    m.add_block(ElementKind::Hex8, conn).unwrap();
    let ne = m.n_elements();
    m.add_element_set("all", (0..ne).collect()).unwrap();
    m.add_node_set("all", (0..total).collect()).unwrap();
    m.add_node_set("xmin", mesh.node_set("xmin").unwrap().to_vec()).unwrap();
    m.add_node_set("xmax", mesh.node_set("xmax").unwrap().to_vec()).unwrap();
    let mut junction = at_cut.clone();
    junction.extend(at_cut.iter().map(|&a| copy[a]));
    m.add_node_set("junction", junction).unwrap();
    (m, map)
}

// --------------------------------------------------------------------------------------------------------------- bar

fn bar_mesh() -> SolidMesh {
    hex_box([0.0; 3], [L, B, B], [N, 1, 1]).unwrap()
}

fn hold_bar(m: &mut SolidModel) {
    m.add_constraint(Constraint::displacement("all", 1, 0.0)).unwrap();
    m.add_constraint(Constraint::displacement("all", 2, 0.0)).unwrap();
    m.add_constraint(Constraint::displacement("xmin", 0, 0.0)).unwrap();
}

fn bar_on(mesh: SolidMesh) -> SolidModel {
    let mut m = SolidModel::new(mesh);
    m.add_material("all", steel(E_MOD, 0.0)).unwrap();
    hold_bar(&mut m);
    m
}

fn bar_tip_load(model: &SolidModel) -> HarmonicLoad {
    let dofs = model.dof_map();
    let mut f = vec![0.0; dofs.n_equations()];
    for &a in model.mesh().node_set("xmax").unwrap() {
        f[dofs.equation(a, 0).unwrap()] = 0.25;
    }
    HarmonicLoad::real(f).unwrap()
}

// ------------------------------------------------------------------------------------------------------- cantilever

// ------------------------------------------------------------------------------------------------------- references

/// `e` of a split model's response against the merged model's, over every node and component of the split model.
fn e_split(
    split: &SolidModel,
    map: &[usize],
    xs: &HarmonicResponse,
    merged: &SolidModel,
    xm: &HarmonicResponse,
) -> f64 {
    let (ds, dm) = (split.dof_map(), merged.dof_map());
    let mut num = 0.0f64;
    for (a, &b) in map.iter().enumerate() {
        for c in 0..3 {
            let (i, j) = (ds.equation(a, c).unwrap(), dm.equation(b, c).unwrap());
            num = num.max(C64::new(xs.re[i] - xm.re[j], xs.im[i] - xm.im[j]).abs());
        }
    }
    let den = (0..xm.re.len())
        .map(|j| C64::new(xm.re[j], xm.im[j]).abs())
        .fold(0.0, f64::max);
    num / den
}

// ------------------------------------------------------------------------------------------------------------ checks

#[test]
fn rs1_rigid_set_bar_against_the_merged_bar() {
    let mut c = Checks::new();
    let merged_bar = bar_on(bar_mesh());
    let (mesh, map) = split(&bar_mesh(), 0.5);
    let mut split_bar = bar_on(mesh);
    split_bar
        .add_constraint(Constraint::rigid_set("junction", [0.5, B / 2.0, B / 2.0]))
        .unwrap();
    let o = DirectHarmonicOptions::new().loss_factor("all", LossFactor::Constant(ETA));
    let sm = DirectHarmonic::new(&merged_bar, &o).unwrap();
    let ss = DirectHarmonic::new(&split_bar, &o).unwrap();
    for (tag, f) in [("a", 0.5), ("b", 1.0), ("c", 1.5)] {
        let w = f * w1();
        let xm = sm.response(&bar_tip_load(&merged_bar), w).unwrap();
        let xs = ss.response(&bar_tip_load(&split_bar), w).unwrap();
        c.at_most(
            &format!("RS1{tag} split bar with the rigid set at {f} w1"),
            e_split(&split_bar, &map, &xs, &merged_bar, &xm),
            1e-8,
        );
    }
    c.finish();
}

// ADR 0543 D7: the rows of `r1_to_r11_refusals_amended` (ADR 0448 amendment 2), R9 superseded by R9'.

// ADR 0543 amendment 1: RY2, a load on the dependent junction node against F-399 with every mode.
