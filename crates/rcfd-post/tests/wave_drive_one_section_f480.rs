//! F-480 (ADR 1033): the axial velocity in the `rcfd-surface-series` format and the one-section split of the wave drive.
//! The ADR 0378 channel field (the F-452 entering components and a returning wave of each, reflection factors `R`) and its
//! axial velocity are sampled on one section (24 wall-clustered faces at x = -0.02 m, normal -x, so `un = -u_x`), written
//! with `to_json_with_velocity` as JSON text and parsed back. K1: the split against the closed form; K2: the split drive's
//! state; K3: the split-driven run against the run driven by the closed-form entering wave; K4: against the ADR 0378
//! two-section split; E0, N1: controls; F1, F1c: files without velocity and the format; F2: refusals. Every number is the
//! registered one.

use rcfd_fv::acoustic_wave::{AcousticWaveSolver, GhostState, Medium, WaveBc, WaveSponge};
use rcfd_fv::sponge::{rate_max_for_reflection, SpongeLayer};
use rcfd_fv::FvGeometry;
use rcfd_mesh::gen::box_2d;
use rcfd_post::duct_modes::{axial_wavenumber, DuctShape, Mode, ModeBasis, C64};
use rcfd_post::fwh::SourceMode;
use rcfd_post::surface_series::{normal_velocity_from_json, FaceSpec, Motion, SeriesSpec};
use rcfd_post::wave_drive::{DriveOptions, DuctFrame, SplitDrive, SurfaceDrive};
use serde_json::Value;
use std::f64::consts::PI;
use std::sync::Arc;

const RHO0: f64 = 1.2;
const C: f64 = 340.0;
const H: f64 = 0.12;
const AIR: Medium = Medium { rho0: RHO0, c: C };
const X_A: f64 = -0.02;
const X_B: f64 = -0.05;
const MEAN: f64 = 3.0;

fn omega0() -> f64 {
    C * (PI / H) / 1.2
}

fn period0() -> f64 {
    2.0 * PI / omega0()
}

/// `(harmonic, mode, entering amplitude at x = 0, reflection factor R)`; the returning amplitude at x = 0 is `R A`.
fn components() -> [(usize, usize, C64, C64); 3] {
    [
        (1, 0, C64::cis(0.4).scale(0.6), C64::cis(0.7).scale(0.5)),
        (2, 0, C64::cis(2.0).scale(0.3), C64::cis(-0.3).scale(0.4)),
        (2, 1, C64::cis(-1.1).scale(1.0), C64::cis(1.9).scale(0.6)),
    ]
}

fn psi(m: usize, y: f64) -> f64 {
    let e = if m == 0 { 1.0 } else { 2.0f64.sqrt() };
    e * (m as f64 * PI * y / H).cos()
}

fn kz(h: usize, m: usize) -> C64 {
    axial_wavenumber(h as f64 * omega0() / C, m as f64 * PI / H)
}

fn ex(k: C64, x: f64) -> C64 {
    (C64::new(0.0, -1.0) * k).scale(x).exp()
}

/// The closed-form `(p - mean, u_x)` at `(x, y, t)`: entering plus (if `back`) returning.
fn field(x: f64, y: f64, t: f64, back: bool) -> (f64, f64) {
    let (mut p, mut u) = (0.0, 0.0);
    for (h, m, a, r) in components() {
        let w = h as f64 * omega0();
        let k = kz(h, m);
        let e = C64::cis(w * t);
        let plus = a * ex(k, x);
        let minus = if back { a * r * ex(k, -x) } else { C64::default() };
        p += ((plus + minus) * e).re * psi(m, y);
        u += (k * (plus - minus) * e).re * psi(m, y) / (RHO0 * w);
    }
    (p, u)
}

/// The closed-form entering wave `(p, u_x)` without the mean.
fn entering(x: f64, y: f64, t: f64) -> (f64, f64) {
    field(x, y, t, false)
}

fn clustered() -> Vec<f64> {
    (0..=24)
        .map(|j| {
            let s = j as f64 / 24.0;
            H * (s - 0.5 * (2.0 * PI * s).sin() / (2.0 * PI))
        })
        .collect()
}

fn uniform(n: usize) -> Vec<f64> {
    (0..=n).map(|j| j as f64 * H / n as f64).collect()
}

/// A section at `xs` (normal -x): the spec and the normal-velocity series `un = -u_x`.
fn sampled(xs: f64, edges: &[f64], t0: f64, n: usize, back: bool) -> (SeriesSpec, Vec<Vec<f64>>) {
    let dt = period0() / 64.0;
    let mut faces = Vec::new();
    let mut un = Vec::new();
    for e in edges.windows(2) {
        let y = 0.5 * (e[0] + e[1]);
        let vals: Vec<(f64, f64)> = (0..n).map(|i| field(xs, y, t0 + i as f64 * dt, back)).collect();
        faces.push(FaceSpec {
            area: e[1] - e[0],
            x: [xs, y, 0.5],
            n: [-1.0, 0.0, 0.0],
            p: vals.iter().map(|v| MEAN + v.0).collect(),
        });
        un.push(vals.iter().map(|v| -v.1).collect());
    }
    let spec = SeriesSpec {
        rho0: RHO0,
        c0: C,
        t0,
        dt,
        mode: SourceMode::Impermeable,
        flow: [0.0; 3],
        motion: Motion::Static,
        faces,
    };
    (spec, un)
}

/// Section A with its velocity, written as JSON text: the parsed document, spec and velocity.
fn section_a_doc(back: bool) -> (Value, SeriesSpec, Vec<Vec<f64>>) {
    let (spec, un) = sampled(X_A, &clustered(), 0.0137, 128, back);
    let text = spec.to_json_with_velocity(&un).unwrap().to_string();
    let doc: Value = serde_json::from_str(&text).unwrap();
    let parsed = SeriesSpec::from_json(&doc, None).unwrap();
    let u = normal_velocity_from_json(&doc, &parsed).unwrap().unwrap();
    (doc, parsed, u)
}

/// Section B of ADR 0378, pressure only, via JSON text.
fn section_b() -> SeriesSpec {
    let (spec, _) = sampled(X_B, &uniform(20), 0.0211, 192, true);
    let doc: Value = serde_json::from_str(&spec.to_json().to_string()).unwrap();
    SeriesSpec::from_json(&doc, None).unwrap()
}

fn frame() -> DuctFrame {
    DuctFrame {
        origin: [X_A, 0.0, 0.0],
        axis: [1.0, 0.0, 0.0],
        e1: [0.0, 1.0, 0.0],
        e2: [0.0, 0.0, 1.0],
    }
}

fn basis() -> ModeBasis {
    ModeBasis::new(
        DuctShape::Rectangular { a: H, b: 1.0 },
        &(0..8).map(|m| Mode { m, n: 0 }).collect::<Vec<_>>(),
    )
    .unwrap()
}

fn options() -> DriveOptions {
    DriveOptions {
        frequency: omega0() / (2.0 * PI),
        max_harmonic: 2,
        ramp_time: 4.0 * period0(),
    }
}

fn one_section(back: bool) -> SplitDrive {
    let (_, spec, un) = section_a_doc(back);
    SurfaceDrive::from_section_with_velocity(&spec, &un, AIR, frame(), basis(), options()).unwrap()
}

fn component(h: usize, m: usize) -> Option<(C64, C64)> {
    components()
        .into_iter()
        .find(|c| c.0 == h && c.1 == m)
        .map(|c| (c.2, c.3))
}

fn largest_a() -> f64 {
    components().iter().fold(0.0f64, |m, c| m.max(c.2.abs()))
}

fn closed_form_ghost() -> GhostState {
    let tr = 4.0 * period0();
    Arc::new(move |x: [f64; 3], t: f64| {
        let w = if t < 0.0 {
            0.0
        } else if t < tr {
            (PI * t / (2.0 * tr)).sin().powi(2)
        } else {
            1.0
        };
        let (p, u) = entering(x[0], x[1], t);
        (w * p, [w * u, 0.0, 0.0])
    })
}

fn solver(n: usize, nx: usize, steps: usize, ghost: GhostState) -> (AcousticWaveSolver, f64) {
    let dx = H / n as f64;
    let mesh = box_2d(nx, n, nx as f64 * dx, H, false, false).unwrap();
    let geom = FvGeometry::new(Arc::new(mesh)).unwrap();
    let layer = SpongeLayer {
        origin: [5.0 * H, 0.0, 0.0],
        normal: [1.0, 0.0, 0.0],
        thickness: 0.15,
        rate_max: rate_max_for_reflection(0.15, C, 1e-6, 2.0).unwrap(),
        exponent: 2.0,
    };
    let sponge = WaveSponge::from_layer(&geom, &layer, true).unwrap();
    let bcs = [
        ("xmin", WaveBc::Driven(ghost)),
        ("xmax", WaveBc::Wall),
        ("ymin", WaveBc::Wall),
        ("ymax", WaveBc::Wall),
    ];
    let mut s = AcousticWaveSolver::new(geom, AIR, &bcs).unwrap();
    s.set_sponge(Some(sponge)).unwrap();
    (s, 0.5 * period0() / steps as f64)
}

/// K1 (ADR 1033): the one-section split against the closed form, every harmonic and mode.
#[test]
fn k1_one_section_split_against_the_closed_form() {
    let sd = one_section(true);
    let big = largest_a();
    let mut worst_other = 0.0f64;
    for (hi, hm) in sd.drive.harmonics.iter().enumerate() {
        let h = hi + 1;
        for m in 0..8 {
            let (p, r) = (hm.amplitudes[m], sd.returning[hi][m]);
            match component(h, m) {
                Some((a, rr)) => {
                    let k = kz(h, m);
                    let ep = (p - a * ex(k, X_A)).abs() / a.abs();
                    let b = a * rr;
                    let em = (r - b * ex(k, -X_A)).abs() / b.abs();
                    println!("K1 ({h},{m}): entering {ep:.3e}, returning {em:.3e}");
                    assert!(ep <= 1e-2, "K1 ({h},{m}) entering: {ep:e}");
                    assert!(em <= 1e-2, "K1 ({h},{m}) returning: {em:e}");
                }
                None => worst_other = worst_other.max(p.abs().max(r.abs()) / big),
            }
        }
    }
    println!("K1 other modes: {worst_other:.3e}");
    assert!(worst_other <= 1e-2, "K1 other modes: {worst_other:e}");
}

/// K2 (ADR 1033): the split drive's state against the closed-form entering wave at the 64 inlet faces at 64 times.
#[test]
fn k2_split_drive_state_is_the_entering_wave() {
    let sd = one_section(true);
    let dx = H / 64.0;
    let (mut big, mut ep, mut eu, mut et) = (0.0f64, 0.0f64, 0.0f64, 0.0f64);
    for j in 0..64 {
        let x = [0.0, (j as f64 + 0.5) * dx, 0.5 * dx];
        for k in 0..64 {
            let t = 0.3 + k as f64 * period0() / 64.0;
            let (p, u) = sd.drive.state(x, t);
            let (pc, uc) = entering(0.0, x[1], t);
            big = big.max(pc.abs());
            ep = ep.max((p - pc).abs());
            eu = eu.max(RHO0 * C * (u[0] - uc).abs());
            et = et.max(u[1].abs().max(u[2].abs()));
        }
    }
    println!(
        "K2: pressure {:.3e}, velocity {:.3e} (of max |p| {big:.4}); transverse {et:e}",
        ep / big,
        eu / big
    );
    assert!(ep / big <= 1e-9, "K2 pressure");
    assert!(eu / big <= 1e-9, "K2 velocity");
    assert_eq!(et, 0.0, "K2 transverse velocity");
}

/// K3 (ADR 1033, ADR 0378 D2): the split-driven run against the closed-form-entering-driven run, 16 x 100, 12 periods.
#[test]
fn k3_split_drive_run_equals_closed_form_entering_drive() {
    let steps = 80;
    let sd = one_section(true);
    let (mut a, dt) = solver(16, 100, steps, sd.drive.ghost_state());
    let (mut b, _) = solver(16, 100, steps, closed_form_ghost());
    for step in 0..12 * steps {
        a.step(dt).unwrap();
        b.step(dt).unwrap();
        a.t = (step + 1) as f64 * dt;
        b.t = a.t;
    }
    let big = b.p.iter().fold(0.0f64, |m, v| m.max(v.abs()));
    let diff = a.p.iter().zip(&b.p).fold(0.0f64, |m, (x, y)| m.max((x - y).abs()));
    println!(
        "K3: max |p_split - p_closed| / max |p_closed| = {:.3e} (max |p| {big:.4})",
        diff / big
    );
    assert!(big > 0.1, "K3: the run did not develop a field");
    assert!(diff / big <= 1e-9, "K3: {:e}", diff / big);
}

/// K4 (ADR 1033): the one-section split against the ADR 0378 two-section split; the report.
#[test]
fn k4_one_section_against_two_sections() {
    let sd = one_section(true);
    let (_, a, _) = section_a_doc(true);
    let two = SurfaceDrive::from_sections(&[a, section_b()], AIR, frame(), basis(), options()).unwrap();
    let mut worst = 0.0f64;
    for (hi, (h1, h2)) in sd.drive.harmonics.iter().zip(&two.drive.harmonics).enumerate() {
        let big = h2.amplitudes.iter().fold(0.0f64, |m, a| m.max(a.abs()));
        for q in 0..8 {
            worst = worst.max((h1.amplitudes[q] - h2.amplitudes[q]).abs() / big);
            worst = worst.max((sd.returning[hi][q] - two.returning[hi][q]).abs() / big);
        }
    }
    let refl_cf = [
        0.5,
        ((0.4f64 * 0.3).powi(2) + 0.6f64.powi(2)).sqrt() / (0.3f64.powi(2) + 1.0).sqrt(),
    ];
    println!(
        "K4: one against two sections {worst:.3e}; reflection {:?} (closed form {refl_cf:?}); min separation {}; split residual {:?}",
        sd.reflection, sd.min_separation, sd.split_residual
    );
    assert!(worst <= 1e-9, "K4 amplitudes: {worst:e}");
    for h in 0..2 {
        let rel = (sd.reflection[h] / refl_cf[h] - 1.0).abs();
        println!("K4 reflection harmonic {}: {rel:.3e}", h + 1);
        assert!(rel <= 1e-9, "K4 reflection {h}: {rel:e}");
        assert_eq!(sd.split_residual[h], 0.0, "K4 split residual {h}");
    }
    assert_eq!(sd.min_separation, 1.0, "K4 min separation");
}

/// E0 (ADR 1033, control): the entering-only field gives no returning wave and the pressure-only drive's amplitudes.
#[test]
fn e0_entering_field_has_no_returning_wave() {
    let sd = one_section(false);
    let (_, spec, _) = section_a_doc(false);
    let pd = SurfaceDrive::from_series(&spec, AIR, frame(), basis(), options()).unwrap();
    let big = largest_a();
    let mut back = 0.0f64;
    let mut diff = 0.0f64;
    let mut amp = 0.0f64;
    for (hi, (h1, h0)) in sd.drive.harmonics.iter().zip(&pd.harmonics).enumerate() {
        for q in 0..8 {
            back = back.max(sd.returning[hi][q].abs() / big);
            diff = diff.max((h1.amplitudes[q] - h0.amplitudes[q]).abs());
            amp = amp.max(h0.amplitudes[q].abs());
        }
    }
    println!(
        "E0: returning {back:.3e}; against the pressure-only drive {:.3e}",
        diff / amp
    );
    assert!(back <= 1e-12, "E0 returning: {back:e}");
    assert!(diff / amp <= 1e-12, "E0 entering: {:e}", diff / amp);
}

/// N1 (ADR 1033, negative control): the pressure-only drive of the same two-way file is off by |R| at the inlet.
#[test]
fn n1_pressure_only_drive_takes_the_returning_wave() {
    let (_, spec, _) = section_a_doc(true);
    let d = SurfaceDrive::from_series(&spec, AIR, frame(), basis(), options()).unwrap();
    for (h, m, a, r) in components() {
        let e = (d.harmonics[h - 1].amplitudes[m] * ex(kz(h, m), -X_A) - a).abs() / a.abs();
        println!("N1 ({h},{m}): error {e:.12}, |R| {:.12}", r.abs());
        assert!((e - r.abs()).abs() <= 1e-9, "N1 ({h},{m}): {e} against {}", r.abs());
    }
}

/// F1 (ADR 1033, clause b): files without velocity read and drive bit-identically.
#[test]
fn f1_files_without_velocity_read_and_drive_as_before() {
    let (doc, with, _) = section_a_doc(true);
    let mut bare = doc.clone();
    for f in bare["faces"].as_array_mut().unwrap() {
        f.as_object_mut().unwrap().remove("un");
    }
    let without = SeriesSpec::from_json(&bare, None).unwrap();
    assert!(
        normal_velocity_from_json(&bare, &without).unwrap().is_none(),
        "F1: velocity found in a file without it"
    );
    let plain: Value = serde_json::from_str(&without.to_json().to_string()).unwrap();
    assert!(
        normal_velocity_from_json(&plain, &without).unwrap().is_none(),
        "F1: velocity found in a to_json document"
    );
    assert_eq!(with, without, "F1: the spec read from a file with velocity differs");
    let d1 = SurfaceDrive::from_series(&with, AIR, frame(), basis(), options()).unwrap();
    let d0 = SurfaceDrive::from_series(&without, AIR, frame(), basis(), options()).unwrap();
    assert_eq!(d1.section_xi.to_bits(), d0.section_xi.to_bits(), "F1 section_xi");
    assert_eq!(d1.mean.to_bits(), d0.mean.to_bits(), "F1 mean");
    assert_eq!(
        d1.unrepresented.to_bits(),
        d0.unrepresented.to_bits(),
        "F1 unrepresented"
    );
    assert_eq!(d1.periods, d0.periods, "F1 periods");
    let mut n = 0;
    for (h1, h0) in d1.harmonics.iter().zip(&d0.harmonics) {
        assert_eq!(h1.residual.to_bits(), h0.residual.to_bits(), "F1 residual");
        for (a1, a0) in h1.amplitudes.iter().zip(&h0.amplitudes) {
            assert_eq!(
                (a1.re.to_bits(), a1.im.to_bits()),
                (a0.re.to_bits(), a0.im.to_bits()),
                "F1 amplitude"
            );
            n += 1;
        }
    }
    let (g1, g0) = (d1.ghost_state(), d0.ghost_state());
    let dx = H / 64.0;
    let mut m = 0;
    for j in 0..64 {
        let x = [0.0, (j as f64 + 0.5) * dx, 0.5 * dx];
        for k in 0..16 {
            let t = 0.3 * period0() + k as f64 * period0() / 4.0;
            let (p1, u1) = g1(x, t);
            let (p0, u0) = g0(x, t);
            assert_eq!(p1.to_bits(), p0.to_bits(), "F1 ghost pressure");
            assert_eq!(u1.map(f64::to_bits), u0.map(f64::to_bits), "F1 ghost velocity");
            m += 1;
        }
    }
    println!("F1: specs equal; {n} amplitudes and {m} ghost states bit-equal");
}

/// F1c (ADR 1033): the velocity round-trips bit-exact; without it the document is `to_json`'s.
#[test]
fn f1c_velocity_round_trips_bit_exact() {
    let (spec, un) = sampled(X_A, &clustered(), 0.0137, 128, true);
    let doc = spec.to_json_with_velocity(&un).unwrap();
    let back: Value = serde_json::from_str(&doc.to_string()).unwrap();
    let parsed = SeriesSpec::from_json(&back, None).unwrap();
    let u = normal_velocity_from_json(&back, &parsed).unwrap().unwrap();
    let same = u.len() == un.len()
        && u.iter()
            .zip(&un)
            .all(|(a, b)| a.len() == b.len() && a.iter().zip(b).all(|(x, y)| x.to_bits() == y.to_bits()));
    assert!(same, "F1c: velocity not bit-exact");
    let mut stripped = doc.clone();
    for f in stripped["faces"].as_array_mut().unwrap() {
        f.as_object_mut().unwrap().remove("un");
    }
    assert_eq!(
        stripped,
        spec.to_json(),
        "F1c: the document without un is not to_json's"
    );
    println!("F1c: {} series of {} samples bit-exact", u.len(), u[0].len());
}

/// F2 (ADR 1033): the refusals of the reader, the writer and the drive.
#[test]
fn f2_refusals() {
    let (doc, spec, un) = section_a_doc(true);
    let expect = |name: &str, r: Result<String, String>, want: &[&str]| {
        let msg = r.expect_err(&format!("F2 {name}: accepted"));
        println!("F2 {name}: {msg}");
        for w in want {
            assert!(msg.contains(w), "F2 {name}: {msg} lacks {w}");
        }
    };
    let read = |d: &Value| {
        normal_velocity_from_json(d, &spec)
            .map(|_| String::new())
            .map_err(|e| e.to_string())
    };
    let mut d = doc.clone();
    d["faces"][7].as_object_mut().unwrap().remove("un");
    expect("(i) one face without un", read(&d), &["$.faces[7].un"]);
    let mut d = doc.clone();
    d["faces"][3]["un"].as_array_mut().unwrap().pop();
    expect("(ii) short series", read(&d), &["$.faces[3].un"]);
    let mut d = doc.clone();
    d["faces"][2]["un"][5] = serde_json::json!("x");
    expect("(iii) not a number", read(&d), &["$.faces[2].un[5]"]);
    let drive = |s: &SeriesSpec, u: &[Vec<f64>], o: DriveOptions| {
        SurfaceDrive::from_section_with_velocity(s, u, AIR, frame(), basis(), o)
            .map(|_| String::new())
            .map_err(|e| e.to_string())
    };
    expect("(iv) 23 series", drive(&spec, &un[..23], options()), &["$.faces"]);
    // (v) at the cut-on of mode 1 at harmonic 1: fundamental c / (2 h), a plane wave of 1 Pa, no velocity
    let f = C / (2.0 * H);
    let dt = 1.0 / f / 64.0;
    let mut cut = spec.clone();
    cut.t0 = 0.0;
    cut.dt = dt;
    for face in cut.faces.iter_mut() {
        face.p = (0..128).map(|i| (2.0 * PI * f * i as f64 * dt).cos()).collect();
    }
    let zero = vec![vec![0.0; 128]; cut.faces.len()];
    let o = DriveOptions {
        frequency: f,
        max_harmonic: 2,
        ramp_time: 4.0 / f,
    };
    expect(
        "(v) cut-on",
        drive(&cut, &zero, o),
        &["cut-on", "harmonic 1 mode (1, 0)"],
    );
    let w = spec
        .to_json_with_velocity(&un[..23])
        .map(|_| String::new())
        .map_err(|e| e.to_string());
    expect("(vi) writer with 23 series", w, &["$.faces"]);
}
