//! ADR 1648 (F-1542): K1 and K2, a closed volume cut by planes along the axes and closed there, against exact geometry.

use rcfd_core::vec3::norm;
use rcfd_mesh::surface::{box_surface, icosphere, TriSurface};
use rcfd_mesh::surface_cut::cut_at_planes;
use rcfd_mesh::surface_volume::surface_faults;

/// The tag of the first cap; the surface has 0.
const FIRST: u32 = 1;

fn cut(s: &TriSurface, planes: &[(usize, f64)]) -> TriSurface {
    let (c, _) = cut_at_planes(s, planes, FIRST, 0.2, 1e-6).unwrap();
    assert!(surface_faults(&c).is_empty(), "{planes:?}: {:?}", surface_faults(&c));
    // every cap lies in its plane and points away from what is kept
    for i in 0..c.n_tris() {
        if let Some(&(side, plane)) = (c.tags[i] as usize).checked_sub(1).and_then(|p| planes.get(p)) {
            let away = c.tri_area_vector(i)[side / 2] * if side % 2 == 0 { -1.0 } else { 1.0 };
            assert!(away > 0.0 && c.tri_points(i).iter().all(|p| p[side / 2] == plane));
        }
    }
    c
}

fn cap(s: &TriSurface, tag: u32) -> f64 {
    let of = |i: usize| {
        if s.tags[i] == tag {
            norm(s.tri_area_vector(i))
        } else {
            0.0
        }
    };
    (0..s.n_tris()).map(of).sum()
}

fn near(got: f64, exact: f64) {
    assert!((got / exact - 1.0).abs() <= 1e-12, "{got} {exact}");
}

/// K1: a duct of 2 x 1 x 1 m at x = 0.7, y = 0.4 and z = 0.55.
#[test]
fn k1_a_duct_is_cut_at_one_two_and_three_planes() {
    let duct = box_surface([0.0; 3], [2.0, 1.0, 1.0], [4, 2, 2]);
    let (at, size) = ([0.7, 0.4, 0.55], [2.0, 1.0, 1.0]);
    for sides in 0..8usize {
        let planes = [0, 1, 2].map(|k| (2 * k + (sides >> k & 1), at[k]));
        let kept = [0, 1, 2].map(|k| if sides >> k & 1 == 0 { size[k] - at[k] } else { at[k] });
        for n in 1..=3 {
            let c = cut(&duct, &planes[..n]);
            let long = [0, 1, 2].map(|k| if k < n { kept[k] } else { size[k] });
            println!("K1 {:?}: volume {}", &planes[..n], c.enclosed_volume());
            near(c.enclosed_volume(), long[0] * long[1] * long[2]);
            for k in 0..n {
                near(cap(&c, FIRST + k as u32), long[(k + 1) % 3] * long[(k + 2) % 3]);
            }
        }
    }
}

/// K2: a hollow sphere: each plane cuts a ring, and the two sides of a plane make the whole.
#[test]
fn k2_the_two_sides_of_a_plane_make_the_whole() {
    let mut ball = icosphere(0.5, 3);
    let mut hole = icosphere(0.3, 3);
    hole.flip_all();
    ball.append(&hole);
    // through the centre, where vertices and edges lie in the planes, and beside it
    for at in [0.0, 0.0371, 0.35] {
        let mut whole = ball.enclosed_volume();
        let mut s = ball.clone();
        for k in 0..3 {
            let (above, below) = (cut(&s, &[(2 * k, at)]), cut(&s, &[(2 * k + 1, at)]));
            let both = above.enclosed_volume() + below.enclosed_volume();
            println!("K2 at {at}, direction {k}: {both} of {whole}");
            near(both, whole);
            near(cap(&above, FIRST), cap(&below, FIRST));
            // on with the larger side, its cap a part of the surface
            s = below;
            s.set_tag(0);
            whole = s.enclosed_volume();
        }
        if at == 0.0 {
            assert!((whole / ball.enclosed_volume() - 0.125).abs() <= 1e-12);
        }
    }
}
