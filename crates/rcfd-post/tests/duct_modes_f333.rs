//! F-333 (ADR 0351): a hard-walled channel driven with one mode and solved by the linear acoustic wave solver of rcfd-fv,
//! measured by the modal decomposition of rcfd-post. S1 (mode 1, matched layer, rigid end): K1 axial wavenumber, K1b loss
//! per wavelength, S1 reflection; S1c the same on the coarse grid; P1 (plane wave, plain layer): K0, P1; M1 the open end
//! against (1 - cos)/(1 + cos); NC1 the rigid end without a layer; W1 the S1 set-up on a warped mesh; E1 the decay rate of
//! a cut-off mode. X1 and X2 the export and recovery of the modal amplitudes of synthetic fields. Every set-up number and
//! limit is the registered one of ADR 0351.

use rcfd_post::duct_modes::{
    axial_wavenumber, decompose_section, split_axial, DuctShape, HarmonicDft, ModalExport, Mode, ModeBasis, ModeValues,
    C64,
};
use std::f64::consts::PI;

const RHO0: f64 = 1.2;
const C: f64 = 340.0;

/// The measure of X1 and X2: |a_rec - a|/|a| for a != 0, |a_rec|/max|a| for a = 0.
fn recovery_error(truth: &[C64], got: &[C64]) -> f64 {
    let big = truth.iter().map(|a| a.abs()).fold(0.0, f64::max);
    truth
        .iter()
        .zip(got)
        .map(|(t, g)| {
            if t.abs() > 0.0 {
                (*g - *t).abs() / t.abs()
            } else {
                g.abs() / big
            }
        })
        .fold(0.0, f64::max)
}

/// X1 (ADR 0351): rectangular duct 0.12 x 0.08 m, k = 60 1/m; the five propagating modes in both directions and the cut-off
/// (2,1) towards +x, sampled at 7 stations as time series; DFT, section fit, axial split, export, read back: every
/// amplitude within 1e-2.
#[test]
fn x1_rectangular_chain_export_and_recovery() {
    let shape = DuctShape::Rectangular { a: 0.12, b: 0.08 };
    let k = 60.0;
    let w = k * C;
    let basis = ModeBasis::below(shape, 80.0).unwrap();
    let expect = [(0, 0), (1, 0), (0, 1), (1, 1), (2, 0), (2, 1), (0, 2), (3, 0)];
    assert_eq!(basis.len(), 8, "X1 basis {:?}", basis.modes);
    for (m, n) in expect {
        assert!(basis.modes.contains(&Mode { m, n }), "X1 basis lacks ({m}, {n})");
    }
    // Synthetic waves (plus, minus) at x = 0 for every basis mode, in the order of `expect`.
    let truth_of = |md: Mode| -> (C64, C64) {
        let c = |r: f64, a: f64| C64::cis(a).scale(r);
        match (md.m, md.n) {
            (0, 0) => (c(1.0, 0.0), c(0.4, 1.1)),
            (1, 0) => (c(0.8, -0.7), c(0.3, 2.0)),
            (0, 1) => (c(0.6, 2.5), c(0.25, -1.4)),
            (1, 1) => (c(0.5, 0.9), c(0.2, 0.3)),
            (2, 0) => (c(0.35, -2.2), C64::default()),
            (2, 1) => (c(0.3, 1.7), C64::default()),
            _ => (C64::default(), C64::default()),
        }
    };
    let truth: Vec<(C64, C64)> = basis.modes.iter().map(|&md| truth_of(md)).collect();
    let kz: Vec<C64> = basis.k_cut.iter().map(|&kc| axial_wavenumber(k, kc)).collect();
    let (ny, nz) = (24, 16);
    let mut points = Vec::new();
    let mut weights = Vec::new();
    for i in 0..ny {
        for j in 0..nz {
            points.push([0.12 * (i as f64 + 0.5) / ny as f64, 0.08 * (j as f64 + 0.5) / nz as f64]);
            weights.push(0.12 / ny as f64 * 0.08 / nz as f64);
        }
    }
    let xs: Vec<f64> = (0..7).map(|s| 0.05 * s as f64).collect();
    let period = 2.0 * PI / w;
    // Complex field per station and point, then real time series and the DFT.
    let mut station_amps: Vec<Vec<C64>> = vec![Vec::new(); basis.len()];
    let mut residual: f64 = 0.0;
    for &x in &xs {
        let field: Vec<C64> = points
            .iter()
            .map(|&pt| {
                let mut f = C64::default();
                for q in 0..basis.len() {
                    let (ap, am) = truth[q];
                    let ep = (C64::new(0.0, -1.0) * kz[q]).scale(x).exp();
                    let em = (C64::new(0.0, 1.0) * kz[q]).scale(x).exp();
                    f += (ap * ep + am * em) * basis.eval(q, pt);
                }
                f
            })
            .collect();
        let mut dft = HarmonicDft::new(w, points.len()).unwrap();
        for n in 0..128 {
            let t = n as f64 * period / 64.0;
            let e = C64::cis(w * t);
            let values: Vec<f64> = field.iter().map(|f| (*f * e).re).collect();
            dft.add(t, &values).unwrap();
        }
        let fit = decompose_section(&basis, &points, &weights, &dft.amplitudes().unwrap()).unwrap();
        residual = residual.max(fit.residual);
        for q in 0..basis.len() {
            station_amps[q].push(fit.amplitudes[q]);
        }
    }
    let pairs: Vec<(C64, C64)> = (0..basis.len())
        .map(|q| {
            let f = split_axial(&xs, &station_amps[q], kz[q], 0.0).unwrap();
            (f.plus, f.minus)
        })
        .collect();
    let export = ModalExport::axial(&basis, w / (2.0 * PI), C, RHO0, 0.0, &pairs, residual).unwrap();
    let text = export.to_json_string();
    let back = ModalExport::from_json_str(&text).unwrap();
    let mut t_all = Vec::new();
    let mut g_all = Vec::new();
    for (q, rec) in back.modes.iter().enumerate() {
        assert_eq!(rec.mode, basis.modes[q]);
        let ModeValues::Axial { plus, minus, .. } = rec.values else {
            panic!("X1: not an axial record")
        };
        t_all.extend([truth[q].0, truth[q].1]);
        g_all.extend([plus, minus]);
    }
    let err = recovery_error(&t_all, &g_all);
    println!(
        "X1: worst recovery error {err:.3e} over {} amplitudes; section residual {residual:.3e}; {} bytes",
        t_all.len(),
        text.len()
    );
    assert!(err <= 1e-2, "X1: {err:e}");
}

/// X2 (ADR 0351): circular duct R = 0.06 m, k R = 4.5; the eight propagating modes plus (4,1) and (0,2) outside the basis at
/// 0.05; polar sampling 24 x 48; section fit on the propagating modes, export, read back: every amplitude within 1e-2.
#[test]
fn x2_circular_section_with_truncation() {
    let radius = 0.06;
    let shape = DuctShape::Circular { radius };
    let k = 4.5 / radius;
    let basis = ModeBasis::below(shape, k).unwrap();
    assert_eq!(basis.len(), 8, "X2 basis {:?}", basis.modes);
    // (4,1) and (0,2) of the ADR's labels are, in the library's radial index from 0, (4, 0) and (0, 2).
    let extra = ModeBasis::new(shape, &[Mode { m: 4, n: 0 }, Mode { m: 0, n: 2 }]).unwrap();
    assert!(
        extra.k_cut.iter().all(|&kc| kc > k),
        "X2: the extra modes must be cut off: {:?}",
        extra.k_cut
    );
    let truth: Vec<C64> = (0..basis.len())
        .map(|q| C64::cis(0.7 * q as f64 - 1.3).scale(1.0 - 0.1 * q as f64))
        .collect();
    let extra_amp = [C64::cis(0.3).scale(0.05), C64::cis(-2.1).scale(0.05)];
    let (nr, nt) = (24, 48);
    let mut points = Vec::new();
    let mut weights = Vec::new();
    for i in 0..nr {
        let (r0, r1) = (radius * i as f64 / nr as f64, radius * (i + 1) as f64 / nr as f64);
        let r = 0.5 * (r0 + r1);
        for j in 0..nt {
            let phi = 2.0 * PI * (j as f64 + 0.5) / nt as f64;
            points.push([r * phi.cos(), r * phi.sin()]);
            weights.push(0.5 * (r1 * r1 - r0 * r0) * 2.0 * PI / nt as f64);
        }
    }
    let values: Vec<C64> = points
        .iter()
        .map(|&pt| {
            let mut f = C64::default();
            for q in 0..basis.len() {
                f += truth[q] * basis.eval(q, pt);
            }
            for q in 0..2 {
                f += extra_amp[q] * extra.eval(q, pt);
            }
            f
        })
        .collect();
    let fit = decompose_section(&basis, &points, &weights, &values).unwrap();
    let export = ModalExport::section(&basis, k * C / (2.0 * PI), C, RHO0, &fit).unwrap();
    let back = ModalExport::from_json_str(&export.to_json_string()).unwrap();
    let got: Vec<C64> = back
        .modes
        .iter()
        .map(|r| match r.values {
            ModeValues::Section { amplitude } => amplitude,
            _ => panic!("X2: not a section record"),
        })
        .collect();
    let err = recovery_error(&truth, &got);
    println!(
        "X2: modes {:?}; worst recovery error {err:.3e}; residual {:.3e}",
        basis.modes.iter().map(|m| (m.m, m.n)).collect::<Vec<_>>(),
        fit.residual
    );
    assert!(err <= 1e-2, "X2: {err:e}");
}
