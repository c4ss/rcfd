//! Diagnosis only, not for main (F-1698, ADR 1783): what a tied node beyond the edge of the master surface does.

use rcfd_core::vec3::Vec3;
use rcfd_fem::builders::{hex_box, tet_box, upgrade_to_tet10};
use rcfd_fem::mpc;
use rcfd_fem::recover::IntegrationPointField;
use rcfd_fem::solve::StaticOptions;
use rcfd_fem::tie::{self, TieMethod, TieOptions, TieReport};
use rcfd_fem::{Constraint, Load, Material, SolidMesh, SolidModel};

struct Out {
    u: Vec<f64>,
    vm: Vec<f64>,
    away: Vec<bool>,
    report: TieReport,
}

fn run(mesh: &SolidMesh, how: &str, method: TieMethod, tolerance: Option<f64>, pull: Vec3) -> Result<Out, String> {
    std::env::set_var("RCFD_F1698", how);
    let mut m = SolidModel::new(mesh.clone());
    for set in ["A.all", "B.all"] {
        m.add_material(set, Material::isotropic_elastic(2e11, 0.3, 7850.0, 0.0).unwrap())
            .unwrap();
    }
    for c in 0..3 {
        m.add_constraint(Constraint::displacement("A.zmin", c, 0.0)).unwrap();
    }
    m.add_load(Load::traction("B.zmax", pull)).unwrap();
    let mut o = TieOptions::new(method);
    o.tolerance = tolerance;
    let report = tie::add_tie(&mut m, "B.zmin", "A.zmax", &o).map_err(|e| e.to_string())?;
    let sol = mpc::solve_static_mpc(&m, &[], &[], &[], &StaticOptions::default()).map_err(|e| e.to_string())?;
    let u = sol.result.displacement_values().to_vec();
    let f = IntegrationPointField::compute(&m, &u).unwrap();
    let vm = f
        .stress()
        .iter()
        .map(|s| {
            let d = (s[0] - s[1]).powi(2) + (s[1] - s[2]).powi(2) + (s[2] - s[0]).powi(2);
            (0.5 * d + 3.0 * (s[3] * s[3] + s[4] * s[4] + s[5] * s[5])).sqrt()
        })
        .collect();
    let away = f.positions().iter().map(|x| (x[2] - 1.0).abs() > 0.35).collect();
    Ok(Out { u, vm, away, report })
}

fn most(v: impl Iterator<Item = f64>) -> f64 {
    v.fold(0.0, |m, x| m.max(x.abs()))
}

fn compare(what: &str, a: &Out, b: &Out) {
    let of = |o: &Out, away: bool| most(o.vm.iter().zip(&o.away).filter(|p| *p.1 || !away).map(|p| *p.0));
    let diff = |away: bool| {
        let d = a.vm.iter().zip(&b.vm).zip(&a.away).filter(|p| *p.1 || !away);
        most(d.map(|p| p.0 .0 - p.0 .1)) / of(a, away)
    };
    let top = [a, b].map(|o| most(o.u.iter().copied()));
    println!(
        "   {what}: greatest u {:.3e}, u anywhere {:.3e}; greatest stress all {:.3e}, away {:.3e}; stress anywhere all {:.3e}, away {:.3e}",
        top[1] / top[0] - 1.0,
        most(a.u.iter().zip(&b.u).map(|p| p.0 - p.1)) / top[0],
        of(b, false) / of(a, false) - 1.0,
        of(b, true) / of(a, true) - 1.0,
        diff(false),
        diff(true),
    );
}

fn measure(name: &str, mesh: &SolidMesh, tolerance: Option<f64>) {
    for (load, pull) in [
        ("pull", [0.0, 0.0, 1e6]),
        ("across x", [1e6, 0.0, 0.0]),
        ("across y", [0.0, 1e6, 0.0]),
    ] {
        let n2s = TieMethod::NodeToSurface;
        let [old, new, m_old, m_new] = [
            ("old", n2s),
            ("new", n2s),
            ("old", TieMethod::Mortar),
            ("new", TieMethod::Mortar),
        ]
        .map(|(how, method)| run(mesh, how, method, tolerance, pull));
        println!("Z {name}, {load}");
        for (which, o) in [
            ("old", &old),
            ("new", &new),
            ("mortar old", &m_old),
            ("mortar new", &m_new),
        ] {
            if let Err(e) = o {
                println!("   {which} refused: {e}");
            }
        }
        if let (Ok(old), Ok(new)) = (&old, &new) {
            let at = |r: &TieReport, k: usize| -> Vec3 {
                let p = &r.projections[k];
                let nodes = mesh.face_nodes(p.face);
                let (n, _) = rcfd_fem::tie::face_shape_functions_of(nodes.len(), p.uv);
                let mut x = [0.0; 3];
                for (a, w) in nodes.iter().zip(&n) {
                    (0..3).for_each(|i| x[i] += w * mesh.nodes()[*a][i]);
                }
                x
            };
            let (mut aside, mut share, mut over, mut moved) = (0.0f64, 0.0f64, 0.0f64, 0);
            for k in 0..old.report.projections.len() {
                let (p, q) = (at(&old.report, k), at(&new.report, k));
                let d = most((0..3).map(|i| p[i] - q[i]));
                let h = new.report.projections[k].distance;
                over = over.max(h);
                if d > 1e-12 {
                    moved += 1;
                    aside = aside.max(d);
                    share = share.max(d / h);
                }
            }
            println!(
                "   {moved} of {} nodes move, at most {aside:.3e} m, {share:.3} of the distance; greatest distance {over:.3e} m, tolerance {:.3e} m, face {:.3e} m",
                old.report.projections.len(), new.report.tolerance, new.report.face_size
            );
            compare("old to new", old, new);
            if let Ok(m) = &m_old {
                compare("mortar to old", m, old);
                compare("mortar to new", m, new);
            }
        }
        if let (Ok(a), Ok(b)) = (&m_old, &m_new) {
            println!("   M0 mortar equal: {}", a.u == b.u);
        }
    }
}

/// Boxes with `n` cells, mapped by `map`; the first from z = 0 to 1, the second from 1 to 2.
fn pair(tet: bool, n: [[usize; 3]; 2], map: [&dyn Fn(Vec3) -> Vec3; 2]) -> SolidMesh {
    let part = |k: usize| {
        let at = [0.0, 0.0, k as f64];
        let m = if tet {
            tet_box(at, [1.0; 3], n[k]).unwrap()
        } else {
            hex_box(at, [1.0; 3], n[k]).unwrap()
        };
        let m = m.with_nodes(m.nodes().iter().map(|&x| map[k](x)).collect()).unwrap();
        if tet {
            upgrade_to_tet10(&m).unwrap().0
        } else {
            m
        }
    };
    tie::assemble_parts(&[("A", &part(0)), ("B", &part(1))]).unwrap()
}

#[test]
fn z_what_the_clamped_point_does() {
    let ring = |p: Vec3| {
        let (r, t) = (0.5 + 0.5 * p[0], std::f64::consts::PI * p[1]);
        [r * t.cos(), r * t.sin(), p[2]]
    };
    for (tet, kind) in [(true, "tet10"), (false, "hex8")] {
        for around in [[12, 18], [16, 24], [12, 30]] {
            let mesh = pair(tet, [[2, around[0], 4], [3, around[1], 4]], [&ring, &ring]);
            measure(&format!("ring {kind} {around:?}"), &mesh, None);
        }
        for slant in [0.3, 1.0] {
            let plain = move |p: Vec3| [p[0] + slant * p[1], p[1], p[2]];
            let mesh = pair(tet, [[3, 3, 3], [4, 4, 4]], [&plain, &plain]);
            let size = {
                let r = run(&mesh, "new", TieMethod::NodeToSurface, None, [0.0, 0.0, 1e6]).map(|o| o.report.face_size);
                r.unwrap()
            };
            for (part, tolerance) in [(0.03, None), (0.049, None), (0.25, Some(0.3 * size))] {
                // straight away from the slanted edge
                let long = (1.0f64 + slant * slant).sqrt();
                let by = [part * size / long, -part * size * slant / long];
                let off = move |p: Vec3| {
                    let q = plain(p);
                    [q[0] + by[0], q[1] + by[1], q[2]]
                };
                let mesh = pair(tet, [[3, 3, 3], [4, 4, 4]], [&plain, &off]);
                measure(
                    &format!("slanted {kind} {slant}, over by {part} of a face"),
                    &mesh,
                    tolerance,
                );
            }
        }
    }
    panic!("only the output is wanted");
}
