//! F-1761, run only: the production of a held log profile with the gradient of the turbulence models and with the other
//! gradients of the code, by class of cell.
use rcfd_core::vec3::{self, Vec3};
use rcfd_fv::bc::{FixedValue, Profile};
use rcfd_fv::gradient::{green_gauss, least_squares, node_green_gauss, NodeStencil};
use rcfd_fv::{FvGeometry, VectorField};
use std::sync::Arc;

const NU: f64 = 5e-4;
const K: f64 = 0.41;

fn u_of(y: f64) -> f64 {
    (y.min(1.0 - y) / NU).ln() / K + 5.2
}

#[test]
fn production_of_a_held_profile() {
    for name in ["free_8", "free_16", "free_24", "split_8"] {
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(format!("../../diag/{name}.msh"));
        let mesh = rcfd_io::read_msh_file(path).unwrap();
        let g = Arc::new(FvGeometry::new(Arc::new(mesh)).unwrap().with_point_fit());
        let m = &g.mesh;
        let (cc, fc, vol, n) = (m.cell_centres(), m.face_centres(), m.cell_volumes(), g.n_cells());
        // a linear field first, with its own values on every side
        let slope: Vec3 = [0.3, -1.1, 0.7];
        let run = |cell: &dyn Fn(Vec3) -> f64, side: &dyn Fn(&str, usize) -> f64| -> Vec<(&'static str, Vec<Vec3>)> {
            let mut u = VectorField::from_fn("U", &g, |x| [cell(x), 0.0, 0.0]);
            for p in m.patches() {
                let v = p.faces().map(|f| [side(&p.name, f), 0.0, 0.0]).collect();
                u.set_bc(&g, &p.name, Box::new(FixedValue(Profile::PerFace(v)))).unwrap();
            }
            let model: Vec<Vec3> = rcfd_turb::les::velocity_gradients(&g, &u).iter().map(|t| t[0]).collect();
            let c: Vec<f64> = u.values.iter().map(|v| v[0]).collect();
            let b: Vec<f64> = u.boundary_values(&g).iter().map(|v| v[0]).collect();
            vec![
                ("code", model),
                ("gg+1", green_gauss(&g, &c, &b, 1)),
                ("gg+2", green_gauss(&g, &c, &b, 2)),
                ("gg+5", green_gauss(&g, &c, &b, 5)),
                ("gg+20", green_gauss(&g, &c, &b, 20)),
                ("node", node_green_gauss(&g, &NodeStencil::new(&g), &c, &b)),
                ("lsq", least_squares(&g, &c, &b)),
                ("points", g.point_fit.as_ref().unwrap().gradient(&g, &c, &b, &[])),
            ]
        };
        let line = |x: Vec3| vec3::dot(slope, x);
        for (what, gr) in run(&line, &|_, f| line(fc[f])) {
            let off = gr.iter().map(|s| vec3::norm(vec3::sub(*s, slope))).fold(0.0, f64::max) / vec3::norm(slope);
            println!("LINEAR {name} {what}: off by {off:.2e}");
        }
        let on_wall = |p: usize| m.points()[p][1] < 1e-9 || m.points()[p][1] > 1.0 - 1e-9;
        let wall_face = |f: usize| m.face_points(f).iter().all(|&p| on_wall(p));
        let class = |c: usize| {
            if m.cell_faces(c).iter().any(|&f| f >= g.n_internal && wall_face(f)) {
                0
            } else if m.cell_faces(c).iter().any(|&f| m.face_points(f).iter().any(|&p| on_wall(p))) {
                1
            } else {
                2
            }
        };
        let d = |c: usize| cc[c][1].min(1.0 - cc[c][1]);
        let own = m.owner();
        let side = |p: &str, f: usize| match p {
            "ymin" | "ymax" => 0.0,
            "zmin" | "zmax" => u_of(cc[own[f]][1]),
            _ => u_of(fc[f][1]),
        };
        for (what, gr) in run(&|x| u_of(x[1]), &side) {
            let mut s = [[0.0; 3]; 3];
            for c in (0..n).filter(|&c| d(c) < 0.45) {
                let (k, nt, e) = (class(c), K * d(c) * (1.0 - d(c)), 1.0 / (K * d(c)));
                s[k][0] += vol[c] * nt * vec3::dot(gr[c], gr[c]);
                s[k][1] += vol[c] * nt * e * e;
                // the component across the channel alone: what is not spread by the other two
                s[k][2] += vol[c] * nt * gr[c][1] * gr[c][1];
            }
            let r = s.map(|s| format!("{:.3} ({:.3})", s[0] / s[1], s[2] / s[1]));
            println!("HELD {name} {what}: face on wall {}, edge {}, inside {}", r[0], r[1], r[2]);
        }
    }
}
