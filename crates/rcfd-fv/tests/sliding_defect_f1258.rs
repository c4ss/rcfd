//! F-1258 (ADR 1340): the interface defect carried over a turning step by overlap. Checks O1 (the weights against interval
//! overlaps), O2 (a constant is carried exactly, no value above the largest), O3 (at zero turn the defect is the one that
//! `keep_interface_flux` keeps), PB (the pulse at a start from rest, Euler and BDF2, both pairs) and the library's part of E. Limits as
//! registered in ADR 1340 before this code ran; each test prints its numbers and `met` or `MISSED` before its assertion.

use rcfd_core::vec3::{self, Vec3};
use rcfd_fv::bc::{FixedValue, ZeroGradient};
use rcfd_fv::convection::ConvScheme;
use rcfd_fv::ddt::TimeScheme;
use rcfd_fv::motion_mesh::{step_explicit, DeformingRotorJoin, Prescribed, SlidingJoin, SlidingPair};
use rcfd_fv::pimple::{PimpleSettings, PimpleSolver};
use rcfd_fv::sliding::sliding_step;
use rcfd_fv::sliding_defect::{annulus_defect, sector_defect, InterfaceDefect};
use rcfd_fv::sliding_periodic::periodic_sliding_step;
use rcfd_fv::smoothing::SmoothingMethod;
use rcfd_fv::{FvGeometry, ScalarField, VectorField};
use rcfd_linalg::SolveControl;
use rcfd_mesh::gen::{annulus_sector, cylinder_ogrid, Grading};
use rcfd_mesh::sliding::{SlidingInterface, SlidingMesh};
use rcfd_mesh::sliding_periodic::{PeriodicSlidingInterface, PeriodicSlidingMesh};
use rcfd_mesh::Mesh;
use std::f64::consts::{FRAC_PI_3, TAU};
use std::sync::Arc;

const Z: Vec3 = [0.0, 0.0, 1.0];
const HELD: f64 = 0.0123;
const DT: f64 = 0.005;
/// One cell of the rotor around.
const CELL: f64 = TAU / 144.0;

fn tight(tol_rel: f64) -> SolveControl {
    SolveControl {
        tol_abs: 1e-16,
        tol_rel,
        max_iter: 5000,
    }
}

/// The pairs of ADR 1292's H.
fn annulus() -> SlidingInterface {
    let a = cylinder_ogrid(144, 8, 1.0, 1.5, Grading::Uniform, 0.1).unwrap();
    let b = cylinder_ogrid(120, 8, 1.5, 2.0, Grading::Uniform, 0.1).unwrap();
    SlidingInterface::cylindrical(a, "farfield", b, "cylinder", vec3::ZERO, Z, 1e-8).unwrap()
}

fn sector() -> PeriodicSlidingInterface {
    let a = annulus_sector(24, 8, 1.0, 1.5, FRAC_PI_3, Grading::Uniform, 0.1).unwrap();
    let b = annulus_sector(20, 8, 1.5, 2.0, FRAC_PI_3, Grading::Uniform, 0.1).unwrap();
    PeriodicSlidingInterface::sector(a, "outer", b, "inner", vec3::ZERO, Z, FRAC_PI_3, 1e-8).unwrap()
}

/// NaN counts as infinite.
fn worst(m: &mut f64, x: f64) {
    *m = if x.is_nan() { f64::INFINITY } else { m.max(x) };
}

fn met(id: &str, ok: bool, what: String) -> bool {
    println!("{id}: {what} -> {}", if ok { "met" } else { "MISSED" });
    ok
}

// ---------------------------------------------------------------- O: the overlap

/// The interface faces of a joined mesh, of a wrap pair the stator copy.
fn annulus_faces(m: &SlidingMesh) -> (&Mesh, Vec<usize>) {
    (&m.mesh, m.report.interface_faces.clone())
}

fn sector_faces(m: &PeriodicSlidingMesh) -> (&Mesh, Vec<usize>) {
    let wraps = m.report.wrap_pairs.iter().map(|w| w.1);
    let faces = m.report.join.interface_faces.iter().copied().chain(wraps);
    (&m.mesh, faces.collect())
}

/// The middle and the half width of the angles of a face about `z`.
fn interval(m: &Mesh, f: usize) -> (f64, f64) {
    let angle = |i: usize| m.points()[i][1].atan2(m.points()[i][0]);
    let start = angle(m.face_points(f)[0]);
    let (mut lo, mut hi) = (0.0f64, 0.0f64);
    for &i in m.face_points(f) {
        let a = angle(i) - start;
        let a = a - TAU * (a / TAU).round();
        (lo, hi) = (lo.min(a), hi.max(a));
    }
    (start + 0.5 * (lo + hi), 0.5 * (hi - lo))
}

/// The fractions of each new face that the old faces cover, from the angles alone: all faces have the full height.
fn by_intervals(old: (&Mesh, Vec<usize>), new: (&Mesh, Vec<usize>)) -> Vec<Vec<f64>> {
    let a: Vec<_> = old.1.iter().map(|&f| interval(old.0, f)).collect();
    let b: Vec<_> = new.1.iter().map(|&f| interval(new.0, f)).collect();
    b.iter()
        .map(|&(m1, h1)| {
            a.iter()
                .map(|&(m0, h0)| {
                    let d = (m1 - m0) - TAU * ((m1 - m0) / TAU).round();
                    ((h1.min(d + h0) - (-h1).max(d - h0)) / (2.0 * h1)).max(0.0)
                })
                .collect()
        })
        .collect()
}

/// Pairs of joined meshes: what, the overlap, the reference, the areas of the old and the new faces.
type Laid = (String, InterfaceDefect, Vec<Vec<f64>>, Vec<f64>, Vec<f64>);

fn laid() -> Vec<Laid> {
    let area = |(m, l): &(&Mesh, Vec<usize>)| l.iter().map(|&f| m.face_area(f)).collect::<Vec<f64>>();
    let mut out = Vec::new();
    let (pair, slice) = (annulus(), sector());
    for cells in [0.1, 1.0, 3.3] {
        let turn = cells * CELL;
        let [old, new] = [HELD, HELD + turn].map(|a| pair.mesh_at(a).unwrap());
        let (a, b) = (annulus_faces(&old), annulus_faces(&new));
        let (sa, sb) = (area(&a), area(&b));
        let by = InterfaceDefect::annulus(&old, &new);
        out.push((format!("annulus, {cells} cells"), by, by_intervals(a, b), sa, sb));
        for (from, what) in [(HELD, "sector"), (FRAC_PI_3 - 0.5 * turn, "sector, re-imaging")] {
            let [old, new] = [from, from + turn].map(|a| slice.mesh_turned(a).unwrap());
            assert_eq!(new.image - old.image, i64::from(from != HELD));
            assert!(!old.report.wrap_pairs.is_empty());
            let (a, b) = (sector_faces(&old), sector_faces(&new));
            let (sa, sb) = (area(&a), area(&b));
            let by = InterfaceDefect::sector(&old, &new).unwrap();
            out.push((format!("{what}, {cells} cells"), by, by_intervals(a, b), sa, sb));
        }
    }
    out
}

#[test]
fn o1_the_weights_are_the_interval_overlaps() {
    let mut ok = true;
    for (what, by, want, _, _) in laid() {
        assert_eq!(by.means().len(), want.len());
        let mut e = 0.0;
        for (parts, want) in by.means().iter().zip(&want) {
            let mut got = vec![0.0; want.len()];
            parts.iter().for_each(|&(k, w)| got[k] += w);
            got.iter().zip(want).for_each(|(a, b)| worst(&mut e, (a - b).abs()));
        }
        ok &= met("O1", e <= 1e-10, format!("{what}: {e:.2e} (1e-10)"));
    }
    assert!(ok);
}

#[test]
fn o2_a_mean_keeps_a_constant_and_the_bound() {
    let mut ok = true;
    for (what, by, _, old, new) in laid() {
        let flat: Vec<f64> = old.iter().map(|a| 0.7 * a).collect();
        let mut e = 0.0;
        for (d, a) in by.carry(&flat).unwrap().iter().zip(&new) {
            worst(&mut e, (d / a / 0.7 - 1.0).abs());
        }
        // values of both signs without a pattern
        let v = |k: usize| ((k * k * 37 + 11 * k) as f64).sin();
        let top = (0..old.len()).fold(0.0f64, |m, k| m.max(v(k).abs()));
        let rough: Vec<f64> = old.iter().enumerate().map(|(k, a)| a * v(k)).collect();
        let mut high = 0.0;
        for (d, a) in by.carry(&rough).unwrap().iter().zip(&new) {
            worst(&mut high, (d / a).abs() / top);
        }
        ok &= met(
            "O2",
            e <= 1e-13 && high <= 1.0 + 1e-13,
            format!("{what}: constant {e:.2e} (1e-13), largest {high:.6} of the largest (1)"),
        );
        assert!(by.carry(&old[1..]).is_none());
    }
    assert!(ok);
}

// ---------------------------------------------------------------- the flow of ADR 1292's H

/// A field without divergence with `m` waves around, zero on both walls.
fn vortices(x: Vec3, m: f64) -> Vec3 {
    let (r, t) = (x[0].hypot(x[1]), x[1].atan2(x[0]));
    let q = (r * r - 1.0) * (4.0 - r * r);
    let ur = 0.03 * m * q * q / r * (m * t).cos();
    let ut = -0.12 * q * r * (5.0 - 2.0 * r * r) * (m * t).sin();
    [ur * t.cos() - ut * t.sin(), ur * t.sin() + ut * t.cos(), 0.0]
}

/// `piso` with six non-orthogonal correctors on `mesh`: the inner wall at rest, a pressure outlet outside.
fn solver(mesh: &Mesh, [inner, outer]: [&str; 2], waves: f64, scheme: TimeScheme) -> PimpleSolver {
    let g = Arc::new(FvGeometry::new(Arc::new(mesh.clone())).unwrap());
    let mut u = VectorField::from_fn("U", &g, |x| vortices(x, waves));
    u.set_bc(&g, inner, Box::new(FixedValue::vector(vec3::ZERO))).unwrap();
    u.set_bc(&g, outer, Box::new(ZeroGradient)).unwrap();
    let mut p = ScalarField::uniform("p", &g, 0.0);
    p.set_bc(&g, outer, Box::new(FixedValue::scalar(0.0))).unwrap();
    let mut s = PimpleSettings::piso(0.1);
    s.convection = ConvScheme::Central;
    s.non_orth_correctors = 6;
    s.momentum_solver = tight(1e-13);
    s.pressure_solver = tight(1e-13);
    s.time_scheme = scheme;
    PimpleSolver::new(g, u, p, s)
}

/// The patches of the inner and the outer wall and the waves of the flow.
fn walls(periodic: bool) -> ([&'static str; 2], f64) {
    if periodic {
        (["inner", "outer"], 6.0)
    } else {
        (["cylinder", "farfield"], 3.0)
    }
}

/// The join held at `HELD`, its walls at rest.
fn join(periodic: bool) -> SlidingJoin {
    let pair = if periodic {
        let iface = sector();
        let cur = iface.mesh_turned(HELD).unwrap();
        SlidingPair::Sector {
            iface,
            cur,
            coupled: false,
        }
    } else {
        let iface = annulus();
        let cur = iface.mesh_at(HELD).unwrap();
        SlidingPair::Annulus { iface, cur }
    };
    let wall = walls(periodic).0[0].to_string();
    SlidingJoin::new(pair, vec![wall], true, 1.0, 0.1)
}

#[test]
fn o3_at_zero_turn_the_kept_defect() {
    let mut ok = true;
    for periodic in [false, true] {
        let (names, waves) = walls(periodic);
        let (mut s, faces, kept, carried);
        if periodic {
            let cur = sector().mesh_turned(HELD).unwrap();
            s = solver(&cur.mesh, names, waves, TimeScheme::ImplicitEuler);
            for _ in 0..5 {
                s.step(DT);
            }
            let mut st = periodic_sliding_step(&s.geom, &cur, &cur, &s.phi, &s.u.values, DT).unwrap();
            assert!(st.keep_interface_flux(&s.geom, &s.phi, &s.u.values));
            let by = InterfaceDefect::sector(&cur, &cur).unwrap();
            carried = by.carry(&sector_defect(&s.geom, &cur, &s.phi, &s.u.values)).unwrap();
            (faces, kept) = (by.faces().to_vec(), st.old_defect);
        } else {
            let cur = annulus().mesh_at(HELD).unwrap();
            s = solver(&cur.mesh, names, waves, TimeScheme::ImplicitEuler);
            for _ in 0..5 {
                s.step(DT);
            }
            let mut st = sliding_step(&s.geom, &cur, &cur, &s.phi, &s.u.values, DT).unwrap();
            assert!(st.keep_interface_flux(&s.geom, &s.phi, &s.u.values));
            let by = InterfaceDefect::annulus(&cur, &cur);
            carried = by.carry(&annulus_defect(&s.geom, &cur, &s.phi, &s.u.values)).unwrap();
            (faces, kept) = (by.faces().to_vec(), st.old_defect);
        }
        let (mut e, mut top) = (0.0, 0.0);
        for (&f, d) in faces.iter().zip(&carried) {
            worst(&mut e, (d - kept[f]).abs());
            worst(&mut top, kept[f].abs());
        }
        ok &= met(
            "O3",
            top > 0.0 && e / top <= 1e-12,
            format!(
                "sector {periodic}: {:.2e} (1e-12), the largest defect {top:.2e}",
                e / top
            ),
        );
    }
    assert!(ok);
}

// ---------------------------------------------------------------- PB: the pulse

/// J of ADR 1340 for the options `[keep, carry]`: a rotor at rest for 0.1 s, then turning by `5 (t - 0.1)^2`.
fn pulse(periodic: bool, scheme: TimeScheme, dt: f64, options: [bool; 2]) -> f64 {
    let (names, waves) = walls(periodic);
    let angle = |t: f64| HELD + 5.0 * (t - 0.1).max(0.0).powi(2);
    let mut runs = [[false; 2], options].map(|[keep, carry]| {
        let mut j = join(periodic);
        j.set_keep_interface_flux(keep);
        j.set_carry_interface_defect(carry);
        j.set_bdf2(scheme == TimeScheme::Bdf2).unwrap();
        let s = solver(j.mesh(), names, waves, scheme);
        let src = Prescribed::new(vec3::ZERO, Z, Box::new(angle), Box::new(|_| vec3::ZERO));
        (src, j, s)
    });
    let first = (0.1 / dt).round() as usize + 1;
    let mut before = [Vec::new(), Vec::new()];
    for n in 1..=first {
        for ((src, j, s), p) in runs.iter_mut().zip(&mut before) {
            if n == first {
                *p = s.p.values.clone();
            }
            step_explicit(src, j, s, dt).unwrap();
        }
    }
    let [plain, with] = [&runs[0].2.p.values, &runs[1].2.p.values];
    let (mut d, mut top) = (0.0, 0.0);
    for c in 0..plain.len() {
        worst(&mut d, ((with[c] - before[1][c]) - (plain[c] - before[0][c])).abs());
        worst(&mut top, plain[c].abs());
    }
    d / top
}

#[test]
fn pb_the_pulse_with_both_time_schemes() {
    let mut ok = true;
    for (name, scheme) in [("Euler", TimeScheme::ImplicitEuler), ("BDF2", TimeScheme::Bdf2)] {
        for periodic in [false, true] {
            for (carry, what) in [(true, "carried"), (false, "dropped (control)")] {
                let [a, b] = [DT, 0.5 * DT].map(|dt| pulse(periodic, scheme, dt, [true, carry]));
                let r = b / a;
                let (good, limit) = if carry {
                    (r <= 1.0, "<= 1.0")
                } else {
                    (r >= 1.5, ">= 1.5")
                };
                ok &= met(
                    "PB",
                    good,
                    format!("{name}, sector {periodic}, {what}: J {a:.3e}, {b:.3e}, ratio {r:.3} ({limit})"),
                );
            }
        }
    }
    assert!(ok);
}

// ---------------------------------------------------------------- E

#[test]
fn e_deforming_walls_are_refused_by_name() {
    let mut j = join(false);
    j.set_carry_interface_defect(true);
    let wall = vec![walls(false).0[0].to_string()];
    let still = Box::new(|_: Vec3, _: f64| vec3::ZERO);
    let e = DeformingRotorJoin::new(j, wall, still, &[], SmoothingMethod::Laplacian, tight(1e-14), 0.0);
    let e = e.err().expect("E: the join was accepted");
    println!("E: {e}");
    assert!(e.contains("interface defect"));
}
