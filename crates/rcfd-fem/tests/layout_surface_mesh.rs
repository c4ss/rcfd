//! F-1663 (ADR 1745, amendment 8): the smooth surface of a layout can be meshed as it is. S9: a part with a round bore and
//! an L-shaped one, with two edge lengths; S10: a surface that meshed before keeps its mesh.

use rcfd_core::vec3::{scale, Vec3};
use rcfd_fem::layout::surface::PartSurface;
use rcfd_fem::layout::{Grid, Keep, Layout, LoadCase, Options, Problem};
use rcfd_mesh::surface_remesh::SizeField;
use rcfd_mesh::surface_volume::{volume_mesh, Volume, VolumeOptions};

const MM: f64 = 1.0e-3;

/// A plate of `n` cells of 1 mm, cut out by a force of 1 kN down on its far end; the places are in mm.
struct Part {
    n: [usize; 3],
    empty: fn(Vec3) -> bool,
    held: fn(Vec3) -> bool,
    loaded: fn(Vec3) -> bool,
}

fn from_bore(p: Vec3) -> f64 {
    (p[0] - 10.0).hypot(p[1] - 12.0)
}

const ON_A_BOLT: Part = Part {
    n: [48, 24, 8],
    empty: |p| from_bore(p) <= 4.5,
    held: |p| (4.0..=5.2).contains(&from_bore(p)),
    loaded: |p| p[0] > 47.9 && (9.9..14.1).contains(&p[1]),
};

const L_SHAPED: Part = Part {
    n: [48, 48, 8],
    empty: |p| p[0] >= 20.0 && p[1] >= 20.0,
    held: |p| p[1] > 47.9 && p[0] < 20.1,
    loaded: |p| p[0] > 47.9 && (11.9..16.1).contains(&p[1]),
};

const BEAM: Part = Part {
    n: [24, 12, 12],
    empty: |_| false,
    held: |p| p[0] < 0.1,
    loaded: |p| p[0] > 23.9 && p[1] < 0.1,
};

fn surface(part: &Part) -> PartSurface {
    let grid = Grid {
        n: part.n,
        cell: [MM; 3],
        origin: [0.0; 3],
    };
    let rule = |p: Vec3| match (part.empty)(scale(p, 1.0 / MM)) {
        true => Keep::Empty,
        false => Keep::Design,
    };
    let nodes = |has: fn(Vec3) -> bool| -> Vec<usize> {
        let at = |n: usize| scale(grid.node_place(n), 1.0 / MM);
        (0..grid.nodes()).filter(|&n| has(at(n))).collect()
    };
    let (hold, load) = (nodes(part.held), nodes(part.loaded));
    let mut held = vec![false; 3 * grid.nodes()];
    hold.iter().for_each(|&n| held[3 * n..3 * n + 3].fill(true));
    let mut force = vec![0.0; 3 * grid.nodes()];
    load.iter()
        .for_each(|&n| force[3 * n + 1] = -1000.0 / load.len() as f64);
    let problem = Problem {
        grid,
        keep: (0..grid.cells()).map(|c| rule(grid.centre(c))).collect(),
        held,
        cases: vec![LoadCase { weight: 1.0, force }],
        youngs_modulus: 200.0e9,
        poisson_ratio: 0.3,
        volume_share: 0.4,
        smallest_wall: 4.0 * MM,
    };
    let options = Options {
        rounds: 60,
        ..Options::default()
    };
    let layout = Layout::new(problem, options).unwrap();
    let mut state = layout.start();
    for _ in 0..60 {
        layout.round(&mut state).unwrap();
    }
    let end = layout.finish(&state).unwrap();
    let sets = [("hold".to_string(), hold), ("load".to_string(), load)];
    layout.surface(&end.densities, &sets, Some(&rule)).unwrap()
}

fn mesh(s: &PartSurface, edge: f64, nearly_flat: Option<f64>) -> rcfd_core::Result<Volume> {
    let names = (0..).zip(s.regions.iter().cloned()).collect();
    let mut opt = VolumeOptions::new(SizeField::Uniform(edge * MM));
    opt.tet.nearly_flat = nearly_flat.unwrap_or(opt.tet.nearly_flat);
    volume_mesh(&s.surface, &names, &opt)
}

fn meshes(part: &Part) {
    let s = surface(part);
    for edge in [1.0, 0.7] {
        let v = mesh(&s, edge, None).unwrap_or_else(|e| panic!("S9 edges of {edge}: {e}"));
        let volume = v.mesh.cell_volumes().iter().sum::<f64>();
        println!(
            "S9 edges of {edge}: {} cells, {} edges turned, {} points added on the surface, volume off by {:.2e}",
            v.mesh.n_cells(),
            v.tet.edges_turned,
            v.tet.steiner_surface,
            volume / s.volume - 1.0
        );
        assert!((volume / s.volume - 1.0).abs() < 0.01, "S9 volume");
        let missing = |r: &&String| !v.mesh.patches().iter().any(|p| p.name == **r && p.size > 0);
        assert_eq!(s.regions.iter().find(missing), None, "S9 a region without a patch");
    }
}

#[test]
fn s9_a_part_with_a_bore() {
    meshes(&ON_A_BOLT);
}

#[test]
fn s9_an_l_shaped_part() {
    meshes(&L_SHAPED);
}

#[test]
fn s10_what_meshed_before_stays() {
    let s = surface(&BEAM);
    let [with, without] = [None, Some(0.0)].map(|a| mesh(&s, 1.0, a).unwrap());
    println!(
        "S10 {} cells, {} edges turned",
        with.mesh.n_cells(),
        with.tet.edges_turned
    );
    assert_eq!(with.tet, without.tet, "S10 the counters");
    assert_eq!(with.tet.edges_turned, 0, "S10 edges turned");
    assert!(with.mesh.points() == without.mesh.points(), "S10 the points");
    assert_eq!(with.mesh.n_cells(), without.mesh.n_cells(), "S10 the cells");
}
