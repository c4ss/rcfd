//! F-1509, ADR 1673, part B (amendments 5 and 6): a narrow gap between two walls shuts and opens when the mesh changes. Checks
//! G1a (no inner face between the sides), G1b (no mass passes the shut gap), G1c and G1d (nothing on one side depends on the
//! other), G2 (what each side keeps), H1 (a wall without faces) and H2 (strips on walls of two motions). Limits as registered
//! before any run. The planted faults N7 to N10 are the mutation patches beside this file.

mod valve_f1509;

use rcfd_core::vec3::{self, Vec3};
use rcfd_fv::bc::FixedValue;
use rcfd_fv::ddt::TimeScheme;
use rcfd_fv::mesh_change::{MeshChange, SPACE_TOLERANCE};
use rcfd_fv::motion_mesh::{MovingMesh, RigidMap};
use rcfd_fv::simple::Coupling;
use rcfd_fv::smoothing::{PatchClass, SmoothingMethod};
use rcfd_fv::varden::{DensityMode, IdealGas, Property, TransientSettings, VarDensitySolver, VdSettings};
use rcfd_fv::{FvGeometry, ScalarField, VectorField};
use rcfd_linalg::SolveControl;
use rcfd_mesh::gen::{box_mesh, Grading};
use rcfd_mesh::mesh::BoundarySpec;
use rcfd_mesh::motion::patch_points;
use rcfd_mesh::overlap::GapSpec;
use rcfd_mesh::wall_shape::{ShapeGeometry, ShapeKind, WallShapes};
use rcfd_mesh::{Mesh, PatchKind};
use std::f64::consts::PI;
use std::sync::Arc;
use valve_f1509::{Valve, COARSE, OTHER};

const P0: f64 = 1e5;
const T0: f64 = 300.0;
const GAP: f64 = 0.04;
const GAS: IdealGas = IdealGas { r: 287.0, cp: 1004.5 };

fn geometry(mesh: Mesh) -> Arc<FvGeometry> {
    Arc::new(FvGeometry::new(Arc::new(mesh)).unwrap().with_spaces())
}

fn open() -> Valve {
    Valve::new(GAP, false, COARSE)
}

fn shut() -> Valve {
    Valve::new(GAP, true, OTHER)
}

fn change(old: &Arc<FvGeometry>, new: &Arc<FvGeometry>, opens: bool) -> MeshChange {
    let gap = GapSpec {
        opens,
        walls: ["plate".into(), "seat".into()],
        volume: (old.mesh.total_volume() - new.mesh.total_volume()).abs(),
        separates: true,
    };
    MeshChange::with_gap(old.clone(), new.clone(), SPACE_TOLERANCE, Some(&gap))
        .unwrap_or_else(|(fault, e)| panic!("{fault:?}: {e}"))
}

fn settings(mode: DensityMode) -> VdSettings {
    let mut s = VdSettings::new(
        GAS,
        Property::Constant(1.8e-5),
        Property::Constant(0.025),
        Coupling::Simplec,
    );
    s.mode = mode;
    s.reference_pressure = P0;
    s.alpha_h = 1.0;
    s.component_diag_correction = true;
    s.transient = Some(TransientSettings {
        scheme: TimeScheme::ImplicitEuler,
        max_inner: 200,
        tol: 1e-11,
    });
    for c in [&mut s.momentum_solver, &mut s.pressure_solver, &mut s.energy_solver] {
        c.tol_rel = 1e-12;
        c.max_iter = 20_000;
    }
    s
}

/// A gas at rest at the walls with an eddy in it, at the pressure `p` and the temperature of the wall `top`.
fn gas(g: &Arc<FvGeometry>, mode: DensityMode, p: impl Fn(Vec3) -> f64, top: f64) -> VarDensitySolver {
    let mut u = VectorField::uniform("U", g, [0.0; 3]);
    for (v, x) in u.values.iter_mut().zip(g.mesh.cell_centres()) {
        *v = [5.0 * (2.0 * x[1]).sin(), 4.0 * (3.0 * x[0]).cos(), 0.0];
    }
    let mut t = ScalarField::from_fn("T", g, |x| T0 * (1.0 + 0.03 * (2.0 * x[0] + x[1]).sin()));
    for patch in g.mesh.patches().iter().filter(|p| p.kind != PatchKind::Empty) {
        u.set_bc(g, &patch.name, Box::new(FixedValue::vector([0.0; 3])))
            .unwrap();
    }
    t.set_bc(g, "top", Box::new(FixedValue::scalar(top))).unwrap();
    let p = ScalarField::from_fn("p", g, |x| if mode == DensityMode::Compressible { p(x) } else { 0.0 });
    VarDensitySolver::new(g.clone(), u, p, t, settings(mode)).unwrap()
}

/// Mass, momentum and energy (low Mach: `P V`) of the lower and the upper side, each with its half of the gap.
fn sides(s: &VarDensitySolver, of: &Valve) -> [[f64; 4]; 2] {
    let m = &s.geom.mesh;
    let p = s.absolute_pressure();
    let low = s.settings.mode == DensityMode::LowMach;
    let mut out = [[0.0; 4]; 2];
    for (c, x) in m.cell_centres().iter().enumerate() {
        let (v, r, u) = (m.cell_volumes()[c], s.rho[c], s.u.values[c]);
        let e = if low {
            r * GAS.r * s.t.values[c]
        } else {
            p[c] / (GAS.gamma() - 1.0) + 0.5 * r * vec3::dot(u, u)
        };
        let side = &mut out[usize::from(!of.below(*x))];
        for (sum, q) in side.iter_mut().zip([r, r * u[0], r * u[1], e]) {
            *sum += q * v;
        }
    }
    out
}

#[test]
fn g1a_no_inner_face_joins_the_two_sides_of_a_shut_gap() {
    let (a, b) = (geometry(open().mesh()), geometry(shut().mesh()));
    let c = change(&a, &b, false);
    let m = &c.new.mesh;
    let below: Vec<bool> = m.cell_centres().iter().map(|&x| shut().below(x)).collect();
    let across = (0..m.n_internal_faces()).filter(|&f| below[m.owner()[f]] != below[m.neighbour()[f]]);
    let n = across.count();
    println!("G1a: {n} faces (limit 0)");
    assert_eq!(n, 0);
    assert_eq!(b.spaces.as_ref().map(|s| s.count()), Some(2));
    assert!(a.spaces.is_none());
}

#[test]
fn g1b_no_mass_passes_a_shut_gap() {
    let b = geometry(shut().mesh());
    let mut s = gas(
        &b,
        DensityMode::Compressible,
        |x| if shut().below(x) { P0 } else { 2.0 * P0 },
        T0,
    );
    let first = sides(&s, &shut());
    for _ in 0..200 {
        s.advance(2e-4).unwrap();
    }
    for (name, (x, y)) in ["below", "above"].iter().zip(first.iter().zip(sides(&s, &shut()))) {
        let e = (y[0] / x[0] - 1.0).abs();
        println!("G1b {name}: {e:.2e} (limit 1e-10)");
        assert!(e <= 1e-10, "{name}: {e:e}");
    }
}

/// Largest difference below the plate: velocity over the speed of sound, pressure and temperature.
fn apart(a: &VarDensitySolver, b: &VarDensitySolver) -> f64 {
    let (p, q) = (a.absolute_pressure(), b.absolute_pressure());
    let mut worst = 0.0f64;
    for (c, x) in a.geom.mesh.cell_centres().iter().enumerate() {
        if shut().below(*x) {
            let sound = GAS.sound_speed(a.t.values[c]);
            let du = vec3::norm(vec3::sub(a.u.values[c], b.u.values[c])) / sound;
            let (dp, dt) = (q[c] / p[c] - 1.0, b.t.values[c] / a.t.values[c] - 1.0);
            worst = worst.max(du).max(dp.abs()).max(dt.abs());
        }
    }
    worst
}

#[test]
fn g1c_the_pressure_beyond_a_shut_gap_has_no_influence() {
    let g = geometry(shut().mesh());
    let [a, b] = [2.0, 4.0].map(|k| {
        let p = |x: Vec3| if shut().below(x) { P0 } else { k * P0 };
        let mut s = gas(&g, DensityMode::Compressible, p, T0);
        for _ in 0..20 {
            s.advance(2e-4).unwrap();
        }
        s
    });
    let e = apart(&a, &b);
    println!("G1c: {e:.2e} (limit 1e-8)");
    assert!(e <= 1e-8, "{e:e}");
}

#[test]
fn g1d_the_uniform_pressure_beyond_a_shut_gap_has_no_influence() {
    let g = geometry(shut().mesh());
    let [a, b] = [T0, 2.0 * T0].map(|top| {
        let mut s = gas(&g, DensityMode::LowMach, |_| P0, top);
        // a warm wall heats enough gas in this time
        s.settings.k = Property::Constant(25.0);
        for _ in 0..20 {
            s.advance(1e-2).unwrap();
        }
        s
    });
    let e = apart(&a, &b);
    let above = g.mesh.cell_centres().iter().position(|&x| !shut().below(x)).unwrap();
    let rise = b.absolute_pressure()[above] / a.absolute_pressure()[above] - 1.0;
    println!("G1d: {e:.2e} (limit 1e-8); above the plate the pressure rises by {rise:.2e} (at least 1e-2)");
    assert!(e <= 1e-8, "{e:e}");
    assert!(rise > 1e-2, "{rise:e}");
}

#[test]
fn g2_each_side_keeps_its_own_when_the_gap_shuts_and_opens() {
    for mode in [DensityMode::Compressible, DensityMode::LowMach] {
        let (a, b) = (geometry(open().mesh()), geometry(shut().mesh()));
        let p = |x: Vec3| P0 * (1.0 + 0.05 * (x[0] + 2.0 * x[1]).sin());
        let mut s = gas(&a, mode, p, T0);
        for (what, new, of, opens) in [("shut", &b, shut(), false), ("open", &a, open(), true)] {
            let was = if opens { shut() } else { open() };
            let before = sides(&s, &was);
            let old = s.geom.clone();
            let did = s.change_mesh(&change(&old, new, opens)).unwrap();
            let after = sides(&s, &of);
            for (side, (x, y)) in ["below", "above"].iter().zip(before.iter().zip(&after)) {
                // momentum of both signs: over the mass times the largest speed
                let size = [x[0], 6.5 * x[0], 6.5 * x[0], x[3]];
                let e = (0..4).map(|k| (y[k] - x[k]).abs() / size[k]).fold(0.0, f64::max);
                println!(
                    "G2 {mode:?} {what} {side}: {e:.2e} (limit 1e-10); flux {:.1e}",
                    did.left
                );
                assert!(e <= 1e-10, "{mode:?} {what} {side}: {e:e}");
            }
        }
    }
}

// ---- H1: a wall without faces -----------------------------------------------------------------------------------------

/// A prism of `n` corners on the circle of radius 0.5 and height 1 in four layers; the wall `liner` has its sides, or no
/// faces, and then `other` has them.
fn drum(n: usize, bare: bool) -> Mesh {
    let layers = 4;
    let mut points = Vec::new();
    for k in 0..=layers {
        for i in 0..n {
            let a = 2.0 * PI * i as f64 / n as f64;
            points.push([0.5 * a.cos(), 0.5 * a.sin(), k as f64 / layers as f64]);
        }
    }
    let cap = |k: usize| (0..n).map(|i| k * n + i).collect::<Vec<_>>();
    let mut round = Vec::new();
    let mut cells = Vec::new();
    for k in 0..layers {
        let mut cell = vec![cap(k), cap(k + 1)];
        for i in 0..n {
            let j = (i + 1) % n;
            let f = vec![k * n + i, k * n + j, (k + 1) * n + j, (k + 1) * n + i];
            round.push(f.clone());
            cell.push(f);
        }
        cells.push(cell);
    }
    let patch = |name: &str, faces| BoundarySpec {
        name: name.into(),
        kind: PatchKind::Wall,
        faces,
    };
    let (liner, other) = if bare { (Vec::new(), round) } else { (round, Vec::new()) };
    let patches = [
        patch("lid", vec![cap(layers)]),
        patch("floor", vec![cap(0)]),
        patch("liner", liner),
        patch("other", other),
    ];
    Mesh::from_cell_faces(points, &cells, &patches).unwrap()
}

fn technique(mesh: Mesh, moving: &[&str], classes: Vec<PatchClass>) -> MovingMesh {
    let geom = FvGeometry::new(Arc::new(mesh.clone())).unwrap();
    MovingMesh::new(
        mesh,
        geom,
        false,
        moving.iter().map(|n| n.to_string()).collect(),
        Vec::new(),
        Vec::new(),
        classes,
        SmoothingMethod::InverseDistance(1.0),
        SolveControl {
            tol_abs: 1e-16,
            tol_rel: 1e-10,
            max_iter: 5000,
        },
        Vec::new(),
        1.0,
        1.0,
        Default::default(),
    )
}

#[test]
fn h1_a_wall_without_faces_gets_its_shape_when_it_has_faces_again() {
    let classes = || {
        vec![
            PatchClass::Prescribed,
            PatchClass::Fixed,
            PatchClass::Slip,
            PatchClass::Slip,
        ]
    };
    let named = |radius: f64| {
        let at = ShapeGeometry {
            point: [0.0; 3],
            axis: [0.0, 0.0, 1.0],
            radius,
            half_angle: 0.0,
        };
        vec![("liner".to_string(), ShapeKind::Cylinder, Some(at))]
    };
    let with_faces = || FvGeometry::new(Arc::new(drum(24, false))).unwrap();
    // a wrong radius is not judged while the wall has no faces
    for (radius, fits) in [(0.5, true), (0.6, false)] {
        let mut tech = technique(drum(24, true), &["lid"], classes());
        tech.watch_walls(named(radius)).unwrap();
        let after = tech.start_from(with_faces());
        println!("H1 radius {radius}: {after:?}");
        assert_eq!(after.is_ok(), fits);
        if let Err((patch, _)) = after {
            assert_eq!(patch, "liner");
        }
    }
    let auto = [("liner".to_string(), ShapeKind::Auto, None)];
    let found = |m: &Mesh| {
        let shapes = WallShapes::new(m, &auto, &vec![false; m.n_points()], &[]).unwrap();
        shapes
            .found()
            .iter()
            .map(|(_, k, g)| (*k, g.map(|g| g.radius)))
            .collect::<Vec<_>>()
    };
    assert!(found(&drum(24, true)).is_empty());
    let after = found(&drum(24, false));
    assert_eq!(after.len(), 1, "{after:?}");
    let e = (after[0].1.unwrap() / 0.5 - 1.0).abs();
    println!("H1: {} with its radius off by {e:.2e} (limit 1e-12)", after[0].0);
    assert!(after[0].0 == "cylinder" && e <= 1e-12, "{after:?}");
}

// ---- H2: walls of two motions that share points -----------------------------------------------------------------------

#[test]
fn h2_strips_on_walls_of_two_motions_count_once() {
    let mesh = box_mesh([7, 6, 5], [1.0; 3], [Grading::Uniform; 3]).unwrap();
    let classes = |m: &Mesh| -> Vec<PatchClass> {
        let of = |n: &str| match n {
            "xmin" | "ymin" => PatchClass::Prescribed,
            _ => PatchClass::Fixed,
        };
        m.patches().iter().map(|p| of(&p.name)).collect()
    };
    let both = {
        let y = patch_points(&mesh, "ymin").unwrap();
        patch_points(&mesh, "xmin")
            .unwrap()
            .iter()
            .filter(|q| y.contains(q))
            .count()
    };
    assert!(both > 0, "the two walls share no point");
    // small against the cells: the other walls stand still
    let map = RigidMap::AxisAngle {
        origin: [0.0; 3],
        axis: [0.0, 0.0, 1.0],
        angle: 0.01,
        translation: [0.03, 0.02, 0.0],
    };
    let [each, once] = [false, true].map(|once| {
        let mut tech = technique(mesh.clone(), &["xmin", "ymin"], classes(&mesh));
        tech.own = vec![(vec!["ymin".into()], map)];
        tech.set_one_solve_per_motion(once);
        tech.points(&map).unwrap()
    });
    let far = each.iter().zip(&once).map(|(a, b)| vec3::norm(vec3::sub(*a, *b)));
    let e = far.fold(0.0, f64::max) / 3f64.sqrt();
    println!("H2: {e:.2e} (limit 1e-8)");
    assert!(e <= 1e-8, "{e:e}");
}
