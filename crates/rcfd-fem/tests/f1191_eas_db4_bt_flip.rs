//! F-1191 (ADR 1143, C-eas): the solve of RB0 of F-844 (`si_eas_local_update_f844.rs`, ADR 0725) and of NCB of F-739
//! (`si_eas_hg7.rs`, ADR 0658), one solve: rule L of the incompatible Hex8 with the backtracking of the mode update alone
//! on DB4 (the `8^3` block at `0.25 h`, seed `0xF719_0008`), punch 0.1, 10 steps, no line search. Printed on any
//! platform with every attempt of the driver (load factors, outcome, the digest of every iterate's bits, the residuals of
//! a converged increment): at 4 threads, at 1 thread, the default P, and four perturbations of one unit in the last place
//! (the punch depth and Poisson's ratio, up and down). The helpers are copies of those tests' (existing tests are not
//! edited). It asserts only that the mesh moves its 343 interior nodes.

use rcfd_core::vec3::Vec3;
use rcfd_fem::builders::{hex_box, BOX_FACES};
use rcfd_fem::material::HyperelasticEnergy;
use rcfd_fem::nl_incompatible::IncompatibleStabilisation;
use rcfd_fem::nonlinear::{solve, solve_with, Contribution, DriverExtensions, LoadStep, NewtonOptions, StepControl};
use rcfd_fem::{BlockProperty, Constraint, Material, SolidFormulation, SolidMesh, SolidModel};
use std::cell::RefCell;
use std::collections::BTreeSet;

const MU: f64 = 1.0e6;
const NU: f64 = 0.49;
const DELTA: f64 = 0.1;

fn fnv(bits: impl Iterator<Item = u64>) -> u64 {
    let mut h = 0xcbf2_9ce4_8422_2325u64;
    for x in bits {
        for b in x.to_le_bytes() {
            h ^= b as u64;
            h = h.wrapping_mul(0x100_0000_01b3);
        }
    }
    h
}

/// SplitMix64 from a seed (as both tests).
struct Rng(u64);

impl Rng {
    fn uniform(&mut self) -> f64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^= z >> 31;
        (z >> 11) as f64 * (1.0 / (1u64 << 53) as f64)
    }
}

fn nodes_where(mesh: &SolidMesh, set: &str, keep: impl Fn(&Vec3) -> bool) -> Vec<usize> {
    mesh.node_set(set)
        .unwrap()
        .iter()
        .copied()
        .filter(|&n| keep(&mesh.nodes()[n]))
        .collect()
}

/// DB4: `block_mesh_checked(8, 0.25, 0xF719_0008)` of F-844 (= `block_mesh` of F-739); the mesh and the moved nodes.
fn db4() -> (SolidMesh, usize) {
    let (n, amp, seed) = (8, 0.25, 0xF719_0008u64);
    let mut mesh = hex_box([0.0; 3], [1.0, 1.0, 1.0], [n, n, n]).unwrap();
    let tol = 1e-9;
    let punch = nodes_where(&mesh, "zmax", |p| p[0] <= 0.5 + tol && p[1] <= 0.5 + tol);
    let corner = nodes_where(&mesh, "zmax", |p| (p[0] - 1.0).abs() < tol && (p[1] - 1.0).abs() < tol);
    mesh.add_node_set("punch", punch).unwrap();
    mesh.add_node_set("corner", corner).unwrap();
    let mut boundary = BTreeSet::new();
    for f in BOX_FACES {
        boundary.extend(mesh.node_set(f).unwrap().iter().copied());
    }
    let mut rng = Rng(seed);
    let h = 1.0 / n as f64;
    let mut nodes = mesh.nodes().to_vec();
    let mut moved = 0;
    for (i, p) in nodes.iter_mut().enumerate() {
        if !boundary.contains(&i) {
            moved += 1;
            for v in p.iter_mut() {
                *v += amp * h * (2.0 * rng.uniform() - 1.0);
            }
        }
    }
    let mut out = SolidMesh::new(nodes).unwrap();
    for b in mesh.blocks() {
        out.add_block(b.kind(), b.connectivity().to_vec()).unwrap();
    }
    for name in mesh.node_set_names() {
        out.add_node_set(name, mesh.node_set(name).unwrap().to_vec()).unwrap();
    }
    for name in mesh.element_set_names() {
        out.add_element_set(name, mesh.element_set(name).unwrap().to_vec())
            .unwrap();
    }
    for name in mesh.surface_set_names() {
        out.add_surface_set(name, mesh.surface_set(name).unwrap().to_vec())
            .unwrap();
    }
    (out, moved)
}

/// Rule L with the backtracking alone (`bt`) or the default P, neo-Hookean at `nu`, the punch at `delta`.
fn model(mesh: &SolidMesh, bt: bool, nu: f64, delta: f64) -> SolidModel {
    let mut mesh = mesh.clone();
    mesh.set_block_property(0, BlockProperty::solid(SolidFormulation::Incompatible))
        .unwrap();
    let mut m = SolidModel::new(mesh);
    m.set_incompatible_stabilisation(IncompatibleStabilisation::LinearStress);
    m.set_incompatible_mode_warm_start(false);
    m.set_incompatible_mode_backtracking(bt);
    m.set_incompatible_mode_trust_region(false);
    let kappa = 2.0 * MU * (1.0 + nu) / (3.0 * (1.0 - 2.0 * nu));
    m.add_material(
        "all",
        Material::hyperelastic(HyperelasticEnergy::neo_hookean(MU, kappa).unwrap(), 1000.0).unwrap(),
    )
    .unwrap();
    for (set, comp, value) in [
        ("xmin", 0, 0.0),
        ("xmax", 0, 0.0),
        ("ymin", 1, 0.0),
        ("ymax", 1, 0.0),
        ("zmin", 2, 0.0),
        ("punch", 2, -delta),
    ] {
        m.add_constraint(Constraint::displacement(set, comp, value)).unwrap();
    }
    m
}

struct Attempt {
    committed: f64,
    attempted: f64,
    step: usize,
    halvings: usize,
    converged: Option<bool>,
    digests: Vec<u64>,
    residuals: Vec<f64>,
}

#[derive(Default)]
struct Log(Vec<Attempt>);

struct Watch<'a>(&'a RefCell<Log>);

impl StepControl for Watch<'_> {
    fn name(&self) -> &str {
        "f1191 watch"
    }
    fn load_factor(&mut self, committed: f64, proposed: f64, step: usize, halvings: usize) -> rcfd_fem::Result<f64> {
        self.0.borrow_mut().0.push(Attempt {
            committed,
            attempted: proposed,
            step,
            halvings,
            converged: None,
            digests: Vec::new(),
            residuals: Vec::new(),
        });
        Ok(proposed)
    }
    fn converged(&mut self, increment: &LoadStep) {
        if let Some(a) = self.0.borrow_mut().0.last_mut() {
            a.converged = Some(true);
            a.residuals = increment.residuals.clone();
        }
    }
    fn failed(&mut self, _committed: f64, _attempted: f64) {
        if let Some(a) = self.0.borrow_mut().0.last_mut() {
            a.converged = Some(false);
        }
    }
}

struct Observer<'a>(&'a RefCell<Log>);

impl Contribution for Observer<'_> {
    fn name(&self) -> &str {
        "f1191 observer"
    }
    fn add(
        &self,
        u: &[f64],
        _load_factor: f64,
        _force: &mut [f64],
        _tangent: &mut Vec<(usize, usize, f64)>,
    ) -> rcfd_fem::Result<()> {
        if let Some(a) = self.0.borrow_mut().0.last_mut() {
            if a.converged.is_none() {
                a.digests.push(fnv(u.iter().map(|x| x.to_bits())));
            }
        }
        Ok(())
    }
    fn add_trial_force(&self, _u: &[f64], _load_factor: f64, _force: &mut [f64]) -> rcfd_fem::Result<()> {
        Ok(())
    }
}

/// The observed solve, printed: the outcome and every attempt.
fn observed(tag: &str, m: &SolidModel, threads: usize, full: bool) -> String {
    let log = RefCell::new(Log::default());
    let obs = Observer(&log);
    let mut watch = Watch(&log);
    let out = solve_with(
        m,
        &[],
        &[],
        &NewtonOptions::new(10).threads(threads),
        DriverExtensions {
            contributions: vec![&obs],
            step_control: Some(&mut watch),
        },
    );
    let outcome = match &out {
        Ok(r) => format!(
            "passes: increments {}, halved {}, halvings {}, Newton iterations {}",
            r.steps.len(),
            r.steps.iter().filter(|s| s.halvings > 0).count(),
            r.steps.iter().map(|s| s.halvings).sum::<usize>(),
            r.steps
                .iter()
                .map(|s| s.residuals.len().saturating_sub(1))
                .sum::<usize>()
        ),
        Err(e) => format!("fails: {e}"),
    };
    println!("C-eas {tag}: {outcome}");
    let log = log.into_inner();
    let all = fnv(log.0.iter().flat_map(|a| a.digests.iter().copied()));
    println!(
        "C-eas {tag}: {} attempts, digest of all iterates {all:#018x}",
        log.0.len()
    );
    if full {
        for (k, a) in log.0.iter().enumerate() {
            let d: Vec<String> = a.digests.iter().map(|d| format!("{d:016x}")).collect();
            let r: Vec<String> = a.residuals.iter().map(|x| format!("{x:.17e}")).collect();
            println!(
                "C-eas {tag} attempt {k}: step {} halvings {} load factor {:.17e} -> {:.17e} {} iterates {} [{}] residuals [{}]",
                a.step,
                a.halvings,
                a.committed,
                a.attempted,
                match a.converged {
                    Some(true) => "converged",
                    Some(false) => "FAILED",
                    None => "open",
                },
                a.digests.len(),
                d.join(" "),
                r.join(" ")
            );
        }
    }
    outcome
}

#[test]
fn bt_on_db4_at_four_and_one_thread() {
    let (mesh, moved) = db4();
    assert_eq!(moved, 343);
    let digest = fnv(mesh.nodes().iter().flat_map(|p| p.iter().map(|x| x.to_bits())));
    println!("C-eas DB4 node digest {digest:#018x}, moved {moved}");
    let m = model(&mesh, true, NU, DELTA);
    observed("BT 4 threads", &m, 4, true);
    observed("BT 1 thread", &m, 1, true);
    // the solve exactly as the two tests call it, without the observer
    match solve(&m, &[], &[], &NewtonOptions::new(10).threads(4).line_search(false)) {
        Ok(r) => println!("C-eas BT plain solve: passes, increments {}", r.steps.len()),
        Err(e) => println!("C-eas BT plain solve: fails: {e}"),
    }
}

#[test]
fn p_on_db4() {
    let (mesh, _) = db4();
    observed("P 4 threads", &model(&mesh, false, NU, DELTA), 4, true);
}

#[test]
fn bt_on_db4_under_four_last_place_perturbations() {
    let (mesh, _) = db4();
    let base = observed("BT unperturbed", &model(&mesh, true, NU, DELTA), 4, false);
    let mut flips = 0;
    for (tag, nu, delta) in [
        ("delta next_up", NU, DELTA.next_up()),
        ("delta next_down", NU, DELTA.next_down()),
        ("nu next_up", NU.next_up(), DELTA),
        ("nu next_down", NU.next_down(), DELTA),
    ] {
        let o = observed(&format!("BT {tag}"), &model(&mesh, true, nu, delta), 4, false);
        // ADR 1143: the outcome is passes, or fails naming an element (`fails: element <e>: ...`)
        let element = |s: &str| s.split(':').nth(1).map(str::to_string);
        let same = match (o.starts_with("passes"), base.starts_with("passes")) {
            (true, true) => true,
            (false, false) => element(&o) == element(&base),
            _ => false,
        };
        flips += !same as usize;
        println!("C-eas BT {tag}: {}", if same { "same outcome" } else { "FLIPS" });
    }
    println!("C-eas BT flips {flips} of 4");
}
