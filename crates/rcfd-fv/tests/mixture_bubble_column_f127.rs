//! ADR 1191 (F-127, part A): the lateral gas-fraction profile of an airlift riser against the data set of M. M.
//! Mandalahalli, E. C. Wagner, L. M. Portela, R. F. Mudde (4TU.ResearchData, DOI 10.4121/15087255.v1, CC0; the values are
//! in `docs/reference-data.d/1191-F-127.part`). Checks G1, S1 to S5, NC1, NC2 and the heavy record V1, V2a to V2c of the
//! registration; the limits are those registered before any run, none changed afterwards.

use rcfd_fv::cavitation::Cavitation;
use rcfd_fv::mixture::{DragLaw, MixtureSettings};
use rcfd_fv::vof::{MassTransfer, MassTransferModel, VofSettings, VofSolver};
use rcfd_fv::{FixedValue, FvGeometry, ScalarField, VectorField, ZeroGradient};
use rcfd_mesh::gen::box_2d;
use rcfd_mesh::{BoundarySpec, Mesh, PatchKind};
use std::sync::Arc;
use std::time::Instant;

const G: f64 = 9.81;
const RHO: [f64; 2] = [1000.0, 1.2];
const MU: [f64; 2] = [1e-3, 1.8e-5];
/// "riser_above sparger plate", water, 1.6 cm/s, average bubble size (mm).
const D_B: f64 = 2.1038e-3;
const NX: usize = 60;
const NY: usize = 200;
const H: f64 = 0.005;
const DEPTH: f64 = 0.1;
/// `v_sg W_R D_R`, m^3/s.
const Q: f64 = 0.016 * 0.1 * 0.1;
const DT: f64 = 2.5e-3;
const T_SPIN: f64 = 20.0;
const T_END: f64 = 35.0;
/// The band: largest mirror difference of the riser-bottom profile (water, 1.6 cm/s).
const BAND: f64 = 0.007144;

/// Water columns of the three riser sheets, 24 points at x/W_R = k/23: (sheet, height in m, 1.6 cm/s, 0.8 cm/s).
const RISER: [(&str, f64, [f64; 24], [f64; 24]); 3] = [
    (
        "position 1 (Riser bottom)",
        0.250,
        [
            0.00654, 0.0071, 0.0086, 0.00986, 0.01378, 0.02198, 0.04188, 0.07392, 0.09258, 0.08481, 0.05888, 0.03957,
            0.03512, 0.052304, 0.079794, 0.094225, 0.069523, 0.034736, 0.016515, 0.010684, 0.0083815, 0.0076198,
            0.0068217, 0.0071251,
        ],
        [
            0.004212, 0.0035721, 0.00405, 0.00443, 0.00534, 0.00808, 0.0165, 0.03347, 0.04777, 0.04289, 0.03441,
            0.01826, 0.02292, 0.034555, 0.046061, 0.047952, 0.034413, 0.016982, 0.008123, 0.0053292, 0.0044632,
            0.0041661, 0.0037078, 0.0044945,
        ],
    ),
    (
        "position 2 (Mid-riser)",
        0.340,
        [
            0.00914, 0.0092, 0.01123, 0.0142, 0.01895, 0.02582, 0.03433, 0.04328, 0.05105, 0.05515, 0.05671, 0.05626,
            0.05524, 0.057341, 0.055814, 0.052041, 0.044039, 0.03477, 0.026144, 0.019162, 0.014349, 0.011404,
            0.0093478, 0.0092686,
        ],
        [
            0.00574, 0.00526, 0.00633, 0.00807, 0.01074, 0.01424, 0.01841, 0.02325, 0.02713, 0.02941, 0.03011, 0.02769,
            0.0292, 0.030521, 0.029947, 0.027667, 0.02352, 0.018739, 0.014514, 0.010905, 0.0081935, 0.0064127,
            0.0053386, 0.0057997,
        ],
    ),
    (
        "position 3 (Top-riser)",
        0.600,
        [
            0.01746, 0.02385, 0.02956, 0.03123, 0.0348, 0.0371, 0.03878, 0.04004, 0.04209, 0.04352, 0.04459, 0.04605,
            0.04605, 0.04459, 0.04352, 0.04209, 0.04004, 0.03878, 0.0371, 0.0348, 0.03223, 0.02956, 0.02385, 0.01776,
        ],
        [
            0.00732, 0.01056, 0.01568, 0.01801, 0.01929, 0.02145, 0.02314, 0.024, 0.02511, 0.02586, 0.02628, 0.02648,
            0.0264, 0.02594, 0.02454, 0.02342, 0.022, 0.02071, 0.01893, 0.01716, 0.01532, 0.01362, 0.01186, 0.00804,
        ],
    ),
];

fn rms(a: &[f64], b: &[f64]) -> f64 {
    (a.iter().zip(b).map(|(x, y)| (x - y) * (x - y)).sum::<f64>() / a.len() as f64).sqrt()
}

// ---------------------------------------------------------------------------------------------------------------------
// the case

/// The planar column, 60 x 200 cells of 5 mm, one cell of `DEPTH` in z; the riser walls at x = 0.1 and 0.2 m from y = 0.2 to
/// 0.6 m have zero thickness (the grid points on them are doubled). Patches `walls`, `baffles`, `top`, `frontAndBack`.
fn column_mesh() -> Mesh {
    let (ni, nj) = (NX + 1, NY + 1);
    let base = |i: usize, j: usize, k: usize| k * ni * nj + j * ni + i;
    let mut points = Vec::new();
    for k in 0..2 {
        for j in 0..nj {
            for i in 0..ni {
                points.push([i as f64 * H, j as f64 * H, k as f64 * DEPTH]);
            }
        }
    }
    let on_wall = |i: usize, j: usize| (i == 20 || i == 40) && j > 40 && j < 120;
    let mut dup = std::collections::HashMap::new();
    for k in 0..2 {
        for j in 41..120 {
            for i in [20, 40] {
                dup.insert((i, j, k), points.len());
                points.push([i as f64 * H, j as f64 * H, k as f64 * DEPTH]);
            }
        }
    }
    // a cell to the right of a riser wall takes the doubled points of its left edge
    let pid = |ci: usize, i: usize, j: usize, k: usize| {
        if i == ci && on_wall(i, j) {
            dup[&(i, j, k)]
        } else {
            base(i, j, k)
        }
    };
    let mut cells = Vec::new();
    let spec = |name: &str| BoundarySpec {
        name: name.into(),
        kind: match name {
            "frontAndBack" => PatchKind::Empty,
            "top" => PatchKind::Generic,
            _ => PatchKind::Wall,
        },
        faces: vec![],
    };
    let (mut walls, mut baffles, mut top, mut fb) = (spec("walls"), spec("baffles"), spec("top"), spec("frontAndBack"));
    for j in 0..NY {
        for i in 0..NX {
            let p = |a: usize, b: usize, k: usize| pid(i, a, b, k);
            let xm = vec![p(i, j, 0), p(i, j + 1, 0), p(i, j + 1, 1), p(i, j, 1)];
            let xp = vec![p(i + 1, j, 0), p(i + 1, j + 1, 0), p(i + 1, j + 1, 1), p(i + 1, j, 1)];
            let ym = vec![p(i, j, 0), p(i + 1, j, 0), p(i + 1, j, 1), p(i, j, 1)];
            let yp = vec![p(i, j + 1, 0), p(i + 1, j + 1, 0), p(i + 1, j + 1, 1), p(i, j + 1, 1)];
            let z0 = vec![p(i, j, 0), p(i + 1, j, 0), p(i + 1, j + 1, 0), p(i, j + 1, 0)];
            let z1 = vec![p(i, j, 1), p(i + 1, j, 1), p(i + 1, j + 1, 1), p(i, j + 1, 1)];
            let riser_wall = (40..120).contains(&j);
            if i == 0 {
                walls.faces.push(xm.clone());
            } else if riser_wall && (i == 20 || i == 40) {
                baffles.faces.push(xm.clone());
            }
            if i + 1 == NX {
                walls.faces.push(xp.clone());
            } else if riser_wall && (i + 1 == 20 || i + 1 == 40) {
                baffles.faces.push(xp.clone());
            }
            if j == 0 {
                walls.faces.push(ym.clone());
            }
            if j + 1 == NY {
                top.faces.push(yp.clone());
            }
            fb.faces.push(z0.clone());
            fb.faces.push(z1.clone());
            cells.push(vec![xm, xp, ym, yp, z0, z1]);
        }
    }
    Mesh::from_cell_faces(points, &cells, &[walls, baffles, top, fb]).unwrap()
}

/// The sparger footprints x in [0.120, 0.145] and [0.155, 0.180] m, y in [0.200, 0.225] m: `Q` shared equally.
fn sparger_source(geom: &FvGeometry) -> Vec<f64> {
    let inside = |c: [f64; 3]| {
        ((0.120..0.145).contains(&c[0]) || (0.155..0.180).contains(&c[0])) && (0.200..0.225).contains(&c[1])
    };
    let cc = geom.mesh.cell_centres();
    let n_src = cc.iter().filter(|c| inside(**c)).count() as f64;
    cc.iter().map(|c| if inside(*c) { Q / n_src } else { 0.0 }).collect()
}

fn column() -> VofSolver {
    let geom = Arc::new(FvGeometry::new(Arc::new(column_mesh())).unwrap());
    let mut u = VectorField::uniform("U", &geom, [0.0; 3]);
    for p in ["walls", "baffles"] {
        u.set_bc(&geom, p, Box::new(FixedValue::vector([0.0; 3]))).unwrap();
    }
    u.set_bc(&geom, "top", Box::new(ZeroGradient)).unwrap();
    let mut p_rgh = ScalarField::uniform("p_rgh", &geom, 0.0);
    p_rgh.set_bc(&geom, "top", Box::new(FixedValue::scalar(0.0))).unwrap();
    let cc = geom.mesh.cell_centres().to_vec();
    let mut alpha = ScalarField::uniform("alpha", &geom, 0.0);
    alpha.values = cc.iter().map(|c| if c[1] < 0.75 { 1.0 } else { 0.0 }).collect();
    // discrete hydrostatic state of the face-force form, p_rgh_N - p_rgh_O = g y_f (rho_N - rho_O), the air at 0
    p_rgh.values = cc
        .iter()
        .map(|c| if c[1] < 0.75 { G * 0.75 * (RHO[0] - RHO[1]) } else { 0.0 })
        .collect();
    let mut s = VofSettings::new(RHO, MU);
    s.gravity = [0.0, -G, 0.0];
    s.c_alpha = 0.0;
    s.amg_pressure = true;
    s.mixture = Some(MixtureSettings {
        dispersed_phase: 2,
        diameter: D_B,
        drag: DragLaw::SchillerNaumann,
    });
    s.volume_source = Some(sparger_source(&geom));
    VofSolver::new(geom, u, p_rgh, alpha, s).unwrap()
}

/// The profile of the cell field `gas` at height `y` over `[x0, x1]` at `m` points: rows weighted by their overlap with the
/// 15 mm window, linear in x between cell centres, the nearest centre beyond the outermost ones.
fn profile(geom: &FvGeometry, gas: &[f64], y: f64, x0: f64, x1: f64, m: usize) -> Vec<f64> {
    let cc = geom.mesh.cell_centres();
    let (lo, hi) = (y - 0.0075, y + 0.0075);
    let mut cols: Vec<(f64, f64, f64)> = Vec::new(); // (x, weighted sum, weight)
    for (c, x) in cc.iter().enumerate() {
        if x[0] <= x0 || x[0] >= x1 {
            continue;
        }
        let w = ((x[1] + 0.5 * H).min(hi) - (x[1] - 0.5 * H).max(lo)).max(0.0);
        if w == 0.0 {
            continue;
        }
        match cols.iter_mut().find(|e| (e.0 - x[0]).abs() < 1e-9) {
            Some(e) => {
                e.1 += w * gas[c];
                e.2 += w;
            }
            None => cols.push((x[0], w * gas[c], w)),
        }
    }
    cols.sort_by(|a, b| a.0.total_cmp(&b.0));
    let xs: Vec<f64> = cols.iter().map(|e| e.0).collect();
    let vs: Vec<f64> = cols.iter().map(|e| e.1 / e.2).collect();
    (0..m)
        .map(|k| {
            let x = x0 + (x1 - x0) * k as f64 / (m - 1) as f64;
            if x <= xs[0] {
                return vs[0];
            }
            if x >= xs[xs.len() - 1] {
                return vs[vs.len() - 1];
            }
            let i = xs.iter().position(|&v| v > x).unwrap();
            let t = (x - xs[i - 1]) / (xs[i] - xs[i - 1]);
            vs[i - 1] + t * (vs[i] - vs[i - 1])
        })
        .collect()
}

// ---------------------------------------------------------------------------------------------------------------------
// G1, S1 to S3 (the probe), S4, S5

#[test]
fn g1_geometry_and_source() {
    let s = column();
    let g = &s.geom;
    let baffles = g.mesh.patch("baffles").unwrap().faces().count();
    println!("G1 cells {} (12000), baffle faces {baffles} (320)", g.n_cells());
    assert_eq!(g.n_cells(), 12_000);
    assert_eq!(baffles, 320);
    let src = s.settings.volume_source.clone().unwrap();
    let cc = g.mesh.cell_centres();
    let cells: Vec<usize> = (0..src.len()).filter(|&c| src[c] != 0.0).collect();
    let (mut xl, mut xr, mut ylo, mut yhi) = (
        [f64::INFINITY, f64::NEG_INFINITY],
        [f64::INFINITY, f64::NEG_INFINITY],
        f64::INFINITY,
        f64::NEG_INFINITY,
    );
    for &c in &cells {
        let x = cc[c];
        let side = if x[0] < 0.15 { &mut xl } else { &mut xr };
        side[0] = side[0].min(x[0] - 0.5 * H);
        side[1] = side[1].max(x[0] + 0.5 * H);
        ylo = ylo.min(x[1] - 0.5 * H);
        yhi = yhi.max(x[1] + 0.5 * H);
    }
    let total: f64 = src.iter().sum();
    let rel = |a: f64, b: f64| (a - b).abs() / b;
    let worst = [
        rel(xl[0], 0.120),
        rel(xl[1], 0.145),
        rel(xr[0], 0.155),
        rel(xr[1], 0.180),
        rel(ylo, 0.200),
        rel(yhi, 0.225),
        rel(total, Q),
    ]
    .into_iter()
    .fold(0.0, f64::max);
    println!("G1 source cells {} (50), x {xl:?} {xr:?}, y [{ylo}, {yhi}], sum {total:e} (1.6e-4); worst relative {worst:.2e} (limit 1e-12)", cells.len());
    assert_eq!(cells.len(), 50);
    assert!(worst <= 1e-12, "G1 {worst}");
}

/// S1 to S3 on 200 steps of the registered case; the wall time of the 200 steps is the probe of the registration.
#[test]
fn s1_short_run_balances() {
    let mut s = column();
    let g = s.geom.clone();
    let n_int = g.n_internal;
    let nf = g.mesh.n_faces();
    let src: f64 = s.settings.volume_source.as_ref().unwrap().iter().sum();
    let v1_0 = s.phase_volume();
    let mut out1 = 0.0;
    let (mut s1, mut s2, mut amin, mut amax): (f64, f64, f64, f64) = (0.0, 0.0, f64::INFINITY, f64::NEG_INFINITY);
    let t0 = Instant::now();
    for _ in 0..200 {
        let info = s.step(DT).unwrap();
        let net: f64 = (n_int..nf).filter(|&f| !g.empty[f]).map(|f| s.phi[f]).sum();
        s1 = s1.max((net - src).abs() / src);
        out1 += DT * info.alpha_outflow;
        s2 = s2.max((s.phase_volume() - v1_0 + out1).abs() / v1_0);
        amin = amin.min(info.alpha_min);
        amax = amax.max(info.alpha_max);
    }
    let wall = t0.elapsed().as_secs_f64();
    let src_cells: Vec<usize> = (0..g.n_cells())
        .filter(|&c| s.settings.volume_source.as_ref().unwrap()[c] != 0.0)
        .collect();
    let gas_src = src_cells
        .iter()
        .map(|&c| 1.0 - s.transport.alpha.values[c])
        .sum::<f64>()
        / src_cells.len() as f64;
    println!(
        "PROBE 200 steps of dt {DT}: wall {wall:.2} s; the full run of {} steps is expected to take {:.1} min",
        (T_END / DT).round(),
        wall * (T_END / DT) / 200.0 / 60.0
    );
    println!("S1 continuity {s1:.2e} (limit 1e-8); S2 phase-1 volume {s2:.2e} (limit 1e-12); S3 alpha in [{amin:.3e}, {amax:.12}], mean gas fraction of the source cells {gas_src:.4}");
    assert!(s1 <= 1e-8, "S1 {s1}");
    assert!(s2 <= 1e-12, "S2 {s2}");
    assert!(amin >= -1e-9 && amax <= 1.0 + 1e-9, "S3 bounds");
    assert!(gas_src > 0.0, "S3 no gas at the sparger");
}

fn small_box(pressure_patch: bool, settings: VofSettings) -> Result<VofSolver, String> {
    let geom = Arc::new(FvGeometry::new(Arc::new(box_2d(2, 2, 0.02, 0.02, false, false).unwrap())).unwrap());
    let mut u = VectorField::uniform("U", &geom, [0.0; 3]);
    for p in ["xmin", "xmax", "ymin", "ymax"] {
        u.set_bc(&geom, p, Box::new(FixedValue::vector([0.0; 3]))).unwrap();
    }
    let mut p_rgh = ScalarField::uniform("p_rgh", &geom, 0.0);
    if pressure_patch {
        u.set_bc(&geom, "ymax", Box::new(ZeroGradient)).unwrap();
        p_rgh.set_bc(&geom, "ymax", Box::new(FixedValue::scalar(0.0))).unwrap();
    }
    let alpha = ScalarField::uniform("alpha", &geom, 1.0);
    VofSolver::new(geom, u, p_rgh, alpha, settings).map_err(|e| e.to_string())
}

#[test]
fn s4_volume_source_refusals() {
    let with = |src: Vec<f64>| {
        let mut s = VofSettings::new(RHO, MU);
        s.volume_source = Some(src);
        s
    };
    let mut cases: Vec<(&str, bool, VofSettings)> = vec![
        ("wrong length", true, with(vec![0.0; 3])),
        ("NaN entry", true, with(vec![0.0, f64::NAN, 0.0, 0.0])),
        ("no fixed-pressure patch", false, with(vec![1e-9, 0.0, 0.0, 0.0])),
    ];
    let mut cav = with(vec![0.0; 4]);
    cav.cavitation = Some(Cavitation {
        liquid_phase: 1,
        p_sat: 2339.0,
        n0: 1e11,
        r_nucleus: 1e-5,
        f_vap: 1.0,
        f_cond: 1.0,
    });
    cases.push(("with cavitation", true, cav));
    let mut mt = with(vec![0.0; 4]);
    mt.mass_transfer = Some(MassTransfer {
        liquid_phase: 1,
        model: MassTransferModel::Lee {
            c_evap: 0.1,
            c_cond: 0.1,
        },
        t_sat: 373.15,
        h_fg: 2.26e6,
        temperature: vec![300.0; 4],
    });
    cases.push(("with mass_transfer", true, mt));
    let mut refused = 0;
    for (what, pp, st) in cases {
        let r = small_box(pp, st);
        let msg = match &r {
            Err(e) => e.clone(),
            Ok(_) => "accepted".into(),
        };
        println!("S4 {what}: {msg}");
        if r.is_err() && msg.contains("multiphase.volume_source") {
            refused += 1;
        }
    }
    println!("S4 refused at multiphase.volume_source: {refused} of 5");
    assert_eq!(refused, 5);
}

#[test]
fn s5_one_d_source_flux() {
    let geom = Arc::new(FvGeometry::new(Arc::new(box_2d(1, 20, 0.01, 0.2, false, false).unwrap())).unwrap());
    let mut u = VectorField::uniform("U", &geom, [0.0; 3]);
    for p in ["xmin", "xmax", "ymin"] {
        u.set_bc(&geom, p, Box::new(FixedValue::vector([0.0; 3]))).unwrap();
    }
    u.set_bc(&geom, "ymax", Box::new(ZeroGradient)).unwrap();
    let mut p_rgh = ScalarField::uniform("p_rgh", &geom, 0.0);
    p_rgh.set_bc(&geom, "ymax", Box::new(FixedValue::scalar(0.0))).unwrap();
    let alpha = ScalarField::uniform("alpha", &geom, 1.0);
    let s_src = 1e-6;
    let cc = geom.mesh.cell_centres().to_vec();
    let bottom = (0..cc.len()).min_by(|&a, &b| cc[a][1].total_cmp(&cc[b][1])).unwrap();
    let mut st = VofSettings::new(RHO, MU);
    st.volume_source = Some((0..cc.len()).map(|c| if c == bottom { s_src } else { 0.0 }).collect());
    let mut s = VofSolver::new(geom.clone(), u, p_rgh, alpha, st).unwrap();
    s.step(1e-3).unwrap();
    let sf = geom.mesh.face_area_vectors();
    let fc = geom.mesh.face_centres();
    let (mut worst, mut n_h): (f64, usize) = (0.0, 0);
    for f in 0..geom.mesh.n_faces() {
        if geom.empty[f] {
            continue;
        }
        let upward = sf[f][1].abs() > sf[f][0].abs();
        let expect = if upward && fc[f][1] > 1e-12 {
            s_src * sf[f][1].signum()
        } else {
            0.0
        };
        if upward && fc[f][1] > 1e-12 {
            n_h += 1;
        }
        worst = worst.max((s.phi[f] - expect).abs());
    }
    println!(
        "S5 {n_h} horizontal faces above the source carry S; worst |phi - exact| {:.2e} S (limit 1e-9)",
        worst / s_src
    );
    assert_eq!(n_h, 20);
    assert!(worst <= 1e-9 * s_src, "S5 {}", worst / s_src);
}

// ---------------------------------------------------------------------------------------------------------------------
// NC1, NC2: the band rejects a flat profile and the half gas flow

#[test]
fn nc_band_rejects_flat_and_half_flow() {
    let m1 = &RISER[0].2;
    let mean = m1.iter().sum::<f64>() / 24.0;
    let nc1 = rms(&[mean; 24], m1);
    println!("NC1 flat profile at position 1: RMS {nc1:.5} (must be >= {BAND})");
    assert!(nc1 >= BAND, "NC1 {nc1}");
    for (name, _, a16, a08) in RISER.iter() {
        let r = rms(a08, a16);
        println!("NC2 0.8 against 1.6 cm/s, {name}: RMS {r:.5} (must be >= {BAND})");
        assert!(r >= BAND, "NC2 {name} {r}");
    }
}

// ---------------------------------------------------------------------------------------------------------------------
// V1, V2a to V2c, R: the registered run (heavy record)

#[test]
#[ignore = "known miss (ADR 1191 addendum 1): V2a 0.02280, V2b 0.01329, V2c 0.01828 against 0.007144; V1 met; 250 min on 4 threads, run once"]
fn v_bubble_column_profiles_heavy_known_miss() {
    let mut s = column();
    let g = s.geom.clone();
    let n = g.n_cells();
    let mut sum = vec![0.0; n];
    let mut sum_half = [vec![0.0; n], vec![0.0; n]];
    let mut count = [0usize; 2];
    let n_steps = (T_END / DT).round() as usize;
    let n_spin = (T_SPIN / DT).round() as usize;
    let t0 = Instant::now();
    for k in 1..=n_steps {
        let info = s.step(DT).unwrap();
        if k > n_spin {
            let half = usize::from(k > (n_spin + n_steps) / 2);
            for c in 0..n {
                let gas = 1.0 - s.transport.alpha.values[c];
                sum[c] += gas;
                sum_half[half][c] += gas;
            }
            count[half] += 1;
        }
        if k % 400 == 0 {
            let umax = s.u.values.iter().map(|v| v[0].hypot(v[1])).fold(0.0, f64::max);
            println!(
                "t {:6.2} s: max |u| {umax:.3} m/s, Courant {:.3}, alpha Courant {:.3} ({} sub-steps), gas volume {:.4e} m^3, wall {:.0} s",
                info.time,
                info.courant,
                info.alpha_courant,
                info.n_sub,
                (0..n).map(|c| (1.0 - s.transport.alpha.values[c]) * g.mesh.cell_volumes()[c]).sum::<f64>(),
                t0.elapsed().as_secs_f64()
            );
        }
    }
    let total = (count[0] + count[1]) as f64;
    let avg: Vec<f64> = sum.iter().map(|v| v / total).collect();
    let halves: Vec<Vec<f64>> = (0..2)
        .map(|h| sum_half[h].iter().map(|v| v / count[h] as f64).collect())
        .collect();
    println!(
        "run: {n_steps} steps, wall {:.1} min",
        t0.elapsed().as_secs_f64() / 60.0
    );
    let fmt = |v: &[f64]| v.iter().map(|x| format!("{x:.4}")).collect::<Vec<_>>().join(" ");
    let mut fails = Vec::new();
    for (i, (name, y, meas, _)) in RISER.iter().enumerate() {
        let sim = profile(&g, &avg, *y, 0.1, 0.2, 24);
        let e = rms(&sim, meas);
        let mean = |v: &[f64]| v.iter().sum::<f64>() / v.len() as f64;
        let h: Vec<f64> = (0..2)
            .map(|k| mean(&profile(&g, &halves[k], *y, 0.1, 0.2, 24)))
            .collect();
        println!("{name} at y = {y}: simulated {}", fmt(&sim));
        println!("{name} at y = {y}: measured  {}", fmt(meas));
        println!(
            "V2{} {name}: RMS {e:.5} (limit {BAND}); riser mean simulated {:.4} (halves {:.4}, {:.4}), measured {:.4}",
            ["a", "b", "c"][i],
            mean(&sim),
            h[0],
            h[1],
            mean(meas)
        );
        if e > BAND {
            fails.push(format!("V2{} RMS {e:.5} > {BAND}", ["a", "b", "c"][i]));
        }
        if i == 0 {
            let argmax = |r: std::ops::Range<usize>| r.max_by(|&a, &b| sim[a].total_cmp(&sim[b])).unwrap();
            let (kl, kr) = (argmax(0..12), argmax(12..24));
            let (xl, xr) = (kl as f64 / 23.0, kr as f64 / 23.0);
            let centre = 0.5 * (sim[11] + sim[12]);
            let ok = (0.20..=0.45).contains(&xl) && (0.55..=0.80).contains(&xr) && centre < sim[kl] && centre < sim[kr];
            println!(
                "V1 maxima at x/W_R {xl:.4} ({:.4}) and {xr:.4} ({:.4}), centre {centre:.4}: {}",
                sim[kl],
                sim[kr],
                if ok { "M-shape above the spargers" } else { "MISS" }
            );
            if !ok {
                fails.push("V1".into());
            }
        }
    }
    // R: reported only
    println!(
        "R position 2 at the sheet name's height 0.300 m: {}",
        fmt(&profile(&g, &avg, 0.300, 0.1, 0.2, 24))
    );
    println!(
        "R disengagement zone 0.670 m, x in [0, 0.3]: {}",
        fmt(&profile(&g, &avg, 0.670, 0.0, 0.3, 49))
    );
    for y in [0.510, 0.380] {
        println!(
            "R left downcomer {y} m, x in [0, 0.1]: {}",
            fmt(&profile(&g, &avg, y, 0.0, 0.1, 24))
        );
    }
    assert!(fails.is_empty(), "missed: {fails:?}");
}
