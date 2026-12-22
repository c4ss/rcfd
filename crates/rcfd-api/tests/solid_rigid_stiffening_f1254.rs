//! F-1254 (ADR 1352): the stress stiffening of a rigid element set in the analyses of the solid case. K1 to K3, N3: the box
//! of ADR 1280 on its springs, spinning, pre-stressed and buckling, against closed forms; E1, E2, N2: the block of ADR 1280,
//! its region stiffened, approaches the rigid result. The models are built from case texts; the opt-in is set by the
//! library. Every value is printed.

use rcfd_api::solid_case::{IntermediateAnalysis, SolidCase};
use rcfd_core::vec3::Vec3;
use rcfd_fem::buckling::factors;
use rcfd_fem::builders::hex_box;
use rcfd_fem::geometric::{prestressed_modes, Prestress};
use rcfd_fem::rotating::RotatingPart;
use rcfd_fem::solve::{solve_static, StaticOptions};
use rcfd_fem::{SolidMesh, SolidModel};
use rcfd_io::native_mesh::{write_file, NativeMesh};
use std::path::{Path, PathBuf};

struct Checks(Vec<String>);

impl Checks {
    fn holds(&mut self, name: &str, ok: bool, detail: &str) {
        println!("{name}: {detail} {}", if ok { "met" } else { "MISSED" });
        if !ok {
            self.0.push(format!("{name}: {detail}"));
        }
    }
    fn near(&mut self, name: &str, got: &[f64], want: &[f64], limit: f64) {
        assert_eq!(got.len(), want.len(), "{name}");
        for (g, w) in got.iter().zip(want) {
            let e = (g / w - 1.0).abs();
            self.holds(
                name,
                e <= limit,
                &format!("{g:.6} against {w:.6}: {e:.3e} (limit {limit:e})"),
            );
        }
    }
    fn finish(self) {
        assert!(self.0.is_empty(), "missed: {:#?}", self.0);
    }
}

const RHO: f64 = 7850.0;

fn material(name: &str, e: f64, rho: f64) -> String {
    format!(
        "[materials.{name}]\nelement_set = \"{name}\"\nyoungs_modulus = {e:?}\npoisson_ratio = 0.3\ndensity = {rho:?}\n\n"
    )
}

/// The model of a case text and its analysis; `on`: with the stress stiffening of the rigid sets.
fn eigenvalues(text: &str, dir: &Path, on: bool) -> Vec<f64> {
    let setup = SolidCase::parse_toml_in(text, dir)
        .unwrap_or_else(|d| panic!("{d:?}"))
        .build()
        .unwrap_or_else(|d| panic!("{d:?}"));
    let model = &setup.model;
    let prestress = |model: &SolidModel, options: &StaticOptions| {
        let r = solve_static(model, options).unwrap();
        let p = Prestress::from_static(model, &r).unwrap();
        if on {
            p.with_rigid_sets(model, &r).unwrap()
        } else {
            p
        }
    };
    match setup.intermediate.as_ref().expect("a table of ADR 0863") {
        IntermediateAnalysis::Buckling {
            static_options,
            options,
            ..
        } => {
            let mut options = options.clone();
            if options.factors == 1 {
                options.subspace_size = Some(2); // the rank of K_sigma of the rigid box (ADR 1352, amendment 4)
            }
            factors(model, &prestress(model, static_options), &options)
                .unwrap()
                .factors
        }
        IntermediateAnalysis::PrestressedModal {
            static_options,
            options,
            ..
        } => {
            prestressed_modes(model, &prestress(model, static_options), options)
                .unwrap()
                .eigenvalues
        }
        IntermediateAnalysis::Rotating {
            axis,
            origin,
            speeds,
            options,
            ..
        } => {
            let mut options = options.clone().rigid_set_stiffening(on);
            if options.modal.modes == 1 {
                options.modal.subspace_size = Some(6); // the block: its region has six soft motions
            }
            let part = RotatingPart::new(model, *axis, *origin, &options).unwrap();
            let at = part.modes(speeds[0]).unwrap();
            at.modes().expect("stiffness at this speed").eigenvalues.clone()
        }
        other => panic!("{other:?}"),
    }
}

// ------------------------------------------------------------------------------------------------------- the box

/// All of the box rigid; its modulus has no effect on the result (ADR 1280, Q3).
fn box_on_springs(analysis: &str) -> String {
    let mut t = format!(
        "title = \"box on springs\"\n\n[mesh]\nelement = \"hex8\"\norigin = [-1.5, -1.0, -0.5]\nlengths = [3.0, 2.0, 1.0]\n\
         divisions = [3, 2, 1]\n\n{}[rigid_sets.r]\nelement_set = \"all\"\n\n",
        material("all", 2e6, RHO)
    );
    for (axis, k) in [("x", 1e6), ("y", 2e6), ("z", 3e6)] {
        t += &format!("[supports.{axis}]\nset = \"all\"\ncomponent = \"{axis}\"\nstiffness = {k:?}\n\n");
    }
    t + analysis
}

/// The traction `t` along x pulling at both ends.
fn pull(t: f64) -> String {
    format!(
        "[loads.right]\nkind = \"traction\"\nset = \"xmax\"\ntraction = [{t:?}, 0.0, 0.0]\n\n[loads.left]\nkind = \"traction\"\n\
         set = \"xmin\"\ntraction = [{:?}, 0.0, 0.0]\n\n",
        -t
    )
}

const MASS: f64 = RHO * 6.0;
const IY: f64 = MASS * 10.0 / 12.0;
const IZ: f64 = MASS * 13.0 / 12.0;

#[test]
fn k1_n3_the_rigid_box_spinning() {
    let mut c = Checks(Vec::new());
    let text = box_on_springs("[rotating]\naxis = [0.0, 0.0, 1.0]\nspeeds = [10.0]\nmodes = 5\n");
    let (x, y, z) = (24e6 / MASS - 100.0, 48e6 / MASS - 100.0, 72e6 / MASS);
    let (ry, rz) = (96e6 / IY, 76e6 / IZ);
    let here = Path::new(".");
    c.near("K1", &eigenvalues(&text, here, true), &[x, y, rz, z, ry + 80.0], 1e-6);
    c.near(
        "N3",
        &eigenvalues(&text, here, false),
        &[x, y, rz - 100.0, z, ry - 10.0],
        1e-6,
    );
    c.finish();
}

#[test]
fn k2_the_rigid_box_prestressed() {
    let mut c = Checks(Vec::new());
    let here = Path::new(".");
    let text = box_on_springs(&(pull(1e6) + "[prestressed_modal]\nmodes = 5\n"));
    let want = [
        24e6 / MASS,
        48e6 / MASS,
        72e6 / MASS,
        (76e6 + 6e6) / IZ,
        (96e6 + 6e6) / IY,
    ];
    c.near("K2", &eigenvalues(&text, here, true), &want, 1e-6);
    c.finish();
}

#[test]
#[ignore = "record of a defective set-up (ADR 1352 amendment 4): two factors need a subspace of three, and K_sigma of the rigid box has rank 2; superseded by k3_the_rigid_box_buckling_corrected"]
fn k3_the_rigid_box_buckling() {
    let mut c = Checks(Vec::new());
    let here = Path::new(".");
    let text = box_on_springs(&(pull(-1e6) + "[buckling]\nfactors = 2\n"));
    c.near("K3", &eigenvalues(&text, here, true), &[76.0 / 6.0, 96.0 / 6.0], 1e-6);
    c.finish();
}

#[test]
fn k3_the_rigid_box_buckling_corrected() {
    let mut c = Checks(Vec::new());
    let here = Path::new(".");
    let text = box_on_springs(&(pull(-1e6) + "[buckling]\nfactors = 1\n"));
    c.near("K3a", &eigenvalues(&text, here, true), &[76.0 / 6.0], 1e-6);
    let swapped = text
        .replace("stiffness = 2000000.0", "stiffness = 3.0e6")
        .replace("stiffness = 3000000.0", "stiffness = 2.0e6");
    assert_ne!(swapped, text);
    c.near("K3b", &eigenvalues(&swapped, here, true), &[66.0 / 6.0], 1e-6);
    c.finish();
}

// ------------------------------------------------------------------------------------------------------- the block

/// The block of ADR 1280: a clamped layer of 1/16 and a unit cube in two halves of different density, as a native mesh.
fn block_dir() -> PathBuf {
    let xs = [0.0, 0.0625, 0.5625, 1.0625];
    let unit = hex_box([0.0; 3], [3.0, 1.0, 1.0], [3, 2, 2]).unwrap();
    let at = |p: &Vec3| [xs[p[0].round() as usize], p[1], p[2]];
    let mut m = SolidMesh::new(unit.nodes().iter().map(at).collect()).unwrap();
    for b in unit.blocks() {
        m.add_block(b.kind(), b.connectivity().to_vec()).unwrap();
    }
    for s in unit.node_set_names() {
        m.add_node_set(s, unit.node_set(s).unwrap().to_vec()).unwrap();
    }
    for (name, lo, hi) in [
        ("layer", 0.0, 1.0),
        ("inner", 1.0, 2.0),
        ("outer", 2.0, 3.0),
        ("region", 1.0, 3.0),
    ] {
        let inside = |e: &usize| {
            let nodes = unit.element_nodes(*e);
            let x = nodes.iter().map(|&a| unit.nodes()[a][0]).sum::<f64>() / nodes.len() as f64;
            x > lo && x < hi
        };
        m.add_element_set(name, (0..unit.n_elements()).filter(inside).collect())
            .unwrap();
    }
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join("f1254");
    std::fs::create_dir_all(&dir).unwrap();
    let native = NativeMesh {
        solid: Some(m),
        ..Default::default()
    };
    write_file(dir.join("m.rcfdmesh"), &native).unwrap();
    dir
}

/// The block at 1000 rad/s about the axis z through (-1, 0.5, 0.5), its region at `f` times the modulus.
fn block(f: f64, rigid: &str) -> String {
    format!(
        "title = \"block\"\n\n[mesh]\nsource = \"file\"\nfile = \"m.rcfdmesh\"\n\n{}{}{}[constraints.root]\nset = \"xmin\"\n\
         components = [\"x\", \"y\", \"z\"]\n\n{rigid}[rotating]\naxis = [0.0, 0.0, 1.0]\norigin = [-1.0, 0.5, 0.5]\n\
         speeds = [1000.0]\nmodes = 1\nresidual_test = \"backward\"\ntolerance = 1.0e-12\n",
        material("layer", 2e11, RHO),
        material("inner", f * 2e11, RHO),
        material("outer", f * 2e11, 2700.0),
    )
}

#[test]
fn e1_e2_n2_the_stiffened_block_approaches_the_rigid_one() {
    let mut c = Checks(Vec::new());
    let dir = block_dir();
    let rigid = block(1.0, "[rigid_sets.r]\nelement_set = \"region\"\n\n");
    let with = eigenvalues(&rigid, &dir, true)[0];
    let without = eigenvalues(&rigid, &dir, false)[0];
    println!("rigid: {with:.9e} with the term, {without:.9e} without");
    let [a, b] = [1e3, 1e6].map(|f| eigenvalues(&block(f, ""), &dir, false)[0]);
    println!("elastic: {a:.9e} at 1e3, {b:.9e} at 1e6");
    let e = |l: f64, r: f64| (l / r - 1.0).abs();
    let order = (e(a, with) / e(b, with)).log10() / 3.0;
    c.holds(
        "E1",
        (0.9..=1.5).contains(&order),
        &format!("order {order:.6} (limit [0.9, 1.5])"),
    );
    for (name, value, limit) in [("E2 e(1e3)", e(a, with), 2e-2), ("E2 e(1e6)", e(b, with), 2e-5)] {
        c.holds(name, value <= limit, &format!("{value:.6e} (limit <= {limit:e})"));
    }
    let left = e(b, without);
    c.holds(
        "N2",
        left >= 1e-3,
        &format!("{left:.6e} without the term (limit >= 1e-3)"),
    );
    c.finish();
}
