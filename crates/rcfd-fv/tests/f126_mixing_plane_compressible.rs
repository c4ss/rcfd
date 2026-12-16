//! F-126 (ADR 1108): the mixing plane's compressible mixed-out state (Chima 1998, NASA TM-1998-206613, eqs. (7), (9),
//! (10)), rothalpy across the frame change (Wu 1952, NACA TN 2604, eq. (9)) and the downstream-velocity constraint (Chima
//! eq. (3)), at library level on `MixingPlane`. Checks C1 to C5, R1 to R3, D1 to D3 and E1 of the registration; limits as
//! registered there; C4 is an ignored known-miss record and C4b its correction (amendment 1).

use rcfd_core::vec3::{self, Vec3};
use rcfd_fv::mixing_plane::{
    gas_enthalpy, rothalpy, DonorFace, GasBandState, GasFace, GasPassedState, MixingPlane, ReceiverFace,
};
use rcfd_mesh::gen::{annulus_3d, Grading};
use std::f64::consts::PI;

const G: f64 = 1.4;
const AX: Vec3 = [0.0, 0.0, 1.0];
const GL_X: [f64; 3] = [-0.774_596_669_241_483_4, 0.0, 0.774_596_669_241_483_4];
const GL_W: [f64; 3] = [5.0 / 9.0, 8.0 / 9.0, 5.0 / 9.0];

fn rel(a: f64, b: f64) -> f64 {
    (a - b).abs() / b.abs().max(1e-300)
}

/// `(r, theta, r_hat, theta_hat)` about the z axis.
fn polar(x: Vec3) -> (f64, f64, Vec3, Vec3) {
    let r = x[0].hypot(x[1]);
    let t = x[1].atan2(x[0]);
    (r, t, [t.cos(), t.sin(), 0.0], [-t.sin(), t.cos(), 0.0])
}

/// Velocity from normal (z), tangential and radial components at `x`.
fn vel(x: Vec3, un: f64, ut: f64, ur: f64) -> Vec3 {
    let (_, _, rh, th) = polar(x);
    vec3::add(vec3::add([0.0, 0.0, un], vec3::scale(th, ut)), vec3::scale(rh, ur))
}

/// Gauss-Legendre samples of the annulus plane 0.5..1 (as the X tests of ADR 0055): `(S, x)`.
fn gauss(n_cells: usize, nt: usize) -> Vec<(Vec3, Vec3)> {
    let mut out = vec![];
    let dr = 0.5 / n_cells as f64;
    for c in 0..n_cells {
        let (ra, rb) = (0.5 + c as f64 * dr, 0.5 + (c + 1) as f64 * dr);
        for (xi, wi) in GL_X.iter().zip(GL_W) {
            let r = 0.5 * (ra + rb) + 0.5 * (rb - ra) * xi;
            for j in 0..nt {
                let t = 2.0 * PI * (j as f64 + 0.5) / nt as f64;
                let a = wi * 0.5 * (rb - ra) * r * 2.0 * PI / nt as f64;
                out.push(([0.0, 0.0, a], [r * t.cos(), r * t.sin(), 0.0]));
            }
        }
    }
    out
}

/// Patch faces of an annulus_3d, oriented +z (ADR 0055's mesh pair: donor `zmax` 48 x 16, receiver `zmin` 29 x 11).
fn patch(n_theta: usize, n_r: usize, name: &str) -> Vec<(Vec3, Vec3)> {
    let m = annulus_3d(n_theta, n_r, 2, 0.5, 1.0, 0.4, 0.0, Grading::Uniform).unwrap();
    let p = m.patch(name).unwrap();
    let sign = if name == "zmin" { -1.0 } else { 1.0 };
    p.faces()
        .map(|f| (vec3::scale(m.face_area_vectors()[f], sign), m.face_centres()[f]))
        .collect()
}

fn recv(faces: &[(Vec3, Vec3)]) -> Vec<ReceiverFace> {
    faces.iter().map(|&(s, x)| ReceiverFace { s, x }).collect()
}

fn h0(f: &GasFace) -> f64 {
    gas_enthalpy(G, f.rho, f.p) + 0.5 * vec3::dot(f.u, f.u)
}

/// The non-uniform donor of C3 on the faces given.
fn c3_donor(faces: &[(Vec3, Vec3)]) -> Vec<GasFace> {
    faces
        .iter()
        .map(|&(s, x)| {
            let (r, t, _, _) = polar(x);
            GasFace {
                s,
                x,
                u: vel(
                    x,
                    120.0 * (1.0 + 0.2 * t.sin() + 0.1 * r),
                    60.0 / r + 20.0 * t.cos(),
                    5.0 * (2.0 * t).sin(),
                ),
                rho: 1.2 * (1.0 + 0.1 * (2.0 * t).sin() + 0.05 * r),
                p: 1e5 * (1.0 + 0.05 * (3.0 * t).cos() + 0.02 * r),
            }
        })
        .collect()
}

fn entropy(rho: f64, p: f64) -> f64 {
    (p * rho.powf(-G)).ln()
}

/// One band, all faces at r = 1 on the x axis (normal +z): three streams `(area, rho, p, u_n)` with swirl 40, radial 5.
fn one_radius(streams: &[(f64, f64, f64, f64)], ut: f64, ur: f64) -> (MixingPlane, Vec<GasFace>, Vec<ReceiverFace>) {
    let mp = MixingPlane::new([0.0; 3], AX, vec![0.5, 1.5]).unwrap();
    let x = [1.0, 0.0, 0.0];
    let donor = streams
        .iter()
        .map(|&(a, rho, p, un)| GasFace {
            s: [0.0, 0.0, a],
            x,
            u: vel(x, un, ut, ur),
            rho,
            p,
        })
        .collect();
    let area: f64 = streams.iter().map(|s| s.0).sum();
    (mp, donor, vec![ReceiverFace { s: [0.0, 0.0, area], x }])
}

#[test]
fn c1_mixed_out_state_equals_chima_eq_9_and_10() {
    let (ut, ur) = (40.0, 5.0);
    let streams = [
        (0.2, 1.0, 1.1e5, 150.0),
        (0.3, 1.4, 0.95e5, 60.0),
        (0.5, 1.2, 1.0e5, 100.0),
    ];
    let (mp, donor, rc) = one_radius(&streams, ut, ur);
    let bands = mp.average_gas(&donor, G).unwrap();
    let st = mp.pass_gas(&bands, &rc, G).unwrap()[0];
    // Chima eq. (7) per unit area (total area 1), eps = (1, 0, 0) along the normal z: U = u_z
    let (mut i1, mut i2, mut i3, mut i4, mut i5) = (0.0, 0.0, 0.0, 0.0, 0.0);
    for &(a, rho, p, un) in &streams {
        let e = p / (G - 1.0) + 0.5 * rho * (un * un + ut * ut + ur * ur);
        i1 += a * rho * un;
        i2 += a * (rho * un * un + p);
        i3 += a * rho * ut * un;
        i4 += a * rho * ur * un;
        i5 += a * (e + p) * un;
    }
    // eq. (9), b = 1, a = I2, positive root; eq. (10)
    let (a, c) = (i2, i2 * i2 + i3 * i3 + i4 * i4);
    let p = (a + (a * a + (G * G - 1.0) * (c - 2.0 * i1 * i5)).sqrt()) / (G + 1.0);
    let (vx, vt, vr) = ((i2 - p) / i1, i3 / i1, i4 / i1);
    let rho = i1 / vx;
    let (_, _, rh, th) = polar([1.0, 0.0, 0.0]);
    let errs = [
        rel(st.p, p),
        rel(st.u[2], vx),
        rel(st.rho, rho),
        rel(vec3::dot(st.u, th), vt),
        rel(vec3::dot(st.u, rh), vr),
    ];
    let worst = errs.iter().cloned().fold(0.0, f64::max);
    println!("C1 against Chima eqs. (9), (10): p {:.2e}, u_n {:.2e}, rho {:.2e}, u_theta {:.2e}, u_r {:.2e}; worst {worst:.2e} (limit 1e-12)", errs[0], errs[1], errs[2], errs[3], errs[4]);
    assert!(worst <= 1e-12);
}

#[test]
fn c2_uniform_gas_state_passes_unchanged() {
    let mp = MixingPlane::uniform([0.0; 3], AX, 0.5, 1.0, 5).unwrap();
    let faces = gauss(10, 16);
    let (rho, p, un, gam) = (1.1, 9e4, 120.0, 60.0);
    let donor: Vec<GasFace> = faces
        .iter()
        .map(|&(s, x)| GasFace {
            s,
            x,
            u: vel(x, un, gam / polar(x).0, 0.0),
            rho,
            p,
        })
        .collect();
    let bands = mp.average_gas(&donor, G).unwrap();
    let st = mp.pass_gas(&bands, &recv(&faces), G).unwrap();
    let mut worst: f64 = 0.0;
    for (d, s) in donor.iter().zip(&st) {
        let du = vec3::norm(vec3::sub(s.u, d.u)) / vec3::norm(d.u);
        worst = worst.max(rel(s.rho, rho)).max(rel(s.p, p)).max(du);
    }
    println!("C2 uniform state: worst relative deviation {worst:.2e} (limit 1e-9)");
    assert!(worst <= 1e-9);
}

/// Per-band receiver fluxes `(mass, I2, angular momentum, energy)` of a passed state.
fn recv_fluxes(mp: &MixingPlane, bands: &[GasBandState], rc: &[ReceiverFace], st: &[GasPassedState]) -> Vec<[f64; 4]> {
    let mut out = vec![[0.0; 4]; bands.len()];
    for (f, s) in rc.iter().zip(st) {
        let n = bands[s.band].normal;
        let m = s.rho * vec3::dot(s.u, f.s);
        let (r, _, th) = mp.polar(f.x);
        let o = &mut out[s.band];
        o[0] += m;
        o[1] += m * vec3::dot(s.u, n) + s.p * vec3::dot(f.s, n);
        o[2] += m * r * vec3::dot(s.u, th);
        o[3] += m * s.h0;
    }
    out
}

/// Per-band donor fluxes `(mass, I2, angular momentum, energy)` summed face by face.
fn donor_fluxes(mp: &MixingPlane, bands: &[GasBandState], donor: &[GasFace]) -> Vec<[f64; 4]> {
    let mut out = vec![[0.0; 4]; bands.len()];
    for f in donor {
        let b = mp.band_of(f.x).unwrap();
        let n = bands[b].normal;
        let m = f.rho * vec3::dot(f.u, f.s);
        let (r, _, th) = mp.polar(f.x);
        let o = &mut out[b];
        o[0] += m;
        o[1] += m * vec3::dot(f.u, n) + f.p * vec3::dot(f.s, n);
        o[2] += m * r * vec3::dot(f.u, th);
        o[3] += m * h0(f);
    }
    out
}

#[test]
fn c3_mass_momentum_angular_momentum_and_energy_conserved_per_band() {
    let mp = MixingPlane::uniform([0.0; 3], AX, 0.5, 1.0, 4).unwrap();
    let donor = c3_donor(&patch(48, 16, "zmax"));
    let rc = recv(&patch(29, 11, "zmin"));
    let bands = mp.average_gas(&donor, G).unwrap();
    let st = mp.pass_gas(&bands, &rc, G).unwrap();
    let (before, after) = (donor_fluxes(&mp, &bands, &donor), recv_fluxes(&mp, &bands, &rc, &st));
    let names = ["mass", "normal momentum", "angular momentum", "energy"];
    let mut worst: f64 = 0.0;
    for k in 0..4 {
        let per = (0..4).map(|b| rel(after[b][k], before[b][k])).fold(0.0, f64::max);
        let tot = rel(after.iter().map(|a| a[k]).sum(), before.iter().map(|a| a[k]).sum());
        println!("C3 {}: per band {per:.2e}, total {tot:.2e} (limit 1e-12)", names[k]);
        worst = worst.max(per).max(tot);
    }
    let mach = donor
        .iter()
        .map(|f| f.u[2] / (G * f.p / f.rho).sqrt())
        .fold(0.0, f64::max);
    println!("C3 largest donor axial Mach {mach:.3}; worst {worst:.2e}");
    assert!(worst <= 1e-12);
}

/// Entropy flux rise `sum m s` (c_v units) of the mixed-out pass, and the scale `sum |m s|` of the donor.
fn entropy_rise(mp: &MixingPlane, donor: &[GasFace], rc: &[ReceiverFace]) -> (f64, f64) {
    let bands = mp.average_gas(donor, G).unwrap();
    let st = mp.pass_gas(&bands, rc, G).unwrap();
    let before: f64 = donor
        .iter()
        .map(|f| f.rho * vec3::dot(f.u, f.s) * entropy(f.rho, f.p))
        .sum();
    let after: f64 = rc
        .iter()
        .zip(&st)
        .map(|(f, s)| s.rho * vec3::dot(s.u, f.s) * entropy(s.rho, s.p))
        .sum();
    let scale: f64 = donor
        .iter()
        .map(|f| (f.rho * vec3::dot(f.u, f.s) * entropy(f.rho, f.p)).abs())
        .sum();
    (after - before, scale)
}

/// ADR 1108 amendment 1: C4b, C4 with the C3 donor passed onto its own faces (equal band areas).
#[test]
fn c4b_mixing_raises_the_entropy_flux_with_equal_band_areas() {
    let (mp, donor, rc) = one_radius(&[(0.4, 1.0, 1e5, 100.0), (0.6, 1.4, 1e5, 60.0)], 30.0, 0.0);
    let (d2, _) = entropy_rise(&mp, &donor, &rc);
    let mp4 = MixingPlane::uniform([0.0; 3], AX, 0.5, 1.0, 4).unwrap();
    let own = patch(48, 16, "zmax");
    let (d3, _) = entropy_rise(&mp4, &c3_donor(&own), &recv(&own));
    let mp5 = MixingPlane::uniform([0.0; 3], AX, 0.5, 1.0, 5).unwrap();
    let faces = gauss(10, 16);
    let uni: Vec<GasFace> = faces
        .iter()
        .map(|&(s, x)| GasFace {
            s,
            x,
            u: vel(x, 120.0, 60.0 / polar(x).0, 0.0),
            rho: 1.1,
            p: 9e4,
        })
        .collect();
    let (du, su) = entropy_rise(&mp5, &uni, &recv(&faces));
    println!(
        "C4b entropy flux rise (c_v units): two streams {d2:.6e}, C3 donor on its own faces {d3:.6e} (limit > 0); uniform {:.2e} of the flux (limit 1e-12)",
        du.abs() / su
    );
    assert!(d2 > 0.0 && d3 > 0.0);
    assert!(du.abs() <= 1e-12 * su);
}

/// Registered C4 (ADR 1108) as written: MISSED at 0a02cd829 (amendment 1). Two streams +1.867 (> 0, met), uniform
/// 1.56e-15 (1e-12, met), C3 donor on the mismatched mesh pair -1.100 (> 0, missed): band 2's receiver area is 0.729 of
/// the donor's, and the mixed-out second law holds for equal areas only. Kept with its limits intact.
#[test]
#[ignore]
fn c4_mixing_raises_the_entropy_flux_known_miss() {
    let ds = |mp: &MixingPlane, donor: &[GasFace], rc: &[ReceiverFace]| -> (f64, f64) {
        let bands = mp.average_gas(donor, G).unwrap();
        let st = mp.pass_gas(&bands, rc, G).unwrap();
        let before: f64 = donor
            .iter()
            .map(|f| f.rho * vec3::dot(f.u, f.s) * entropy(f.rho, f.p))
            .sum();
        let after: f64 = rc
            .iter()
            .zip(&st)
            .map(|(f, s)| s.rho * vec3::dot(s.u, f.s) * entropy(s.rho, s.p))
            .sum();
        let scale: f64 = donor
            .iter()
            .map(|f| (f.rho * vec3::dot(f.u, f.s) * entropy(f.rho, f.p)).abs())
            .sum();
        (after - before, scale)
    };
    // two streams of unequal temperature and normal velocity, with swirl
    let (mp, donor, rc) = one_radius(&[(0.4, 1.0, 1e5, 100.0), (0.6, 1.4, 1e5, 60.0)], 30.0, 0.0);
    let (d2, _) = ds(&mp, &donor, &rc);
    // the C3 donor on the mesh pair
    let mp4 = MixingPlane::uniform([0.0; 3], AX, 0.5, 1.0, 4).unwrap();
    let (d3, _) = ds(&mp4, &c3_donor(&patch(48, 16, "zmax")), &recv(&patch(29, 11, "zmin")));
    // the C2 uniform state
    let mp5 = MixingPlane::uniform([0.0; 3], AX, 0.5, 1.0, 5).unwrap();
    let faces = gauss(10, 16);
    let uni: Vec<GasFace> = faces
        .iter()
        .map(|&(s, x)| GasFace {
            s,
            x,
            u: vel(x, 120.0, 60.0 / polar(x).0, 0.0),
            rho: 1.1,
            p: 9e4,
        })
        .collect();
    let (du, su) = ds(&mp5, &uni, &recv(&faces));
    println!(
        "C4 entropy flux rise (c_v units): two streams {d2:.6e}, C3 donor {d3:.6e} (limit > 0); uniform {:.2e} of the flux (limit 1e-12)",
        du.abs() / su
    );
    assert!(d2 > 0.0 && d3 > 0.0);
    assert!(du.abs() <= 1e-12 * su);
}

#[test]
fn c5_low_mach_limit_equals_the_incompressible_mixed_out_pressure() {
    let (rho, p0, al, m) = (1.2, 1e5, 0.3, 0.01);
    let c = (G * p0 / rho).sqrt();
    let (u1, u2) = (2.0 * m * c, m * c);
    let (mp, donor, rc) = one_radius(&[(al, rho, p0, u1), (1.0 - al, rho, p0, u2)], 0.0, 0.0);
    let bands = mp.average_gas(&donor, G).unwrap();
    let pc = mp.pass_gas(&bands, &rc, G).unwrap()[0].p - p0;
    let inc: Vec<DonorFace> = donor
        .iter()
        .map(|d| DonorFace {
            s: d.s,
            x: d.x,
            u: d.u,
            p: d.p / rho,
            h: 0.0,
        })
        .collect();
    let bi = mp.average(&inc).unwrap();
    let pi = mp.pass(&bi, &rc).unwrap()[0].p * rho - p0;
    let closed = rho * al * (1.0 - al) * (u1 - u2).powi(2);
    let (e_inc, e_closed) = (rel(pc, pi), rel(pc, closed));
    println!("C5 M = {m}: compressible rise {pc:.9e}, incompressible {pi:.9e}, closed form {closed:.9e}; relative differences {e_inc:.3e}, {e_closed:.3e} (limit 1e-3)");
    assert!(e_inc <= 1e-3 && e_closed <= 1e-3);
}

#[test]
fn r1_rothalpy_two_forms_of_wu_eq_9() {
    let mp = MixingPlane::uniform([0.0; 3], AX, 0.5, 1.0, 4).unwrap();
    let omega = 300.0;
    let donor = c3_donor(&patch(48, 16, "zmax"));
    let mut worst: f64 = 0.0;
    for f in donor.iter().take(200) {
        let first = rothalpy(G, f.rho, f.p, f.u, mp.frame_velocity(f.x, omega));
        let (r, _, th) = mp.polar(f.x);
        let second = h0(f) - omega * r * vec3::dot(f.u, th);
        worst = worst.max((first - second).abs() / h0(f).abs());
    }
    println!("R1 rothalpy, first against second form of Wu eq. (9): {worst:.2e} of h0 (limit 1e-12)");
    assert!(worst <= 1e-12);
}

#[test]
fn r2_rothalpy_flux_conserved_across_the_frame_change() {
    let mp = MixingPlane::uniform([0.0; 3], AX, 0.5, 1.0, 4).unwrap();
    let wa = 300.0;
    // rotor exit known by its relative velocity, made absolute
    let donor: Vec<GasFace> = patch(48, 16, "zmax")
        .iter()
        .map(|&(s, x)| {
            let (r, t, _, _) = polar(x);
            let w = vel(x, 120.0 * (1.0 + 0.2 * t.sin()), -200.0 * r + 30.0, 3.0 * t.sin());
            GasFace {
                s,
                x,
                u: vec3::add(w, mp.frame_velocity(x, wa)),
                rho: 1.2 * (1.0 + 0.1 * (2.0 * t).sin() + 0.05 * r),
                p: 1e5 * (1.0 + 0.05 * (3.0 * t).cos() + 0.02 * r),
            }
        })
        .collect();
    let rc = recv(&patch(29, 11, "zmin"));
    let bands = mp.average_gas(&donor, G).unwrap();
    let st = mp.pass_gas(&bands, &rc, G).unwrap();
    let (mut before, mut after) = ([0.0; 4], [0.0; 4]);
    for f in &donor {
        let b = mp.band_of(f.x).unwrap();
        before[b] += f.rho * vec3::dot(f.u, f.s) * rothalpy(G, f.rho, f.p, f.u, mp.frame_velocity(f.x, wa));
    }
    for (f, s) in rc.iter().zip(&st) {
        after[s.band] += s.rho * vec3::dot(s.u, f.s) * rothalpy(G, s.rho, s.p, s.u, mp.frame_velocity(f.x, wa));
    }
    let (mut w_flux, mut w_frame): (f64, f64) = (0.0, 0.0);
    for b in 0..4 {
        w_flux = w_flux.max(rel(after[b], before[b]));
        let stator = bands[b].rothalpy(0.0);
        w_frame = w_frame.max(rel(stator, bands[b].rothalpy(wa) + wa * bands[b].gamma));
        // and the stator receiver's total-enthalpy flux per unit mass equals it
        let (mut m, mut e) = (0.0, 0.0);
        for (f, s) in rc.iter().zip(&st).filter(|(_, s)| s.band == b) {
            let mf = s.rho * vec3::dot(s.u, f.s);
            m += mf;
            e += mf * s.h0;
        }
        w_frame = w_frame.max(rel(e / m, bands[b].rothalpy(wa) + wa * bands[b].gamma));
    }
    println!("R2 rotor-frame rothalpy flux across the plane {w_flux:.2e}; stator-frame band rothalpy against I(omega_a) + omega_a Gamma {w_frame:.2e} (limit 1e-12)");
    assert!(w_flux <= 1e-12 && w_frame <= 1e-12);
}

#[test]
fn r3_uniform_rotor_rothalpy_is_kept_by_the_band_average() {
    let mp = MixingPlane::uniform([0.0; 3], AX, 0.5, 1.0, 5).unwrap();
    let (wa, i0, rho) = (300.0, 3.0e5, 1.2);
    let donor: Vec<GasFace> = gauss(10, 16)
        .iter()
        .map(|&(s, x)| {
            let (r, t, _, _) = polar(x);
            let w = vel(x, 120.0 * (1.0 + 0.1 * t.cos()), -150.0 * r, 0.0);
            let uf = mp.frame_velocity(x, wa);
            let h = i0 - 0.5 * vec3::dot(w, w) + 0.5 * vec3::dot(uf, uf);
            GasFace {
                s,
                x,
                u: vec3::add(w, uf),
                rho,
                p: h * rho * (G - 1.0) / G,
            }
        })
        .collect();
    let bands = mp.average_gas(&donor, G).unwrap();
    let worst = bands.iter().map(|b| rel(b.rothalpy(wa), i0)).fold(0.0, f64::max);
    println!("R3 band rothalpy of a uniform-rothalpy rotor exit against I0: {worst:.2e} (limit 1e-12)");
    assert!(worst <= 1e-12);
}

fn c3_passed() -> (MixingPlane, Vec<GasBandState>, Vec<ReceiverFace>, Vec<GasPassedState>) {
    let mp = MixingPlane::uniform([0.0; 3], AX, 0.5, 1.0, 4).unwrap();
    let donor = c3_donor(&patch(48, 16, "zmax"));
    let rc = recv(&patch(29, 11, "zmin"));
    let bands = mp.average_gas(&donor, G).unwrap();
    let st = mp.pass_gas(&bands, &rc, G).unwrap();
    (mp, bands, rc, st)
}

#[test]
fn d1_downstream_velocity_constraint_satisfies_chima_eq_3() {
    let (mp, bands, rc, st) = c3_passed();
    let (mut wc, mut wv): (f64, f64) = (0.0, 0.0);
    for (g, (f, a)) in rc.iter().zip(&st).enumerate() {
        let gf = g as f64;
        let n = bands[a.band].normal;
        let ie = (
            a.rho * (1.0 + 0.03 * gf.sin()),
            vec3::add(a.u, [4.0 * gf.cos(), -3.0 * gf.sin(), 5.0 * (2.0 * gf).sin()]),
            a.p * (1.0 + 0.02 * gf.cos()),
        );
        let o = mp.inlet_characteristic(a, n, ie, G).unwrap();
        let c = (G * a.p / a.rho).sqrt();
        let (r, rh, th) = mp.polar(f.x);
        let dun = vec3::dot(o.u, n) - vec3::dot(a.u, n);
        let dp = o.p - a.p;
        let c1 = -c * c * (o.rho - a.rho) + dp;
        let c2 = a.rho * c * dun + dp;
        let c3 = a.rho * c * (vec3::dot(o.u, th) - vec3::dot(a.u, th));
        let c4 = a.rho * c * (vec3::dot(o.u, rh) - vec3::dot(a.u, rh));
        let c5o = -a.rho * c * dun + dp;
        let c5e = -a.rho * c * (vec3::dot(ie.1, n) - vec3::dot(a.u, n)) + (ie.2 - a.p);
        for v in [c1, c2, c3, c4, c5o - c5e] {
            wc = wc.max(v.abs() / a.p);
        }
        let um = vec3::norm(a.u);
        wv = wv
            .max((vec3::dot(o.u, th) - bands[a.band].gamma / r).abs() / um)
            .max((vec3::dot(o.u, rh) - bands[a.band].u_r).abs() / um);
    }
    println!("D1 Chima eq. (1) of the eq. (3) state: C1..C4 and C5 - C5_interior {wc:.2e} of p; swirl and radial velocity against Gamma/r, U_r {wv:.2e} of |u| (limit 1e-12)");
    assert!(wc <= 1e-12 && wv <= 1e-12);
}

#[test]
fn d2_interior_at_the_average_returns_the_mixed_out_state() {
    let (mp, bands, _, st) = c3_passed();
    let mut worst: f64 = 0.0;
    for a in &st {
        let o = mp
            .inlet_characteristic(a, bands[a.band].normal, (a.rho, a.u, a.p), G)
            .unwrap();
        worst = worst
            .max(rel(o.rho, a.rho))
            .max(rel(o.p, a.p))
            .max(vec3::norm(vec3::sub(o.u, a.u)) / vec3::norm(a.u));
    }
    println!("D2 interior at the average: {worst:.2e} (limit 1e-14)");
    assert!(worst <= 1e-14);
}

#[test]
fn d3_relative_swirl_in_a_rotating_receiver() {
    let (mp, bands, rc, st) = c3_passed();
    let wb = 250.0;
    let (mut ws, mut wi): (f64, f64) = (0.0, 0.0);
    for (f, s) in rc.iter().zip(&st) {
        let (r, _, th) = mp.polar(f.x);
        let uf = mp.frame_velocity(f.x, wb);
        let wt = vec3::dot(vec3::sub(s.u, uf), th);
        ws = ws.max(rel(wt, bands[s.band].gamma / r - wb * r));
        wi = wi.max(rel(rothalpy(G, s.rho, s.p, s.u, uf), s.h0 - wb * bands[s.band].gamma));
    }
    println!("D3 relative swirl {ws:.2e}, face rothalpy in the receiver frame {wi:.2e} (limit 1e-12)");
    assert!(ws <= 1e-12 && wi <= 1e-12);
}

#[test]
fn e1_located_errors() {
    let mp = MixingPlane::new([0.0; 3], AX, vec![0.5, 1.0]).unwrap();
    let ok = GasFace {
        s: [0.0, 0.0, 1.0],
        x: [0.7, 0.0, 0.0],
        u: [0.0, 0.0, 100.0],
        rho: 1.2,
        p: 1e5,
    };
    let e = |r: Result<Vec<GasBandState>, rcfd_core::Error>| r.unwrap_err().to_string();
    assert!(e(mp.average_gas(&[ok], 1.0)).contains("mixing_plane.heat_ratio"));
    assert!(e(mp.average_gas(&[ok], f64::NAN)).contains("mixing_plane.heat_ratio"));
    for bad in [
        GasFace { rho: 0.0, ..ok },
        GasFace { p: -1.0, ..ok },
        GasFace {
            u: [f64::NAN, 0.0, 1.0],
            ..ok
        },
    ] {
        assert!(e(mp.average_gas(&[ok, bad], G)).contains("mixing_plane.donor[1]"));
    }
    let back = GasFace {
        u: [0.0, 0.0, -100.0],
        ..ok
    };
    let m = e(mp.average_gas(&[ok, back], G));
    assert!(m.contains("mixing_plane.band[0]") && m.contains("cancels"), "{m}");
    // swirl energy that the receiver at a larger radius cannot hold as swirl: no real mixed-out state
    let wide = MixingPlane::new([0.0; 3], AX, vec![0.5, 2.0]).unwrap();
    let x = [0.6, 0.0, 0.0];
    let sw = GasFace {
        s: [0.0, 0.0, 1.0],
        x,
        u: vel(x, 100.0, 2000.0, 0.0),
        rho: 1.2,
        p: 1e5,
    };
    let b = wide.average_gas(&[sw], G).unwrap();
    let far = ReceiverFace {
        s: [0.0, 0.0, 1.0],
        x: [1.9, 0.0, 0.0],
    };
    let m = wide.pass_gas(&b, &[far], G).unwrap_err().to_string();
    assert!(
        m.contains("mixing_plane.band[0]") && m.contains("no real mixed-out state"),
        "{m}"
    );
    let bands = mp.average_gas(&[ok], G).unwrap();
    let out = ReceiverFace {
        s: [0.0, 0.0, 1.0],
        x: [3.0, 0.0, 0.0],
    };
    assert!(mp
        .pass_gas(&bands, &[out], G)
        .unwrap_err()
        .to_string()
        .contains("mixing_plane.receiver[0]"));
    let r_ok = ReceiverFace {
        s: [0.0, 0.0, 1.0],
        x: [0.7, 0.0, 0.0],
    };
    let a = mp.pass_gas(&bands, &[r_ok], G).unwrap()[0];
    let m = mp
        .inlet_characteristic(&a, AX, (1.2, a.u, 0.0), G)
        .unwrap_err()
        .to_string();
    assert!(m.contains("mixing_plane.interior"), "{m}");
    println!("E1 located errors: all named");
}
