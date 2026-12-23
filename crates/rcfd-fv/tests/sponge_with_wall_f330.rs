//! F-330 (ADR 1429), rows L: the step limit of a sponge in `max_dt` (L1 to L3), the step with a sponge and a
//! mass-spring-damper wall together (L4) and what is refused (L5). Units: density, sound speed and `rho c` of the gas at
//! rest are 1. Limits are the registered ones of ADR 1429.

use rcfd_fv::compressible::{to_prim, CompBc, CompSettings, CompressibleSolver, Gas, Prim, RkScheme};
use rcfd_fv::compressible_bc::MsdWall;
use rcfd_fv::sponge::{rate_max_for_reflection, MatchedOptions, Sponge, SpongeForm, SpongeLayer};
use rcfd_fv::FvGeometry;
use rcfd_mesh::gen::box_2d;
use std::sync::Arc;

const AIR: Gas = Gas { gamma: 1.4 };
const P0: f64 = 1.0 / 1.4;
const EPS: f64 = 1e-4 * P0;

fn ambient() -> Prim {
    Prim {
        rho: 1.0,
        u: [0.0; 3],
        p: P0,
    }
}

/// The exact isentropic simple wave with the pressure `P0 + dp` travelling along `+x`.
fn simple_wave(dp: f64) -> Prim {
    let r = (P0 + dp) / P0;
    Prim {
        rho: r.powf(1.0 / 1.4),
        u: [5.0 * (r.powf(0.4 / 2.8) - 1.0), 0.0, 0.0],
        p: P0 + dp,
    }
}

/// Set-up N: 240 cells on 1.2, a pulse of width 0.04 at 0.5.
fn tube(settings: CompSettings) -> CompressibleSolver {
    let geom = FvGeometry::new(Arc::new(box_2d(240, 1, 1.2, 0.005, false, false).unwrap())).unwrap();
    let init = |x: [f64; 3]| simple_wave(EPS * (-((x[0] - 0.5) / 0.04).powi(2)).exp());
    let mut s = CompressibleSolver::new(geom, AIR, settings, init).unwrap();
    s.set_bc("xmin", CompBc::Fixed(ambient())).unwrap();
    s
}

/// A layer that ends at `xmax`.
fn layer(thickness: f64, r0: f64) -> SpongeLayer {
    SpongeLayer {
        origin: [1.2 - thickness, 0.0, 0.0],
        normal: [1.0, 0.0, 0.0],
        thickness,
        rate_max: rate_max_for_reflection(thickness, 1.0, r0, 2.0).unwrap(),
        exponent: 2.0,
    }
}

fn sponge(s: &CompressibleSolver, l: &SpongeLayer, form: SpongeForm) -> Sponge {
    Sponge {
        reference: ambient(),
        rate: l.rates(&s.geom).unwrap(),
        form,
    }
}

const N: [f64; 3] = [1.0, 0.0, 0.0];

fn shifted(shift: f64, along: f64) -> SpongeForm {
    SpongeForm::MatchedShifted(MatchedOptions {
        normal: N,
        shift,
        along,
        second: None,
    })
}

fn bits(s: &CompressibleSolver) -> Vec<u64> {
    s.u.iter().flat_map(|c| c.iter().map(|x| x.to_bits())).collect()
}

/// L1 and L2: a layer whose rate does not limit the step leaves `max_dt` as it is; a steep one sets it to `1/s`.
#[test]
fn l1_l2_the_rate_of_the_sponge_limits_the_step() {
    let mut s = tube(CompSettings::default());
    let free = s.max_dt();
    assert_eq!(s.sponge_dt_limit(), f64::INFINITY);
    let l = layer(0.2, 1e-6);
    for form in [
        SpongeForm::Plain,
        SpongeForm::Matched { normal: N },
        shifted(0.25, 0.05),
    ] {
        let sp = sponge(&s, &l, form);
        s.set_sponge(Some(sp)).unwrap();
        println!(
            "L1 {form:?}: max_dt {:.6e}, limit {:.6e}",
            s.max_dt(),
            s.sponge_dt_limit()
        );
        assert_eq!(s.max_dt().to_bits(), free.to_bits(), "L1 {form:?}");
    }
    let steep = layer(0.01, 1e-12);
    let top = steep.rates(&s.geom).unwrap().into_iter().fold(0.0, f64::max);
    for (form, want) in [
        (SpongeForm::Plain, 1.0 / top),
        (SpongeForm::Matched { normal: N }, 1.0 / top),
        (shifted(500.0, 2.0), 1.0 / (top * 2.0 + 500.0)),
    ] {
        let sp = sponge(&s, &steep, form);
        s.set_sponge(Some(sp)).unwrap();
        println!(
            "L2 {form:?}: max_dt {:.6e}, CFL step {free:.6e}, 1/s {want:.6e}",
            s.max_dt()
        );
        assert_eq!(s.max_dt(), want, "L2 {form:?}");
        assert!(want < free);
        let still = vec![0.0; s.geom.mesh.n_faces()];
        assert_eq!(s.max_dt_moving(&still).unwrap(), want, "L2 moving {form:?}");
    }
}

/// L3: with the limit a pulse runs into the steep layer before a rigid wall without blowing up.
#[test]
fn l3_a_steep_layer_is_stable() {
    let mut s = tube(CompSettings::default());
    let sp = sponge(&s, &layer(0.01, 1e-12), SpongeForm::Plain);
    s.set_sponge(Some(sp)).unwrap();
    let mut top = 0.0f64;
    while s.time < 1.6 {
        let dt = s.max_dt();
        s.step(dt).unwrap_or_else(|e| panic!("L3 at t = {}: {e}", s.time));
        for c in &s.u {
            let p = to_prim(AIR, c).p;
            assert!(p.is_finite());
            top = top.max((p - P0).abs() / EPS);
        }
    }
    println!("L3: {} steps, largest |p - p0| / eps = {top:.4} (<= 2.05)", s.steps);
    assert!(top <= 2.05, "L3 {top}");
}

/// L4: the merged step is the walled step for a sponge that does nothing, and the sponged step with the impedance boundary
/// for a wall without mass and spring, bit for bit, for every form and scheme.
#[test]
fn l4_the_merged_step_is_bit_identical_in_its_two_limits() {
    let wall = MsdWall {
        p: P0,
        r: 0.5,
        m: 0.3,
        k: 50.0,
    };
    let damper = MsdWall {
        p: P0,
        r: 3.0,
        m: 0.0,
        k: 0.0,
    };
    // the layer in front of xmin, where the reflected pulse goes; it covers the start of the pulse as well
    let left = SpongeLayer {
        origin: [0.45, 0.0, 0.0],
        normal: [-1.0, 0.0, 0.0],
        thickness: 0.45,
        rate_max: 40.0,
        exponent: 2.0,
    };
    let start = |rk: RkScheme| {
        let d = CompSettings::default();
        tube(CompSettings {
            rk,
            limiter: if matches!(rk, RkScheme::Euler) { None } else { d.limiter },
            ..d
        })
    };
    let run = |a: &mut CompressibleSolver, b: &mut CompressibleSolver, what: &str| {
        for step in 0..1000 {
            let (da, db) = (a.max_dt(), b.max_dt());
            assert_eq!(da.to_bits(), db.to_bits(), "{what}: step {step}");
            a.step(da).unwrap();
            b.step(db).unwrap();
        }
        assert!(bits(a) == bits(b), "{what}: the states differ");
    };
    for rk in [RkScheme::Euler, RkScheme::Rk2, RkScheme::Rk3] {
        for form in [
            SpongeForm::Plain,
            SpongeForm::Matched { normal: N },
            shifted(0.25, 0.05),
        ] {
            let what = format!("L4 {rk:?} {form:?}");
            // a sponge that does nothing
            let (mut a, mut b) = (start(rk), start(rk));
            a.set_msd_wall("xmax", Some(wall)).unwrap();
            b.set_msd_wall("xmax", Some(wall)).unwrap();
            let mut nothing = sponge(&a, &left, form);
            nothing.rate.fill(0.0);
            a.set_sponge_with_walls(nothing).unwrap();
            run(&mut a, &mut b, &what);
            assert_eq!(a.msd_wall_state("xmax").unwrap(), b.msd_wall_state("xmax").unwrap());
            assert!(
                a.msd_wall_state("xmax").unwrap()[0][0] != 0.0,
                "{what}: the wall did not move"
            );
            // a wall that is the impedance boundary, with a working sponge
            let (mut a, mut b) = (start(rk), start(rk));
            a.set_msd_wall("xmax", Some(damper)).unwrap();
            let sp = sponge(&a, &left, form);
            a.set_sponge_with_walls(sp.clone()).unwrap();
            b.set_bc("xmax", CompBc::Impedance { p: P0, z: 3.0 }).unwrap();
            b.set_sponge(Some(sp)).unwrap();
            run(&mut a, &mut b, &what);
            assert_eq!(a.sponge_memories(), b.sponge_memories(), "{what}: memories");
            let mut free = start(rk);
            free.set_bc("xmax", CompBc::Impedance { p: P0, z: 3.0 }).unwrap();
            for _ in 0..1000 {
                let dt = free.max_dt();
                free.step(dt).unwrap();
            }
            assert!(bits(&free) != bits(&a), "{what}: the sponge does nothing");
        }
    }
    println!("L4: 9 combinations of form and scheme, 1000 steps, bit-identical in both limits");
}

/// L5: the refusals.
#[test]
fn l5_refusals() {
    let mut s = tube(CompSettings::default());
    let wall = MsdWall {
        p: P0,
        r: 3.0,
        m: 4e-4,
        k: 0.0,
    };
    let sp = sponge(&s, &layer(0.2, 1e-6), SpongeForm::Plain);
    s.set_msd_wall("xmax", Some(wall)).unwrap();
    let e = s.set_sponge(Some(sp.clone())).unwrap_err().to_string();
    assert!(e.contains("set_sponge_with_walls"), "{e}");
    let mut bad = sp.clone();
    bad.rate[0] = -1.0;
    assert!(s.set_sponge_with_walls(bad).is_err());
    assert!(s.sponge().is_none());
    s.set_sponge_with_walls(sp).unwrap();
    let e = s.set_msd_wall("xmin", Some(wall)).unwrap_err().to_string();
    assert!(e.contains("set_sponge_with_walls"), "{e}");
    let lim = s.msd_dt_limit();
    assert_eq!(s.max_dt(), lim);
    assert!(s.step(2.0 * lim).is_err(), "a step above the limit of the wall");
    assert_eq!(s.steps, 0);
    s.step(lim).unwrap();
}
