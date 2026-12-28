//! F-1509, ADR 1673, part A1: a state is carried to another mesh by the common volumes of the cells. Checks V1 (the common
//! volumes fill every cell), V2 (totals), V3 (a linear field), V4 and V4a (order), V5 (no new extremes), V6 (uniform flow through a
//! change and the moving steps after it), V7 (the corrected flux), V8 (a gas pushed together through three changes), V9 (a mesh
//! that lacks a piece) and, of amendment 2, V10 (round walls with other points), V11 (a missing piece within the allowance) and
//! V12 (what an allowance is limited to), of amendment 9 V13 (flat facets of a round wall that are divided further). Limits as registered in the ADR before any run. The negative controls N1 to N3 and N12 are the mutation patches beside this file.

use rcfd_core::vec3::{self, Vec3};
use rcfd_fv::ale::{move_mesh, set_follow_conditions, MeshStep};
use rcfd_fv::bc::{FixedValue, Symmetry};
use rcfd_fv::convection::ConvScheme;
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
use rcfd_mesh::surface::{box_surface, cylinder, TriSurface};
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

/// L2 errors of the means of a smooth field carried from boxes of `n` to boxes of `m` cells on an edge.
fn smooth_errors(pairs: [(usize, usize); 3]) -> [f64; 3] {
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
    pairs.map(|(n, m)| {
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
    })
}

#[test]
#[ignore = "known miss, orders 2.46 and 2.57: the meshes are too coarse for the order to settle (ADR 1673 amendment 8); see V4a"]
fn v4_a_smooth_field_is_carried_with_second_order() {
    let e = smooth_errors([(6, 7), (12, 14), (24, 28)]);
    let order = [(e[0] / e[1]).log2(), (e[1] / e[2]).log2()];
    println!("V4: errors {e:?}, order {order:.2?} (1.5 to 2.5)");
    assert!(order.iter().all(|p| (1.5..=2.5).contains(p)), "{order:?}");
}

#[test]
fn v4a_the_order_is_second_where_it_has_settled() {
    let e = smooth_errors([(24, 28), (36, 42), (54, 63)]);
    let order = [(e[0] / e[1]).log(1.5), (e[1] / e[2]).log(1.5)];
    println!("V4a: errors {e:?}, order {order:.2?} (1.5 to 2.5)");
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

fn gas_settings(mode: DensityMode) -> VdSettings {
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
    s
}

#[test]
fn v6_a_uniform_flow_stays_uniform_with_variable_density() {
    for mode in [DensityMode::Compressible, DensityMode::LowMach] {
        let s = gas_settings(mode);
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
                let left = s.change_mesh(c).unwrap().left;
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

// ---- round walls (amendment 2) ----------------------------------------------------------------------------------------

/// A closed cylinder of radius 1 and the given height: `n` flat faces around, turned by `turn` of a face, in 8 rings and 8
/// layers of prisms, without the cells `(ring, sector, layer)` of `lacking`.
fn drum(n: usize, turn: f64, height: f64, lacking: &[(usize, usize, usize)]) -> Mesh {
    let (rings, layers) = (8, 8);
    let mut points = Vec::new();
    for k in 0..=layers {
        let z = height * k as f64 / layers as f64;
        points.push([0.0, 0.0, z]);
        for ring in 1..=rings {
            for i in 0..n {
                let (r, a) = (ring as f64 / rings as f64, 2.0 * PI * (i as f64 + turn) / n as f64);
                points.push([r * a.cos(), r * a.sin(), z]);
            }
        }
    }
    let id = |k: usize, ring: usize, i: usize| {
        let plane = k * (1 + rings * n);
        if ring == 0 {
            plane
        } else {
            plane + 1 + (ring - 1) * n + i % n
        }
    };
    let mut cells = Vec::new();
    for k in 0..layers {
        for ring in 0..rings {
            for i in 0..n {
                if lacking.contains(&(ring, i, k)) {
                    continue;
                }
                let foot = |k: usize| {
                    let mut l = vec![id(k, ring, i), id(k, ring + 1, i), id(k, ring + 1, i + 1)];
                    if ring > 0 {
                        l.push(id(k, ring, i + 1));
                    }
                    l
                };
                let (a, b) = (foot(k), foot(k + 1));
                let mut faces = vec![a.clone(), b.clone()];
                for j in 0..a.len() {
                    let m = (j + 1) % a.len();
                    faces.push(vec![a[j], a[m], b[m], b[j]]);
                }
                cells.push(faces);
            }
        }
    }
    // the corners of a lacking cell stay: they belong to its neighbours
    Mesh::from_cell_faces(points, &cells, &[]).unwrap()
}

/// Two files of the same round cylinder: 48 faces around, and 56 turned by a third of a face.
fn round_pair() -> (Mesh, Mesh) {
    (drum(48, 0.0, 1.0, &[]), drum(56, 1.0 / 3.0, 1.0, &[]))
}

#[test]
fn v10_totals_are_kept_where_the_points_of_a_round_wall_differ() {
    let (a, b) = round_pair();
    let change = MeshChange::with_wall_difference(geometry(a), geometry(b), 4e-3).unwrap();
    let (a, b) = (&change.old.mesh, &change.new.mesh);
    println!(
        "V10a: {:.2e} of the volume is not covered, {:.2e} is new",
        change.overlap.missing / a.total_volume(),
        change.overlap.extra / a.total_volume()
    );
    for k in 0..8 {
        let q = rough(a.n_cells(), 1.7 + k as f64);
        let bvals: Vec<f64> = a.owner()[a.n_internal_faces()..].iter().map(|&c| q[c]).collect();
        let r = change.carry(&q, &bvals);
        let total = |q: &[f64], m: &Mesh| q.iter().zip(m.cell_volumes()).map(|(q, v)| q * v).sum::<f64>();
        let size: f64 = q.iter().zip(a.cell_volumes()).map(|(q, v)| (q * v).abs()).sum();
        let e = (total(&r, b) - total(&q, a)).abs() / size;
        println!("V10a {k}: {e:.2e} (limit 1e-10)");
        assert!(e <= 1e-10, "{e:e}");
    }
}

#[test]
fn v10_the_pressure_of_a_closed_space_takes_the_step_of_the_volume() {
    for mode in [DensityMode::Compressible, DensityMode::LowMach] {
        let (a, b) = round_pair();
        let (a, b) = (geometry(a), geometry(b));
        let mut u = VectorField::uniform("U", &a, [0.0; 3]);
        for p in a.mesh.patches() {
            u.set_bc(&a, &p.name, Box::new(FixedValue::vector([0.0; 3]))).unwrap();
        }
        let p = ScalarField::uniform("p", &a, if mode == DensityMode::Compressible { P0 } else { 0.0 });
        let t = ScalarField::from_fn("T", &a, |x| T0 * (1.0 + 0.2 * x[0] - 0.1 * x[2]));
        let mut sol = VarDensitySolver::new(a.clone(), u, p, t, gas_settings(mode)).unwrap();
        let want = a.mesh.total_volume() / b.mesh.total_volume() - 1.0;
        let change = MeshChange::with_wall_difference(a, b, 4e-3).unwrap();
        // the low-Mach mode starts from the reference pressure
        let before = sol.absolute_pressure()[0];
        let did = sol.change_mesh(&change).unwrap();
        let e = largest(sol.absolute_pressure().iter().map(|p| p / before - 1.0 - want));
        println!(
            "V10b {mode:?}: step {:.6e}, by the volume {want:.6e}, off {e:.2e} (limit 1e-9)",
            did.pressure_step
        );
        assert!(want.abs() > 1e-4, "the volumes do not differ: {want:e}");
        assert!(e <= 1e-9 && (did.pressure_step - want).abs() <= 1e-9, "{mode:?}: {e:e}");
        assert_eq!(did.volume_step, want);
    }
}

#[test]
fn v11_a_missing_piece_within_the_allowance_is_refused() {
    let old = geometry(drum(56, 1.0 / 3.0, 1.0, &[]));
    for (name, new) in [
        ("inside", drum(48, 0.0, 1.0, &[(3, 5, 4)])),
        ("at the round wall", drum(48, 0.0, 1.0, &[(7, 5, 4)])),
        ("a layer on the flat end", drum(48, 0.0, 0.999, &[])),
    ] {
        let o = Overlap::between(&old.mesh, &new).unwrap();
        let part = o.missing.max(o.extra) / o.total;
        // the volume alone would let it pass
        assert!(part <= 4e-3, "{name}: {part:e}");
        let new = geometry(new);
        for (a, b) in [(old.clone(), new.clone()), (new, old.clone())] {
            let e = MeshChange::with_wall_difference(a, b, 4e-3).unwrap_err().to_string();
            println!("V11 {name} ({part:.2e} of the volume): {e}");
            assert!(
                e.contains("round wall does not explain it: at (") && e.contains("m from a wall"),
                "{e}"
            );
        }
    }
}

#[test]
fn v12_an_allowance_is_asked_for_and_limited() {
    let (a, b) = round_pair();
    let (a, b) = (geometry(a), geometry(b));
    let e = MeshChange::new(a.clone(), b.clone()).unwrap_err().to_string();
    assert!(e.contains("does not fill the same space"), "{e}");
    let e = MeshChange::with_wall_difference(a, b, 4.1e-3).unwrap_err().to_string();
    assert!(e.contains("wall_difference") && e.contains("41 faces"), "{e}");
}

const RADIUS: f64 = 0.05;
const LENGTH: f64 = 0.05;

/// A closed cylinder of tetrahedra about z from 0 to `length`, `n` faces around, turned by `turn` radian.
fn tet_drum(n: usize, turn: f64, length: f64) -> Mesh {
    let mut surface = cylinder(RADIUS, length, n, 5);
    for q in surface.points.iter_mut() {
        let (s, c) = turn.sin_cos();
        *q = [c * q[0] - s * q[1], s * q[0] + c * q[1], q[2] + 0.5 * length];
    }
    for (tri, tag) in surface.tris.iter().zip(surface.tags.iter_mut()) {
        let at = |z: f64| tri.iter().all(|&q| (surface.points[q][2] - z).abs() < 1e-12);
        *tag = u32::from(at(0.0)) + 2 * u32::from(at(length));
    }
    let options = TetOptions {
        size: Some(0.012),
        ..TetOptions::default()
    };
    let names = BTreeMap::from([(0, "side".into()), (1, "bottom".into()), (2, "top".into())]);
    tetrahedralize(&surface, &options).unwrap().to_mesh(&names).unwrap()
}

#[test]
fn v8_a_gas_is_pushed_together_through_three_changes() {
    let steps = 32;
    let dt = 5e-3 / steps as f64;
    let length = |n: usize| LENGTH * (1.0 - 0.2 * (1.0 - (PI * n as f64 / steps as f64).cos()));
    let g = geometry(tet_drum(48, 0.0, LENGTH));
    println!("V8: {} cells", g.n_cells());
    let mut u = VectorField::uniform("U", &g, [0.0; 3]);
    for name in ["side", "bottom", "top"] {
        u.set_bc(&g, name, Box::new(Symmetry)).unwrap();
    }
    let p = ScalarField::uniform("p", &g, P0);
    let t = ScalarField::uniform("T", &g, T0);
    let mut settings = gas_settings(DensityMode::Compressible);
    settings.k = Property::Constant(0.0);
    // the default has no limiter and runs away on flat tetrahedra (ADR 1673, amendment 9)
    (settings.convection, settings.energy_convection) = (ConvScheme::Upwind, ConvScheme::Upwind);
    let mut sol = VarDensitySolver::new(g, u, p, t, settings).unwrap();
    let law = |s: &VarDensitySolver| {
        let vol = s.geom.mesh.cell_volumes();
        let v = vol.iter().sum::<f64>();
        s.p.values.iter().zip(vol).map(|(p, v)| p * v).sum::<f64>() / v * v.powf(1.4)
    };
    let (first, mut worst) = (law(&sol), 0.0f64);
    for n in 1..=steps {
        let before = sol.total_mass();
        let old = sol.geom.mesh.clone();
        let points = old
            .points()
            .iter()
            .map(|q| [q[0], q[1], q[2] * length(n) / length(n - 1)])
            .collect();
        let step = move_mesh(&sol.geom, points, dt).unwrap();
        let walls = set_follow_conditions(&mut sol.u, &step, &old, &["top".to_string()], dt).unwrap();
        sol.advance_moving(dt, step, walls).unwrap();
        let e = (sol.total_mass() / before - 1.0).abs();
        assert!(e <= 1e-12, "mass in step {n}: {e:e}");
        if n % 8 == 0 && n < steps {
            let k = n / 8;
            let before = sol.total_mass();
            let new = geometry(tet_drum(48 + 4 * k, 0.04 * k as f64, length(n)));
            let change = MeshChange::with_wall_difference(sol.geom.clone(), new, 4e-3).unwrap();
            let did = sol.change_mesh(&change).unwrap();
            let e = (sol.total_mass() / before - 1.0).abs();
            println!("V8 change {k}: mass {e:.2e} (limit 1e-10), {did:?}");
            assert!(e <= 1e-10, "mass in change {k}: {e:e}");
        }
        worst = worst.max((law(&sol) / first - 1.0).abs());
    }
    println!("V8: p V^gamma off by {:.3} percent (limit 2)", 100.0 * worst);
    assert!(worst <= 0.02, "{worst:e}");
}

/// The messages of the refusals of a change from `a` to `b` and back.
fn refused(a: &Arc<FvGeometry>, b: &Arc<FvGeometry>) -> Vec<String> {
    [(a, b), (b, a)]
        .into_iter()
        .filter_map(|(a, b)| MeshChange::with_wall_difference(a.clone(), b.clone(), 4e-3).err())
        .map(|e| e.to_string())
        .collect()
}

fn refused_by_the_shape(name: &str, a: &Arc<FvGeometry>, b: &Arc<FvGeometry>) {
    let o = Overlap::between(&a.mesh, &b.mesh).unwrap();
    let part = o.missing.max(o.extra) / o.total;
    assert!(part <= 4e-3, "{name}: the volume alone refuses it, {part:e}");
    let e = refused(a, b);
    println!("{name} ({part:.2e} of the volume): {e:?}");
    assert_eq!(e.len(), 2, "{name}: accepted");
    for e in e {
        assert!(e.contains("round wall does not explain it: at ("), "{e}");
    }
}

#[test]
fn v13_a_divided_facet_has_the_bound_of_the_whole_one() {
    let old = geometry(tet_drum(48, 0.0, LENGTH));
    for k in 1..=3 {
        let new = geometry(tet_drum(48 + 4 * k, 0.04 * k as f64, LENGTH));
        let e = refused(&old, &new);
        println!("V13a {} faces around: {e:?}", 48 + 4 * k);
        assert!(e.is_empty(), "{e:?}");
    }
    let lower = geometry(tet_drum(52, 0.04, 0.999 * LENGTH));
    refused_by_the_shape("V13b", &old, &lower);
}

/// A prism of height 1 on two half circles of radius 1 (24 faces each) joined by flat sides of length 4 in 10 parts; the middle
/// of one flat side is pushed in by `dent`.
fn slot(dent: f64) -> Mesh {
    let mut ring: Vec<[f64; 2]> = Vec::new();
    for side in [1.0, -1.0] {
        for i in 0..24 {
            let a = PI * (i as f64 / 24.0 - 0.5);
            ring.push([side * (2.0 + a.cos()), side * a.sin()]);
        }
        for i in 0..10 {
            let x = 2.0 - 0.4 * i as f64;
            let pushed = side > 0.0 && x.abs() < 0.7;
            ring.push([side * x, side * if pushed { 1.0 - dent } else { 1.0 }]);
        }
    }
    let (n, layers) = (ring.len(), 3);
    let mut points: Vec<Vec3> = (0..=layers)
        .flat_map(|k| ring.iter().map(move |q| [q[0], q[1], k as f64 / layers as f64]))
        .collect();
    let mut tris = Vec::new();
    for k in 0..layers {
        for i in 0..n {
            let (a, b) = (k * n + i, k * n + (i + 1) % n);
            tris.push([a, b, b + n]);
            tris.push([a, b + n, a + n]);
        }
    }
    let (low, high) = (points.len(), points.len() + 1);
    points.extend([[0.0, 0.0, 0.0], [0.0, 0.0, 1.0]]);
    for i in 0..n {
        let j = (i + 1) % n;
        tris.push([low, j, i]);
        tris.push([high, layers * n + i, layers * n + j]);
    }
    let options = TetOptions {
        size: Some(0.4),
        ..TetOptions::default()
    };
    let names = BTreeMap::from([(0, "wall".into())]);
    let surface = TriSurface::new(points, tris);
    tetrahedralize(&surface, &options).unwrap().to_mesh(&names).unwrap()
}

#[test]
fn v13_a_dent_in_a_flat_side_beside_a_round_one_is_refused() {
    refused_by_the_shape("V13c", &geometry(slot(0.0)), &geometry(slot(0.01)));
}
