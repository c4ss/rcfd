//! F-1509, ADR 1673, part A1: a state is carried to another mesh by the common volumes of the cells. Checks V1 (the common
//! volumes fill every cell), V2 (totals), V3 (a linear field), V4 (order), V5 (no new extremes), V6 (uniform flow through a
//! change and the moving steps after it), V7 (the corrected flux) and V9 (a mesh that lacks a piece). Limits as registered in the
//! ADR before any code. The negative controls N1 and N2 are the mutation patches beside this file.

use rcfd_core::vec3::{self, Vec3};
use rcfd_fv::ale::{move_mesh, MeshStep};
use rcfd_fv::bc::FixedValue;
use rcfd_fv::ddt::TimeScheme;
use rcfd_fv::mesh_change::{balance_flux, MeshChange};
use rcfd_fv::pimple::{PimpleSettings, PimpleSolver};
use rcfd_fv::pressure::{divergence, pressure_bc};
use rcfd_fv::simple::Coupling;
use rcfd_fv::varden::{DensityMode, IdealGas, Property, TransientSettings, VarDensitySolver, VdSettings};
use rcfd_fv::{FvGeometry, ScalarField, VectorField};
use rcfd_linalg::SolveControl;
use rcfd_mesh::gen::{box_mesh, Grading};
use rcfd_mesh::motion::moved_mesh;
use rcfd_mesh::overlap::Overlap;
use rcfd_mesh::surface::box_surface;
use rcfd_mesh::tetmesh::{tetrahedralize, TetOptions};
use rcfd_mesh::Mesh;
use std::collections::BTreeMap;
use std::f64::consts::PI;
use std::sync::Arc;

const P0: f64 = 1e5;
const T0: f64 = 300.0;

/// The unit box in tetrahedra, `x = 1` as the patch `out` and the rest as `sides`.
fn tets(n: usize, size: f64) -> Mesh {
    let mut surface = box_surface([0.0; 3], [1.0; 3], [n; 3]);
    for (tri, tag) in surface.tris.iter().zip(surface.tags.iter_mut()) {
        *tag = u32::from(tri.iter().all(|&q| surface.points[q][0] == 1.0));
    }
    let options = TetOptions {
        size: Some(size),
        ..TetOptions::default()
    };
    let names = BTreeMap::from([(0, "sides".to_string()), (1, "out".to_string())]);
    tetrahedralize(&surface, &options).unwrap().to_mesh(&names).unwrap()
}

fn hexes(n: usize) -> Mesh {
    box_mesh([n; 3], [1.0; 3], [Grading::Uniform; 3]).unwrap()
}

/// Points moved by up to `amplitude`, those on the box left in place.
fn shaken(points: &[Vec3], amplitude: f64, time: f64) -> Vec<Vec3> {
    let shift = |i: usize, k: f64| amplitude * (k * i as f64 + k + time).sin();
    points
        .iter()
        .enumerate()
        .map(|(i, &q)| {
            if q.iter().any(|x| !(1e-9..=1.0 - 1e-9).contains(x)) {
                return q;
            }
            vec3::add(q, [shift(i, 7.0), shift(i, 5.0), shift(i, 3.0)])
        })
        .collect()
}

fn bent_hexes(n: usize) -> Mesh {
    let m = hexes(n);
    moved_mesh(&m, shaken(m.points(), 0.1 / n as f64, 0.0)).unwrap()
}

fn geometry(mesh: Mesh) -> Arc<FvGeometry> {
    Arc::new(FvGeometry::new(Arc::new(mesh)).unwrap())
}

/// Values between -1 and 1 that jump from cell to cell.
fn rough(n: usize, k: f64) -> Vec<f64> {
    (0..n).map(|i| (k * i as f64 + 0.3 * k).sin()).collect()
}

fn largest(v: impl Iterator<Item = f64>) -> f64 {
    v.fold(0.0, |a, x| a.max(x.abs()))
}

#[test]
fn v1_the_common_volumes_fill_every_cell() {
    let cases = [
        ("tetrahedra, tetrahedra", tets(3, 0.25), tets(4, 0.21)),
        ("tetrahedra, boxes", tets(3, 0.25), hexes(5)),
        ("boxes, tetrahedra", hexes(5), tets(3, 0.25)),
        ("tetrahedra, bent hexahedra", tets(3, 0.25), bent_hexes(5)),
        ("bent hexahedra, bent hexahedra", bent_hexes(4), bent_hexes(5)),
    ];
    for (name, old, new) in cases {
        let o = Overlap::between(&old, &new).unwrap();
        let a = largest(o.covered.iter().zip(old.cell_volumes()).map(|(w, v)| w / v - 1.0));
        let filled = o.parts.iter().map(|p| p.iter().map(|p| p.volume).sum::<f64>());
        let b = largest(filled.zip(new.cell_volumes()).map(|(w, v)| w / v - 1.0));
        println!("V1 {name}: old {a:.2e}, new {b:.2e} (limit 1e-10)");
        assert!(a <= 1e-10 && b <= 1e-10, "{name}: {a:e} {b:e}");
    }
}

#[test]
fn v2_v5_totals_are_kept_and_no_value_leaves_the_range() {
    for (name, old, new) in [
        ("tetrahedra", tets(3, 0.25), tets(4, 0.21)),
        ("bent hexahedra", bent_hexes(4), bent_hexes(5)),
    ] {
        let change = MeshChange::new(geometry(old), geometry(new));
        let change = change.unwrap();
        let (a, b) = (&change.old.mesh, &change.new.mesh);
        // mass, three momenta, energy and three scalars
        for k in 0..8 {
            let q = rough(a.n_cells(), 1.7 + k as f64);
            let bvals: Vec<f64> = a.owner()[a.n_internal_faces()..].iter().map(|&c| q[c]).collect();
            let r = change.carry(&q, &bvals);
            let total = |q: &[f64], m: &Mesh| q.iter().zip(m.cell_volumes()).map(|(q, v)| q * v).sum::<f64>();
            // the sum of a field of both signs may be near zero: over the sum of its sizes
            let size: f64 = q.iter().zip(a.cell_volumes()).map(|(q, v)| (q * v).abs()).sum();
            let e = (total(&r, b) - total(&q, a)).abs() / size;
            let (lo, hi) = q.iter().fold((f64::MAX, f64::MIN), |(l, h), &x| (l.min(x), h.max(x)));
            let out = r.iter().fold(0.0f64, |m, &x| m.max(x - hi).max(lo - x)) / (hi - lo);
            println!("V2 {name} {k}: {e:.2e} (limit 1e-10); V5: {out:.2e} (limit 1e-12)");
            assert!(e <= 1e-10, "{name}: total {e:e}");
            assert!(out <= 1e-12, "{name}: range {out:e}");
        }
    }
}

#[test]
fn v3_a_linear_field_is_carried_exactly() {
    let (old, new) = (tets(3, 0.25), tets(4, 0.21));
    let slope = [1.0, -0.7, 0.4];
    let of = |m: &Mesh| -> Vec<f64> { m.cell_centres().iter().map(|&x| 0.3 + vec3::dot(slope, x)).collect() };
    let o = Overlap::between(&old, &new).unwrap();
    let r = o.carry(&old, &new, &of(&old), &vec![slope; old.n_cells()]);
    // the field runs from -0.4 to 1.7
    let e = largest(r.iter().zip(of(&new)).map(|(a, b)| a - b)) / 2.1;
    println!("V3: {e:.2e} (limit 1e-9)");
    assert!(e <= 1e-9, "{e:e}");
}

#[test]
fn v4_a_smooth_field_is_carried_with_second_order() {
    // the mean of prod sin(pi x + phase) over the box cells of a uniform mesh
    let phase = [0.3, 0.8, 1.4];
    let mean = |m: &Mesh, n: usize| -> Vec<f64> {
        let h = 1.0 / n as f64;
        m.cell_centres()
            .iter()
            .map(|x| {
                (0..3)
                    .map(|d| {
                        let at = |s: f64| (PI * (x[d] + s) + phase[d]).cos();
                        (at(-0.5 * h) - at(0.5 * h)) / (PI * h)
                    })
                    .product()
            })
            .collect()
    };
    let error = |n: usize, m: usize| {
        let change = MeshChange::new(geometry(hexes(n)), geometry(hexes(m))).unwrap();
        let (a, b) = (&change.old.mesh, &change.new.mesh);
        let f = |x: &Vec3| (0..3).map(|d| (PI * x[d] + phase[d]).sin()).product::<f64>();
        let bvals: Vec<f64> = a.face_centres()[a.n_internal_faces()..].iter().map(f).collect();
        let r = change.carry(&mean(a, n), &bvals);
        let e2: f64 = r
            .iter()
            .zip(mean(b, m))
            .zip(b.cell_volumes())
            .map(|((x, y), v)| (x - y).powi(2) * v)
            .sum();
        e2.sqrt()
    };
    let e = [error(6, 7), error(12, 14), error(24, 28)];
    let order = [(e[0] / e[1]).log2(), (e[1] / e[2]).log2()];
    println!("V4: errors {e:?}, order {order:.2?} (1.5 to 2.5)");
    assert!(order.iter().all(|p| (1.5..=2.5).contains(p)), "{order:?}");
}

const FLOW: Vec3 = [10.0, 4.0, -3.0];

/// The uniform flow enters by prescribed velocity and leaves through `out` at the pressure `p_out`.
fn uniform_fields(geom: &Arc<FvGeometry>, p_out: f64) -> (VectorField, ScalarField) {
    let mut u = VectorField::uniform("U", geom, FLOW);
    let mut p = ScalarField::uniform("p", geom, p_out);
    u.set_bc(geom, "sides", Box::new(FixedValue::vector(FLOW))).unwrap();
    p.set_bc(geom, "out", Box::new(FixedValue::scalar(p_out))).unwrap();
    (u, p)
}

/// 3 moving steps on one mesh, a change to another, 5 moving steps there.
fn through_a_change<S>(
    s: &mut S,
    geom: fn(&S) -> Arc<FvGeometry>,
    step: fn(&mut S, MeshStep),
    change: fn(&mut S, &MeshChange),
) {
    let move_on = |s: &mut S, steps: usize| {
        let start = geom(s).mesh.points().to_vec();
        for n in 1..=steps {
            let g = geom(s);
            // starts and ends each mesh where its file has it
            let points = shaken(&start, 0.004 * (PI * n as f64 / steps as f64).sin(), 0.0);
            step(s, move_mesh(&g, points, DT).unwrap());
        }
    };
    move_on(s, 3);
    let c = MeshChange::new(geom(s), geometry(tets(4, 0.21))).unwrap();
    change(s, &c);
    assert_eq!(geom(s).n_cells(), c.new.n_cells());
    move_on(s, 5);
}

const DT: f64 = 1e-3;

fn off(u: &VectorField) -> f64 {
    largest(u.values.iter().map(|u| vec3::norm(vec3::sub(*u, FLOW)))) / vec3::norm(FLOW)
}

#[test]
fn v6_a_uniform_flow_stays_uniform_with_variable_density() {
    for mode in [DensityMode::Compressible, DensityMode::LowMach] {
        let gas = IdealGas {
            r: 287.0,
            cp: 1.4 * 287.0 / 0.4,
        };
        let mu = Property::Constant(1.8e-5);
        let mut s = VdSettings::new(gas, mu, Property::Constant(0.025), Coupling::Simplec);
        s.mode = mode;
        s.reference_pressure = P0;
        s.alpha_h = 1.0;
        s.component_diag_correction = true;
        s.transient = Some(TransientSettings {
            scheme: TimeScheme::ImplicitEuler,
            max_inner: 200,
            tol: 1e-10,
        });
        for (c, iter) in [
            (&mut s.momentum_solver, 2000),
            (&mut s.pressure_solver, 20000),
            (&mut s.energy_solver, 2000),
        ] {
            c.tol_rel = 1e-11;
            c.max_iter = iter;
        }
        let g = geometry(tets(3, 0.25));
        let p_out = if mode == DensityMode::Compressible { P0 } else { 0.0 };
        let (u, p) = uniform_fields(&g, p_out);
        let t = ScalarField::uniform("T", &g, T0);
        let mut sol = VarDensitySolver::new(g, u, p, t, s).unwrap();
        through_a_change(
            &mut sol,
            |s| s.geom.clone(),
            |s, m| {
                s.advance_moving(DT, m, Vec::new()).unwrap();
            },
            |s, c| {
                let left = s.change_mesh(c).unwrap();
                println!("V7 in the change: {left:.2e}");
            },
        );
        let e = off(&sol.u)
            .max(largest(sol.absolute_pressure().iter().map(|p| p / P0 - 1.0)))
            .max(largest(sol.t.values.iter().map(|t| t / T0 - 1.0)));
        println!("V6 {mode:?}: {e:.2e} (limit 1e-10)");
        assert!(e <= 1e-10, "{mode:?}: {e:e}");
    }
}

#[test]
fn v6_a_uniform_flow_stays_uniform_in_the_incompressible_solver() {
    let g = geometry(tets(3, 0.25));
    let (u, p) = uniform_fields(&g, 0.0);
    let mut s = PimpleSettings::piso(1e-3);
    let tight = SolveControl {
        tol_abs: 1e-15,
        tol_rel: 1e-12,
        max_iter: 5000,
    };
    s.momentum_solver = tight;
    s.pressure_solver = tight;
    let mut sol = PimpleSolver::new(g, u, p, s);
    through_a_change(
        &mut sol,
        |s| s.geom.clone(),
        |s, m| {
            s.step_ale(DT, m.geom, m.mesh_flux).unwrap();
        },
        |s, c| {
            s.change_mesh(c).unwrap();
        },
    );
    let e = off(&sol.u).max(largest(sol.p.values.iter().map(|p| p / vec3::dot(FLOW, FLOW))));
    println!("V6 incompressible: {e:.2e} (limit 1e-10)");
    assert!(e <= 1e-10, "{e:e}");
}

#[test]
fn v7_the_corrected_flux_fits_the_mass_balance() {
    let g = geometry(tets(4, 0.21));
    let ni = g.n_internal;
    for closed in [false, true] {
        let mut u = VectorField::uniform("U", &g, [0.0; 3]);
        let mut p = ScalarField::uniform("p", &g, 0.0);
        u.set_bc(&g, "sides", Box::new(FixedValue::vector([0.0; 3]))).unwrap();
        if closed {
            u.set_bc(&g, "out", Box::new(FixedValue::vector([0.0; 3]))).unwrap();
        } else {
            p.set_bc(&g, "out", Box::new(FixedValue::scalar(0.0))).unwrap();
        }
        let mut phi = rough(g.mesh.n_faces(), 2.3);
        phi[ni..].fill(0.0);
        let rate = rough(g.n_cells(), 1.1);
        balance_flux(&g, &pressure_bc(&g, &u, &p), &mut phi, rate.clone()).unwrap();
        // a closed space takes the rates less their mean over the volume
        let mean = if closed {
            rate.iter().sum::<f64>() / g.mesh.total_volume()
        } else {
            0.0
        };
        let want = rate.iter().zip(g.mesh.cell_volumes()).map(|(r, v)| r - mean * v);
        let e = largest(divergence(&g, &phi).iter().zip(want).map(|(d, r)| d - r)) / largest(phi.iter().copied());
        println!("V7 closed {closed}: {e:.2e} (limit 1e-10)");
        assert!(e <= 1e-10, "closed {closed}: {e:e}");
    }
}

#[test]
fn v9_a_mesh_that_lacks_a_piece_is_refused_with_the_volume() {
    let short = box_mesh([4; 3], [0.9, 1.0, 1.0], [Grading::Uniform; 3]).unwrap();
    let o = Overlap::between(&hexes(4), &short).unwrap();
    println!("V9: missing {:.12} (0.1), extra {:.2e}", o.missing, o.extra);
    assert!((o.missing - 0.1).abs() <= 1e-9 && o.extra <= 1e-9);
    for (a, b, text) in [
        (
            hexes(4),
            short.clone(),
            "1.000000000e-1 m3 of the old mesh is not covered",
        ),
        (
            short,
            hexes(4),
            "1.000000000e-1 m3 of the new mesh was not there before",
        ),
    ] {
        let e = MeshChange::new(geometry(a), geometry(b)).unwrap_err().to_string();
        assert!(e.contains("does not fill the same space") && e.contains(text), "{e}");
    }
}
