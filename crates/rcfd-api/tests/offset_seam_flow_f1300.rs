// ADR 1368: the record of this file, the primary ADR of its tests.
//! F-1300 (ADR 1368): rows S1, S2 and P2 of `offset_seam_f1300.rs`, in a file of their own because they are the two that solve a
//! flow (addendum 2). A uniform flow and a solid-body swirl on the same blade with matching seams and with an offset of nine
//! nodes; the two offsets run side by side.

use rcfd_api::case::Case;
use rcfd_api::sim::Simulation;
use rcfd_mesh::fan::AxialFan;
use rcfd_mesh::fan_cgrid::{build_cgrid_mesh_with, CGridOptions, CGridSpec};
use rcfd_mesh::fan_design::ComputerFan;
use rcfd_mesh::fan_mesh::FirstCell;
use rcfd_mesh::fan_offset::build_with_offset;
use rcfd_mesh::quality::check_mesh;
use rcfd_mesh::Mesh;

#[path = "offset_seam_common/mod.rs"]
mod common;
use common::{norm, pairs, sub, turn, write_native, V3};

/// The empty passage of the test blade: the default fan with 30, 35 and 40 degrees of stagger, on small counts.
fn test_passage() -> (AxialFan, CGridSpec) {
    let mut fan = ComputerFan::default().axial_fan(0, 0.03, 0.04);
    for (s, deg) in fan.stations.iter_mut().zip([30.0_f64, 35.0, 40.0]) {
        s.stagger = deg.to_radians();
    }
    let spec = CGridSpec {
        n_up: 8,
        n_chord: 24,
        n_down: 12,
        n_side: 10,
        n_nose: 4,
        n_core: 2,
        n_span: 14,
        n_gap: 7,
        n_bl: 2,
        growth: 1.2,
        first_cell: FirstCell::Height(2e-4),
        front_gap: 0.3,
        include_blade: false,
    };
    (fan, spec)
}

/// The offsets of rows S: a matching seam and nine nodes.
const OFFSETS: [usize; 2] = [0, 9];

/// `run` on both offsets at once; the line that each returns is printed in the order of the offsets.
fn side_by_side<T: Send>(run: impl Fn(usize) -> (String, T) + Sync) -> [T; 2] {
    std::thread::scope(|s| {
        OFFSETS
            .map(|offset| {
                let run = &run;
                s.spawn(move || run(offset))
            })
            .map(|t| {
                let (line, value) = t.join().expect("both offsets run");
                println!("{line}");
                value
            })
    })
}

/// A flow case on the test passage with `offset` nodes, through a native mesh file.
fn flow(offset: usize, tail: &str) -> Simulation {
    let (fan, spec) = test_passage();
    let g = build_with_offset(&fan, &spec, offset).unwrap_or_else(|e| panic!("{e:?}"));
    flow_on(g.mesh, &format!("offset {offset}"), tail)
}

/// A flow case on `mesh`, through a native mesh file.
fn flow_on(mesh: Mesh, name: &str, tail: &str) -> Simulation {
    let r = check_mesh(&mesh);
    println!(
        "S {name}: {} cells, non-orthogonality {:.2}, skewness {:.3}",
        r.n_cells, r.max_non_orthogonality, r.max_skewness
    );
    let file = std::env::temp_dir().join(format!(
        "rcfd_f1300_{}_{}_{}.rcfdmesh",
        std::process::id(),
        name.replace(' ', "_"),
        tail.len()
    ));
    write_native(&file, mesh);
    let path = file.to_string_lossy().replace('\\', "/");
    let text = format!("[mesh]\nsource = \"file\"\nfile = \"{path}\"\n[physics]\nnu = 1e-3\nrho = 1.0\n{tail}");
    let case = Case::parse_toml(&text).unwrap_or_else(|e| panic!("{e:?}"));
    let sim = Simulation::new(&case).unwrap_or_else(|e| panic!("{e:?}"));
    std::fs::remove_file(&file).unwrap();
    sim
}

fn solver(iterations: usize) -> String {
    format!("[solver]\nalgorithm = \"simplec\"\nconvection = \"upwind\"\nmax_iterations = {iterations}\ntolerance_u = 1e-11\ntolerance_p = 1e-11\n")
}

/// Largest and root-mean-square distance of the velocity from `exact` at the cell centres.
fn error(sim: &Simulation, exact: impl Fn(V3) -> V3) -> (f64, f64) {
    let [x, y, z] = ["ux", "uy", "uz"].map(|n| sim.field(n).unwrap());
    let centres = sim.geom.mesh.cell_centres();
    let (mut most, mut sum) = (0.0_f64, 0.0);
    for (c, &at) in centres.iter().enumerate() {
        let e = norm(sub([x[c], y[c], z[c]], exact(at)));
        most = most.max(e);
        sum += e * e;
    }
    (most, (sum / centres.len() as f64).sqrt())
}

#[test]
fn s1_a_uniform_flow_crosses_the_offset_seam() {
    let fixed = "velocity = \"fixed\"\nvelocity_value = [0.0, 0.0, 1.0]\n";
    let mut tail = String::from("[initial]\nvelocity = [0.0, 0.0, 1.0]\n");
    for p in ["inlet", "hub", "shroud"] {
        tail += &format!("[boundaries.{p}]\n{fixed}");
    }
    tail += "[boundaries.outlet]\nvelocity = \"zero_gradient\"\npressure = \"fixed\"\n";
    tail += &solver(400);
    let errors = side_by_side(|offset| {
        let mut sim = flow(offset, &tail);
        let n = sim.run(400);
        assert!(sim.failure().is_none(), "{:?}", sim.failure());
        let e = error(&sim, |_| [0.0, 0.0, 1.0]);
        let line = format!(
            "S1 offset {offset}: {n} iterations, error {:.2e} at most, {:.2e} rms",
            e.0, e.1
        );
        (line, e.0)
    });
    assert!(errors.iter().all(|e| *e <= 1e-8), "S1 {errors:?}");
}

/// The swirl of S2: every boundary moves with it.
fn swirl() -> String {
    let mut tail = String::new();
    for p in ["inlet", "outlet", "hub", "shroud"] {
        tail += &format!("[boundaries.{p}]\nvelocity = \"fixed\"\nvelocity_expression_x = \"-20.0 [1/s] * y\"\nvelocity_expression_y = \"20.0 [1/s] * x\"\nvelocity_expression_z = \"0.0 [m/s]\"\n");
    }
    tail + &solver(1500)
}

/// Without a limit (ADR 1368 amendment 2): the swirl of S2 on the same blade with the older matching construction `smoothed`.
#[test]
#[ignore = "information without a limit (ADR 1368 amendment 2)"]
fn a2_the_swirl_on_the_older_matching_construction_is_reported() {
    let (fan, mut spec) = test_passage();
    spec.n_nose = 6;
    let opts = CGridOptions {
        radial_remap: true,
        smoothing: true,
        ..CGridOptions::default()
    };
    match build_cgrid_mesh_with(&fan, &spec, &opts) {
        Err(e) => println!("A2 smoothed: refused, {e:?}"),
        Ok(g) => {
            let mut sim = flow_on(g.mesh, "smoothed", &swirl());
            let n = sim.run(1500);
            let e = error(&sim, |x| [-20.0 * x[1], 20.0 * x[0], 0.0]);
            println!(
                "A2 smoothed: {n} iterations, failure {:?}, error {:.4e} at most, {:.4e} rms (m/s)",
                sim.failure(),
                e.0,
                e.1
            );
        }
    }
}

/// S2 and P2 on the same runs.
#[test]
fn s2_a_solid_body_swirl_is_as_exact_and_its_fluxes_cancel_over_the_pairs() {
    let tail = swirl();
    let sector = test_passage().0.sector_angle();
    let both = side_by_side(|offset| {
        let mut sim = flow(offset, &tail);
        let n = sim.run(1500);
        assert!(sim.failure().is_none(), "{:?}", sim.failure());
        let e = error(&sim, |x| [-20.0 * x[1], 20.0 * x[0], 0.0]);
        // rho = 1: mass flux and rho phi u + p S of every seam face
        let geom = &sim.geom;
        let (phi, first) = (sim.flux(), geom.mesh.n_internal_faces());
        let (u, p) = (
            sim.velocity().boundary_values(geom),
            sim.pressure().boundary_values(geom),
        );
        let momentum = |f: usize| -> V3 {
            let s = geom.mesh.face_area_vectors()[f];
            [0, 1, 2].map(|d| phi[f] * u[f - first][d] + p[f - first] * s[d])
        };
        let (mut mass, mut all_mass, mut force, mut all_force) = (0.0_f64, 0.0, 0.0_f64, 0.0);
        for (f, g, angle) in pairs(geom, sector) {
            let (a, b) = (turn(momentum(f), angle), momentum(g));
            mass = mass.max((phi[f] + phi[g]).abs());
            force = force.max(norm([a[0] + b[0], a[1] + b[1], a[2] + b[2]]));
            all_mass += phi[f].abs() + phi[g].abs();
            all_force += norm(a) + norm(b);
        }
        let line = format!(
            "S2 offset {offset}: {n} iterations, error {:.4e} at most, {:.4e} rms (m/s); P2 worst pair: mass {:.2e}, momentum {:.2e} of the seam's",
            e.0,
            e.1,
            mass / all_mass,
            force / all_force
        );
        assert!(all_mass > 0.0 && all_force > 0.0, "something crosses the seam");
        (line, (e, (mass / all_mass).max(force / all_force)))
    });
    let ([a, b], fluxes) = (both.map(|x| x.0), both.map(|x| x.1));
    println!("S2 ratios {:.3} and {:.3}", b.0 / a.0, b.1 / a.1);
    assert!(fluxes[1] <= 1e-12, "P2 {fluxes:?}");
    assert!(b.0 <= 1.1 * a.0 && b.1 <= 1.1 * a.1, "S2 {a:?} {b:?}");
}
