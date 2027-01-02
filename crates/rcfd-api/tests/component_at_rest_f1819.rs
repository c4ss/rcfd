//! F-1819 (ADR 1875): across a wedge the velocity is zero, and its residual is rounding divided by rounding. What a run says about it:
//! no false growth (G1, G2), the key that helps (N1, N2), and the same with periodic ends (N3). Limits as registered.

use rcfd_api::case::Case;
use rcfd_api::runctl::{self, RunOptions};
use rcfd_api::sim::Simulation;
use rcfd_io::native_mesh::{write_file, NativeMesh};
use rcfd_mesh::gen::{box_mesh, warp, Grading};
use rcfd_mesh::Mesh;
use std::path::PathBuf;
use std::sync::Mutex;

const BALANCE: &str = "residual_norm = \"balance\"\n";

/// A directory of its own, deleted at the end of the test.
struct Dir(PathBuf);

impl Dir {
    fn new(tag: &str) -> Dir {
        let path = std::env::temp_dir().join(format!("rcfd_f1819_{}_{tag}", std::process::id()));
        std::fs::create_dir_all(&path).unwrap();
        Dir(path)
    }

    fn mesh(&self, mesh: Mesh) -> String {
        let path = self.0.join("mesh.rcfdmesh");
        let native = NativeMesh {
            mesh: Some(mesh),
            ..Default::default()
        };
        write_file(&path, &native).unwrap();
        path.to_str().unwrap().replace('\\', "/")
    }
}

impl Drop for Dir {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

/// A wedge of 0.5 rad of a pipe of radius 0.5 along x. `ymin` is the wall, `ymax` a slip wall at the radius 0.01; the layers up to 0.04
/// from the wall are sheared along it, so that the lines between the cells there are `slope` times as far along it as across.
fn wedge(length: f64, cells: [usize; 2], radial: Grading, slope: f64) -> Mesh {
    let b = box_mesh(
        [cells[0], cells[1], 1],
        [length, 0.49, 1.0],
        [Grading::Uniform, radial, Grading::Uniform],
    )
    .unwrap();
    warp(&b, |x| {
        let (r, a) = (0.5 - x[1], (x[2] - 0.5) * 0.5);
        let ends = (x[0] / 2.0).min((length - x[0]) / 2.0).min(1.0);
        [x[0] + ends * slope * x[1].min(0.04), r * a.cos(), -r * a.sin()]
    })
    .unwrap()
}

/// The laminar wedge, Reynolds number 100, with an inlet or periodic along x and driven by a body force.
fn laminar(mesh: &str, periodic: bool, solver: &str) -> String {
    let ends = if periodic {
        "[mesh.periodic_pairs.ends]\na = \"xmin\"\nb = \"xmax\"\ntype = \"translational\"\noffset = [2.0, 0.0, 0.0]\n\
         [physics]\nbody_force = [0.08, 0.0, 0.0]\n"
    } else {
        "[boundaries.xmin]\nvelocity = \"fixed\"\nvelocity_value = [1.0, 0.0, 0.0]\n\
         [boundaries.xmax]\nvelocity = \"zero_gradient\"\npressure = \"fixed\"\n[physics]\n"
    };
    format!(
        "[mesh]\nsource = \"file\"\nfile = \"{mesh}\"\n{ends}nu = 0.01\nrho = 1.0\n{}{solver}",
        common(600, 1e-8)
    )
}

/// What all cases have; ends within the table of the solver.
fn common(iterations: usize, target: f64) -> String {
    let mut text = "[initial]\nvelocity = [1.0, 0.0, 0.0]\n[boundaries.ymin]\nvelocity = \"fixed\"\n".to_string();
    for side in ["ymax", "zmin", "zmax"] {
        text += &format!("[boundaries.{side}]\nvelocity = \"symmetry\"\n");
    }
    text + &format!(
        "[solver]\nalgorithm = \"simplec\"\nconvection = \"linear_upwind\"\nmax_iterations = {iterations}\n\
         tolerance_u = {target:e}\ntolerance_p = {target:e}\n"
    )
}

/// Runs as `rcfd run` does; the state, all that the run said, and the simulation.
fn drive(text: &str) -> (String, String, Simulation) {
    let case = Case::parse_toml(text).unwrap_or_else(|d| panic!("{d:#?}\n{text}"));
    let sim = Mutex::new(Simulation::new(&case).unwrap_or_else(|d| panic!("{d:#?}")));
    let mut said = String::new();
    let out = runctl::drive(&sim, &RunOptions::default(), &|| false, &mut |e| {
        if e["event"] == "warning" {
            said += &format!("{e}\n");
        }
    });
    said += &out.reason;
    println!("   {} after {}: {said}", out.state, out.iterations);
    (out.state.to_string(), said, sim.into_inner().unwrap())
}

fn names_the_cure(said: &str) -> bool {
    said.contains("along z") && said.contains("solver.residual_norm")
}

#[test]
#[cfg_attr(debug_assertions, ignore = "heavy: a pipe with a resolved wall, run in release")]
fn g1_g2_a_settled_flow_is_not_called_grown() {
    let dir = Dir::new("G1");
    let layers = Grading::WallLayers {
        first: 7.8e-4,
        growth: 1.15,
        layers: 28,
        both: false,
    };
    let mesh = dir.mesh(wedge(20.0, [100, 36], layers, 7.0));
    let text = format!(
        "[mesh]\nsource = \"file\"\nfile = \"{mesh}\"\n[physics]\nnu = 2e-5\nrho = 1.0\n[turbulence]\nmodel = \"k_omega_sst\"\n\
         [boundaries.xmin]\nvelocity = \"fixed\"\nvelocity_value = [1.0, 0.0, 0.0]\n\
         turbulence_spec = \"intensity_viscosity_ratio\"\nturbulence_intensity = 0.05\nturbulence_viscosity_ratio = 50.0\n\
         [boundaries.xmax]\nvelocity = \"zero_gradient\"\npressure = \"fixed\"\n{}alpha_u = 0.8\n\
         velocity_correction = \"face_flux\"\n",
        common(600, 1e-6)
    );
    let (_, said, sim) = drive(&text);
    let res = &sim.monitors.get("res_u").expect("the residual is recorded").y;
    let (low, least) = res
        .iter()
        .enumerate()
        .fold((0, f64::INFINITY), |m, (i, &r)| if r < m.1 { (i, r) } else { m });
    let most = res[low..].iter().copied().fold(0.0, f64::max);
    println!(
        "G2 res_u from {least:.2e} at {} up to {most:.2e}, limit more than 10 times",
        low + 1
    );
    assert!(most > 10.0 * least, "no case: {least} {most}");
    assert!(sim.residual_growth().is_none() && !said.contains("has grown"), "{said}");
    assert!(names_the_cure(&said), "{said}");
}

/// N1 and N2, or both for periodic ends (N3).
fn says_what_helps(tag: &str, periodic: bool) {
    let dir = Dir::new(tag);
    let mesh = dir.mesh(wedge(2.0, [20, 10], Grading::Uniform, 0.0));
    let (state, said, stalled) = drive(&laminar(&mesh, periodic, ""));
    assert_eq!(state, "not_converged");
    assert!(names_the_cure(&said) && !said.contains("flow_abs_tol"), "{said}");
    let (state, said, settled) = drive(&laminar(&mesh, periodic, BALANCE));
    assert_eq!(state, "converged");
    assert!(!said.contains("along z"), "{said}");
    let (a, b) = (&stalled.velocity().values, &settled.velocity().values);
    let (mut off, mut top) = (0.0_f64, 0.0_f64);
    for (x, y) in a.iter().flatten().zip(b.iter().flatten()) {
        off = off.max((x - y).abs());
        top = top.max(x.abs());
    }
    println!("{tag} velocity off by {:.2e}, limit 1e-6", off / top);
    assert!(off <= 1e-6 * top, "{off} {top}");
}

#[test]
fn n1_n2_a_stalled_wedge_names_the_key_that_helps() {
    says_what_helps("N1", false);
}

#[test]
fn n3_and_so_does_a_periodic_one() {
    says_what_helps("N3", true);
}
