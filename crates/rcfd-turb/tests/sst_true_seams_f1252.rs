//! F-1252 (ADR 1302), library checks of the option `periodic_partner = new_level` of k-omega SST: A1 (sweeps on a sector of 60
//! degrees are those on the full annulus), A2 (its control: without the option they are not), E (refusals) and P (a record of
//! the cost of a sweep). Limits as registered in ADR 1302 before this code ran; each test prints its numbers and `met` or
//! `MISSED` before its assertion.

use rcfd_core::vec3::{self, Vec3};
use rcfd_fv::bc::FixedValue;
use rcfd_fv::convection::ConvScheme;
use rcfd_fv::ddt::TimeScheme;
use rcfd_fv::{FvGeometry, ScalarField, VectorField, ZeroGradient};
use rcfd_linalg::SolveControl;
use rcfd_mesh::gen::{annulus_3d, annulus_3d_sector, Grading};
use rcfd_turb::model::SstModel;
use rcfd_turb::{
    create_model, KEpsilonVariant, MixingProfile, ModelContext, SLimiter, SaWallMode, TurbulenceModel, WallTreatment,
};
use std::f64::consts::PI;
use std::sync::Arc;
use std::time::Instant;

const NU: f64 = 0.05;
const WALLS: [&str; 2] = ["inner", "outer"];

fn swirl(p: Vec3) -> Vec3 {
    let r = p[0].hypot(p[1]);
    let s = 4.0 * (r - 1.0) * (2.0 - r) / r;
    [-p[1] * s, p[0] * s, 0.0]
}

fn context(g: &Arc<FvGeometry>) -> ModelContext {
    ModelContext {
        geom: g.clone(),
        nu: NU,
        walls: WALLS.map(String::from).to_vec(),
        k0: 0.1,
        eps0: 1.0,
        omega0: 5.0,
        nutilde0: 0.1,
        variant: KEpsilonVariant::Standard,
        wall_treatment: WallTreatment::Smooth,
        sa_wall_mode: SaWallMode::Auto,
        sa_limiter: SLimiter::Allmaras,
        sa_negative: true,
        kappa: 0.41,
        e_wall: 9.8,
        convection: ConvScheme::Upwind,
        relax_turb: 0.7,
        relax_nut: 0.5,
        wall_damping: false,
        length_scale: 0.5,
        mixing_profile: MixingProfile::Linear,
        time_accurate: false,
    }
}

/// The model of set-up A, its velocity and its flux on `nt` chords (of 60 degrees or of the circle), `nr` and `nz` cells.
struct Swirl {
    model: SstModel,
    u: VectorField,
    phi: Vec<f64>,
}

fn set_up(sector: bool, [nt, nr, nz]: [usize; 3], new_level: bool) -> Swirl {
    let mesh = if sector {
        annulus_3d_sector(nt, nr, nz, 1.0, 2.0, 0.1, PI / 3.0, Grading::Uniform)
    } else {
        annulus_3d(6 * nt, nr, nz, 1.0, 2.0, 0.1, 0.0, Grading::Uniform)
    };
    let g = Arc::new(FvGeometry::new(Arc::new(mesh.unwrap())).unwrap());
    let mut model = SstModel::new(&context(&g)).unwrap();
    let m = &mut model.m;
    m.solver = SolveControl {
        tol_abs: 1e-300,
        tol_rel: 1e-14,
        max_iter: 1000,
    };
    m.k = ScalarField::from_fn("k", &g, |p| 0.1 * (1.0 + 0.5 * (6.0 * p[1].atan2(p[0]) + 0.4).sin()));
    m.omega = ScalarField::from_fn("omega", &g, |p| {
        5.0 * (1.0 + 0.3 * (6.0 * p[1].atan2(p[0]) + 1.0).sin())
    });
    let mut u = VectorField::from_fn("U", &g, swirl);
    for w in WALLS {
        m.k.set_bc(&g, w, Box::new(ZeroGradient)).unwrap();
        m.omega.set_bc(&g, w, Box::new(ZeroGradient)).unwrap();
        u.set_bc(&g, w, Box::new(FixedValue::vector([0.0; 3]))).unwrap();
    }
    for w in ["zmin", "zmax"] {
        u.set_bc(&g, w, Box::new(ZeroGradient)).unwrap();
    }
    model.set_option("periodic_diffusivity", "pair").unwrap();
    if new_level {
        model.set_option("periodic_partner", "new_level").unwrap();
    }
    let mesh = &g.mesh;
    let phi = (mesh.face_centres().iter().zip(mesh.face_area_vectors()))
        .map(|(x, s)| vec3::dot(swirl(*x), *s))
        .collect();
    Swirl { model, u, phi }
}

impl Swirl {
    fn sweep(&mut self) {
        self.model.update(&self.u, &self.phi);
    }

    fn fields(&self) -> [&[f64]; 3] {
        let m = &self.model.m;
        [&m.k.values, &m.omega.values, &m.nut]
    }
}

/// k, omega and nu_t of the sector `a` against the first sixth of the annulus `b`; NaN counts as infinite.
fn apart(a: &Swirl, b: &Swirl) -> [f64; 3] {
    let (a, b) = (a.fields(), b.fields());
    [0, 1, 2].map(|i| {
        let (mut d, mut top) = (0.0f64, 0.0f64);
        for (x, y) in a[i].iter().zip(b[i]) {
            let e = (x - y).abs();
            d = if e.is_nan() { f64::INFINITY } else { d.max(e) };
            top = top.max(y.abs());
        }
        d / top
    })
}

fn met(id: &str, ok: bool, what: String) -> bool {
    println!("{id}: {what} -> {}", if ok { "met" } else { "MISSED" });
    ok
}

const A: [usize; 3] = [4, 6, 1];

/// The set-up is the one meant: the same cells, a flux through the seam, no wall cell with a prescribed omega.
#[test]
fn a0_set_up() {
    let (mut s, a) = (set_up(true, A, true), set_up(false, A, false));
    let (gs, ga) = (s.model.m.geom.clone(), a.model.m.geom.clone());
    for (x, y) in gs.mesh.cell_centres().iter().zip(ga.mesh.cell_centres()) {
        assert!(vec3::norm(vec3::sub(*x, *y)) <= 1e-14);
    }
    let seam = gs.mesh.patch("theta_min").unwrap();
    assert!(seam.faces().all(|f| s.phi[f].abs() > 1e-4));
    s.sweep();
    assert!(s.model.m.y_plus().iter().all(|y| *y > 0.0 && *y < 5.0));
}

#[test]
fn a1_sector_is_the_annulus() {
    let mut ok = true;
    for (name, scheme, steps, sweeps) in [
        ("Euler", Some(TimeScheme::ImplicitEuler), 4, 2),
        ("BDF2", Some(TimeScheme::Bdf2), 4, 2),
        ("steady", None, 1, 5),
    ] {
        let mut runs = [set_up(true, A, true), set_up(false, A, false)];
        let mut worst = [0.0f64; 3];
        for _ in 0..steps {
            if let Some(t) = scheme {
                runs.iter_mut().for_each(|r| r.model.m.begin_step(0.05, t));
            }
            for _ in 0..sweeps {
                runs.iter_mut().for_each(Swirl::sweep);
                let d = apart(&runs[0], &runs[1]);
                (0..3).for_each(|i| worst[i] = worst[i].max(d[i]));
            }
        }
        let [k, omega, nut] = worst;
        ok &= met(
            "A1",
            worst.iter().all(|x| *x <= 1e-12),
            format!("{name}: k {k:.2e}, omega {omega:.2e}, nut {nut:.2e} (1e-12 each)"),
        );
    }
    assert!(ok);
}

#[test]
fn a2_without_the_option_the_partner_lags() {
    let mut runs = [set_up(true, A, false), set_up(false, A, false)];
    for r in &mut runs {
        r.model.m.begin_step(0.05, TimeScheme::ImplicitEuler);
        r.sweep();
    }
    let k = apart(&runs[0], &runs[1])[0];
    assert!(met("A2", k >= 1e-6, format!("k {k:.2e} (at least 1e-6)")));
}

#[test]
fn e_refusals() {
    let mut s = set_up(true, A, false);
    let e = s.model.set_option("periodic_partner", "implicit").unwrap_err();
    println!("E: {e}");
    assert!(e.contains("periodic_partner = 'implicit'"), "{e}");
    assert!(s.model.set_option("periodic_partner", "lagged").is_ok());
    let mut other = create_model("k_epsilon", &context(&s.model.m.geom)).unwrap();
    let e = other.set_option("periodic_partner", "new_level").unwrap_err();
    println!("E: {e}");
    assert!(e.contains("no option 'periodic_partner'"), "{e}");
}

/// The time of a sweep on 32000 cells; nothing is asserted.
#[test]
#[ignore = "record P of ADR 1302: a time"]
fn p_cost_of_a_sweep() {
    for round in 0..3 {
        for new_level in [false, true] {
            let mut s = set_up(true, [40, 80, 10], new_level);
            s.model.m.solver.tol_rel = 1e-6;
            s.model.m.begin_step(1e-3, TimeScheme::ImplicitEuler);
            s.sweep();
            let t = Instant::now();
            (0..20).for_each(|_| s.sweep());
            let ms = t.elapsed().as_secs_f64() / 20.0 * 1e3;
            println!("P round {round}, new_level {new_level}: {ms:.1} ms per sweep");
        }
    }
}
