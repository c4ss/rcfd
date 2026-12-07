//! F-416 (ADR 0476): the flexible rotor on bearings in the stationary frame. Checks Z1, Z2, J1 to J3, X1 to X3, R1, R2, O1,
//! T1, A1, A2, U1, U2, L1, G1, X0 and the negative controls N1, N3, N4 of the registration (K, S, N2 are in rcfd-post's
//! `sa_solid_rotor.rs`; B1 in `sa_rotor_default_bits.rs`).

mod common;
use common::rel;
use rcfd_fem::beam;
use rcfd_fem::rotating::Whirl;
use rcfd_fem::rotor::{Bearing, Disc, RotorModel};
use rcfd_fem::{BeamSection, Material};

struct Checks(Vec<String>);

impl Checks {
    fn new() -> Checks {
        Checks(Vec::new())
    }
    fn at_most(&mut self, name: &str, value: f64, limit: f64) {
        let ok = value <= limit;
        println!(
            "{name}: {value:.4e} (limit <= {limit:e}) {}",
            if ok { "met" } else { "MISSED" }
        );
        if !ok {
            self.0.push(format!("{name} = {value:e} > {limit:e}"));
        }
    }
    fn holds(&mut self, name: &str, ok: bool, detail: &str) {
        println!("{name}: {detail} {}", if ok { "met" } else { "MISSED" });
        if !ok {
            self.0.push(format!("{name}: {detail}"));
        }
    }
    fn finish(self) {
        assert!(self.0.is_empty(), "missed: {:#?}", self.0);
    }
}

const E: f64 = 2.0e11;
const NU: f64 = 0.3;
const KAPPA: f64 = 0.9;

fn steel(rho: f64) -> Material {
    Material::isotropic_elastic(E, NU, rho, 0.0).unwrap()
}

/// A uniform shaft of `ne` elements on `[0, l]`.
fn uniform(l: f64, ne: usize, s: BeamSection, rho: f64) -> RotorModel {
    let z: Vec<f64> = (0..=ne).map(|i| l * i as f64 / ne as f64).collect();
    let mut m = RotorModel::new(z).unwrap();
    for i in 0..ne {
        m.add_shaft(i, i + 1, s, &steel(rho)).unwrap();
    }
    m
}

// ------------------------------------------------------------------------------------------------- Z: zero speed

// ------------------------------------------------------------------------------------------------- J and X: Jeffcott

// ------------------------------------------------------------------------------------------------- R: Rayleigh shaft

// ------------------------------------------------------------------------------------------------- O: overhung disc

// ------------------------------------------------------------------------------------------------- A: anisotropic bearings

fn rotor_a(kx: f64, ky: f64) -> RotorModel {
    let mut m = uniform(0.1, 2, beam::circle_section(0.05, KAPPA).unwrap(), 0.0);
    m.add_disc(
        1,
        Disc {
            mass: 1.0,
            transverse: 0.0,
            polar: 0.0,
        },
    )
    .unwrap();
    for n in [0, 2] {
        m.add_bearing(n, Bearing::new([[kx / 2.0, 0.0], [0.0, ky / 2.0]], [[0.0; 2]; 2]))
            .unwrap();
    }
    m
}

#[test]
fn a1_a2_n3_anisotropic_bearings() {
    let mut c = Checks::new();
    let (kx, ky) = (2.0e5, 4.5e5);
    let cs = rotor_a(kx, ky).critical_speeds().unwrap();
    c.holds("A1 two critical speeds", cs.len() == 2, &format!("{}", cs.len()));
    if cs.len() == 2 {
        c.at_most("A1 against sqrt(kx/m)", rel(cs[0].speed, kx.sqrt()), 1e-3);
        c.at_most("A1 against sqrt(ky/m)", rel(cs[1].speed, ky.sqrt()), 1e-3);
        for s in &cs {
            c.holds(
                &format!("A2 {:.4e} rad/s neutral", s.speed),
                s.direction == Whirl::Neutral && s.whirl.abs() <= 1e-6,
                &format!("{:?}, whirl {:.3e}", s.direction, s.whirl),
            );
        }
    }
    let c0 = rotor_a(kx, kx).critical_speeds().unwrap();
    let dirs: Vec<Whirl> = c0.iter().map(|s| s.direction).collect();
    c.holds(
        "N3 isotropic: two equal, forward and backward",
        c0.len() == 2
            && rel(c0[0].speed, c0[1].speed) <= 1e-12
            && dirs.contains(&Whirl::Forward)
            && dirs.contains(&Whirl::Backward),
        &format!("{:?}", c0.iter().map(|s| (s.speed, s.direction)).collect::<Vec<_>>()),
    );
    c.finish();
}

// ------------------------------------------------------------------------------------------------- U: unstable band

// ------------------------------------------------------------------------------------------------- L1: sense of the orbit

// ------------------------------------------------------------------------------------------------- G1, X0
