//! F-1788 (ADR 1844, amendment 9, S16): layers never move a wall. The shape is the L-shaped part of ADR 1745 S9, a smooth
//! surface that the mesher fills without layers only by turning edges between nearly flat triangles, which moves it.

use rcfd_core::vec3::{norm, scale, sub, Vec3};
use rcfd_fem::layout::surface::{PartSurface, FREE};
use rcfd_fem::layout::{Grid, Keep, Layout, LoadCase, Options, Problem};
use rcfd_mesh::boundary_layers::WallLayers;
use rcfd_mesh::surface_remesh::{SizeField, SurfaceQuery};
use rcfd_mesh::surface_volume::{volume_mesh, Volume, VolumeOptions};

const MM: f64 = 1.0e-3;
/// Far above the rounding of the coordinates, far below what a turned edge moves.
const STAYS: f64 = 1e-10;

fn empty(p: Vec3) -> bool {
    p[0] >= 20.0 && p[1] >= 20.0
}

fn held_at(p: Vec3) -> bool {
    p[1] > 47.9 && p[0] < 20.1
}

fn loaded_at(p: Vec3) -> bool {
    p[0] > 47.9 && (11.9..16.1).contains(&p[1])
}

/// The part that `layout_surface_mesh.rs` has for S9 of ADR 1745.
fn l_shaped() -> PartSurface {
    let grid = Grid {
        n: [48, 48, 8],
        cell: [MM; 3],
        origin: [0.0; 3],
    };
    let rule = |p: Vec3| match empty(scale(p, 1.0 / MM)) {
        true => Keep::Empty,
        false => Keep::Design,
    };
    let nodes = |has: fn(Vec3) -> bool| -> Vec<usize> {
        let at = |n: usize| scale(grid.node_place(n), 1.0 / MM);
        (0..grid.nodes()).filter(|&n| has(at(n))).collect()
    };
    let (hold, load) = (nodes(held_at), nodes(loaded_at));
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

/// The mesh with edges of 1 mm, and three layers on `walls`; `whole`: a place without layers refuses it.
fn mesh(s: &PartSurface, walls: &[&str], whole: bool) -> rcfd_core::Result<Volume> {
    let names = (0..).zip(s.regions.iter().cloned()).collect();
    let mut opt = VolumeOptions::new(SizeField::Uniform(MM));
    let layers = WallLayers {
        first: 0.02 * MM,
        growth: 1.2,
        count: 3,
    };
    opt.layers = walls.iter().map(|w| (w.to_string(), layers)).collect();
    if whole {
        opt.whole = walls.iter().map(|w| w.to_string()).collect();
    }
    volume_mesh(&s.surface, &names, &opt)
}

/// The largest distance of the middle of a boundary face from the surface that was to be filled.
fn moved(v: &Volume) -> f64 {
    let on = SurfaceQuery::new(&v.surface);
    let faces = v.mesh.n_internal_faces()..v.mesh.face_centres().len();
    faces
        .map(|f| v.mesh.face_centres()[f])
        .map(|c| norm(sub(c, on.closest(c).0)))
        .fold(0.0, f64::max)
}

#[test]
fn s16_layers_never_move_a_wall() {
    let s = l_shaped();
    let without = mesh(&s, &[], false).unwrap();
    let off = moved(&without);
    println!(
        "S16 without layers: {} edges turned, moved by {off:.2e} m",
        without.tet.edges_turned
    );
    // else the shape shows nothing
    assert!(without.tet.edges_turned > 0 && off > 1e3 * STAYS, "S16 the shape");

    let cases: [(&[&str], bool); 4] = [
        (&["hold"], false),
        (&[FREE], false),
        (&[FREE], true),
        (&["hold", FREE], true),
    ];
    for (walls, whole) in cases {
        match mesh(&s, walls, whole) {
            Ok(v) => {
                let off = moved(&v);
                println!(
                    "S16 {walls:?} whole {whole}: {} cells, {} edges turned, moved by {off:.2e} m",
                    v.mesh.n_cells(),
                    v.tet.edges_turned
                );
                assert!(
                    v.layers.is_some() && v.tet.edges_turned == 0 && off <= STAYS,
                    "S16 {walls:?}"
                );
            }
            Err(e) => {
                println!("S16 {walls:?} whole {whole}: {e}");
                assert!(e.to_string().contains("layers: "), "S16 {walls:?}: {e}");
            }
        }
    }
}
