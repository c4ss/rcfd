//! F-675 (ADR 0858): ADR 0598's checks MA, MB, MC, W, W0 and SM of the rotating paths on a cyclic sector of beams, run as
//! registered with no amendment. The builders and helpers are copies of lines 19 to 199 and 317 to 381 of
//! `sa_rotating_cyclic_beams_f675.rs` (ADR 0598), and the body is a copy of lines 386 to 495 and 510 to 552 of its ignored
//! run-1 record, the CB2 block (lines 496 to 509, the defective `to_bits` measure) left out: CB2 of the assembled matrices
//! is `cb2_assembled_after_amendment_1` in that file. Nothing else is changed.

use rcfd_fem::cyclic::{modal_analysis_harmonic, rotation_matrix, Mat3};
use rcfd_fem::modal::ModalOptions;
use rcfd_fem::model::CyclicOptions;
use rcfd_fem::rotating::{
    HarmonicSpeedModes, HarmonicWhirlSpeedModes, RotatingOptions, RotatingPart, RotatingSector, SpeedModes,
    WhirlSpeedModes,
};
use rcfd_fem::{BeamSection, BlockProperty, Constraint, ElementKind, Material, SolidMesh, SolidModel};
use rcfd_linalg::eigen::ResidualTest;
use std::f64::consts::PI;

type Vec3 = [f64; 3];

const E: f64 = 2.0e11;
const NU: f64 = 0.3;
const RHO: f64 = 7850.0;
const N: usize = 6;
const ORIGIN: Vec3 = [0.3, -0.2, 0.5];
/// Ring elements per sector.
const NR: usize = 4;
const EPS: f64 = f64::EPSILON;
/// The loaded sector nodes of ADR 0595 (their node sets are kept, the builders being copies).
const LOADED: [usize; 5] = [0, 1, 2, 3, 5];

fn axis() -> Vec3 {
    [1.0 / 3.0, 2.0 / 3.0, 2.0 / 3.0]
}

fn cross(a: Vec3, b: Vec3) -> Vec3 {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}

fn ea() -> Vec3 {
    let l = 5.0f64.sqrt();
    [2.0 / l, -1.0 / l, 0.0]
}

fn eb() -> Vec3 {
    cross(axis(), ea())
}

fn comb(a: f64, x: Vec3, b: f64, y: Vec3) -> Vec3 {
    [0, 1, 2].map(|k| a * x[k] + b * y[k])
}

/// `P(phi, r, z) = O + r (cos phi e_a + sin phi e_b) + z n`.
fn p(phi: f64, r: f64, z: f64) -> Vec3 {
    let (n, a, b) = (axis(), ea(), eb());
    let (s, c) = phi.sin_cos();
    [0, 1, 2].map(|k| ORIGIN[k] + r * (c * a[k] + s * b[k]) + z * n[k])
}

fn alpha() -> f64 {
    2.0 * PI / N as f64
}

fn mat() -> Material {
    Material::isotropic_elastic(E, NU, RHO, 0.0).unwrap()
}

fn ring_section() -> BeamSection {
    BeamSection::new(1.8e-3, 1.35e-7, 5.4e-7, 3.7e-7, 5.0 / 6.0, 5.0 / 6.0).unwrap()
}

fn spoke_section() -> BeamSection {
    BeamSection::new(1.2e-3, 1.0e-7, 2.5e-7, 2.4e-7, 0.85, 0.75).unwrap()
}

fn v_ring() -> Vec3 {
    comb(0.8, axis(), 0.6, ea())
}

fn v_spoke() -> Vec3 {
    comb(0.6, eb(), 0.8, axis())
}

fn rot(j: usize) -> Mat3 {
    rotation_matrix(axis(), 2.0 * PI * j as f64 / N as f64)
}

fn apply(r: &Mat3, v: Vec3) -> Vec3 {
    [0, 1, 2].map(|i| r[i][0] * v[0] + r[i][1] * v[1] + r[i][2] * v[2])
}

fn modal_options(modes: usize) -> ModalOptions {
    let mut o = ModalOptions::new(modes);
    o.tolerance = 1e-12;
    o.residual_test = ResidualTest::Backward;
    o
}

fn beam_options() -> CyclicOptions {
    CyclicOptions::new().shells(true).beams(true)
}

fn clamp(m: &mut SolidModel) {
    for comp in 0..6 {
        m.add_constraint(Constraint::displacement("hub", comp, 0.0)).unwrap();
    }
}

/// The wheel sector W of ADR 0595 with the cyclic constraint of `options`.
fn sector(options: CyclicOptions) -> SolidModel {
    let a = alpha();
    let mut nodes: Vec<Vec3> = (0..=NR).map(|i| p(i as f64 * a / NR as f64, 1.0, 0.0)).collect();
    nodes.push(p(a / 2.0, 0.65, 0.125));
    nodes.push(p(a / 2.0, 0.3, 0.25));
    let mut mesh = SolidMesh::new(nodes).unwrap();
    mesh.add_block(ElementKind::Beam2, vec![0, 1, 1, 2, 2, 3, 3, 4])
        .unwrap();
    mesh.add_block(ElementKind::Beam2, vec![6, 5, 5, 2]).unwrap();
    mesh.set_block_property(0, BlockProperty::beam(ring_section(), v_ring()).unwrap())
        .unwrap();
    mesh.set_block_property(1, BlockProperty::beam(spoke_section(), v_spoke()).unwrap())
        .unwrap();
    mesh.add_element_set("all", (0..6).collect()).unwrap();
    mesh.add_node_set("low", vec![0]).unwrap();
    mesh.add_node_set("high", vec![NR]).unwrap();
    mesh.add_node_set("hub", vec![6]).unwrap();
    for q in LOADED {
        mesh.add_node_set(&format!("p{q}"), vec![q]).unwrap();
    }
    let mut m = SolidModel::new(mesh);
    m.add_material("all", mat()).unwrap();
    clamp(&mut m);
    m.add_constraint(Constraint::cyclic_with("low", "high", axis(), ORIGIN, N, options))
        .unwrap();
    m
}

/// The ring node of sector node `q` in sector `j`.
fn ring_node(j: usize, q: usize) -> usize {
    match q {
        0..=NR => (NR * j + q) % (NR * N),
        5 => NR * N + j,
        6 => NR * N + N + j,
        _ => unreachable!("sector node"),
    }
}

/// The full ring of beams; `rotated`: orientations `R^j v` in sector `j` (else `v` everywhere: control NC-O).
fn ring(rotated: bool) -> SolidModel {
    let a = alpha();
    let mut nodes: Vec<Vec3> = (0..NR * N).map(|i| p(i as f64 * a / NR as f64, 1.0, 0.0)).collect();
    for j in 0..N {
        nodes.push(p((j as f64 + 0.5) * a, 0.65, 0.125));
    }
    for j in 0..N {
        nodes.push(p((j as f64 + 0.5) * a, 0.3, 0.25));
    }
    let mut mesh = SolidMesh::new(nodes).unwrap();
    for j in 0..N {
        let r = if rotated { rot(j) } else { rot(0) };
        let conn: Vec<usize> = (0..NR).flat_map(|i| [ring_node(j, i), ring_node(j, i + 1)]).collect();
        let b = mesh.add_block(ElementKind::Beam2, conn).unwrap();
        mesh.set_block_property(b, BlockProperty::beam(ring_section(), apply(&r, v_ring())).unwrap())
            .unwrap();
        let conn = vec![ring_node(j, 6), ring_node(j, 5), ring_node(j, 5), ring_node(j, 2)];
        let b = mesh.add_block(ElementKind::Beam2, conn).unwrap();
        mesh.set_block_property(b, BlockProperty::beam(spoke_section(), apply(&r, v_spoke())).unwrap())
            .unwrap();
    }
    mesh.add_element_set("all", (0..6 * N).collect()).unwrap();
    mesh.add_node_set("hub", (0..N).map(|j| ring_node(j, 6)).collect())
        .unwrap();
    for j in 0..N {
        for q in LOADED {
            let rn = ring_node(j, q);
            mesh.add_node_set(&format!("p{rn}"), vec![rn]).unwrap();
        }
    }
    let mut m = SolidModel::new(mesh);
    m.add_material("all", mat()).unwrap();
    clamp(&mut m);
    m
}

fn opts(m: usize) -> RotatingOptions {
    RotatingOptions::new(m).modal(modal_options(m))
}

fn met(ok: bool) -> &'static str {
    if ok {
        "met"
    } else {
        "MISSED"
    }
}

// ---------------------------------------------------------------------------------------------- MA, MB, MC, W, W0, SM

/// The list protocol of ADR 0561 D4 / ADR 0598 D4. `sector`: per harmonic the entries; `ring`: the ring's entries; `sqrt`: the
/// entries are eigenvalues. Returns (sector count, ring count, ring complete, per-harmonic max relative difference).
fn compare(sector: &[Vec<f64>], ring: &[f64], sqrt: bool) -> (usize, usize, bool, Vec<f64>) {
    let c = (1.0 - 1e-6)
        * sector
            .iter()
            .map(|v| v.iter().copied().fold(f64::NEG_INFINITY, f64::max))
            .fold(f64::INFINITY, f64::min);
    let mut sec: Vec<(f64, usize)> = sector
        .iter()
        .enumerate()
        .flat_map(|(k, v)| v.iter().filter(|&&x| x < c).map(move |&x| (x, k)))
        .collect();
    sec.sort_by(|a, b| a.0.total_cmp(&b.0));
    let mut rv: Vec<f64> = ring.iter().copied().filter(|&x| x < c).collect();
    rv.sort_by(|a, b| a.total_cmp(b));
    let complete = ring.iter().copied().fold(f64::NEG_INFINITY, f64::max) >= c;
    let f = |x: f64| if sqrt { x.sqrt() } else { x };
    let mut per = vec![0.0f64; sector.len()];
    for (&(s, k), &r) in sec.iter().zip(&rv) {
        per[k] = per[k].max((f(s) / f(r) - 1.0).abs());
    }
    (sec.len(), rv.len(), complete, per)
}

fn sector_eigenvalues(sec: &RotatingSector, k: usize, w: f64) -> Vec<f64> {
    match sec.modes(k, w).unwrap() {
        HarmonicSpeedModes::Modes(h) => h.eigenvalues.clone(),
        HarmonicSpeedModes::LossOfStiffness(l) => panic!("set-up failure: loss of stiffness {l:?}"),
    }
}

fn ring_eigenvalues(part: &RotatingPart, w: f64) -> Vec<f64> {
    match part.modes(w).unwrap() {
        SpeedModes::Modes(r) => r.eigenvalues,
        SpeedModes::LossOfStiffness(l) => panic!("set-up failure: loss of stiffness {l:?}"),
    }
}

/// The omegas of the sector's whirl modes of `k`, the reduced unknowns and the largest frequency of the problem.
fn sector_whirl(sec: &RotatingSector, k: usize, w: f64) -> (Vec<f64>, usize, f64) {
    match sec.whirl_modes(k, w).unwrap() {
        HarmonicWhirlSpeedModes::Modes { modes, .. } => (
            modes.modes.iter().map(|m| m.omega).collect(),
            modes.unknowns,
            modes.frequencies_all.iter().copied().fold(0.0, f64::max),
        ),
        HarmonicWhirlSpeedModes::LossOfStiffness(l) => panic!("set-up failure: loss of stiffness {l:?}"),
    }
}

fn ring_whirl(part: &RotatingPart, w: f64) -> (Vec<f64>, usize, f64) {
    match part.whirl_modes(w).unwrap() {
        WhirlSpeedModes::Modes(m) => (
            m.modes.iter().map(|x| x.omega).collect(),
            m.unknowns,
            m.frequencies_all.iter().copied().fold(0.0, f64::max),
        ),
        WhirlSpeedModes::LossOfStiffness(l) => panic!("set-up failure: loss of stiffness {l:?}"),
    }
}

fn fmt_list(v: &[f64]) -> Vec<String> {
    v.iter().map(|d| format!("{d:.3e}")).collect()
}

#[test]
fn ma_mb_mc_w_w0_sm_rotating_sector_of_beams_against_the_full_ring() {
    let m = sector(beam_options());
    let full = ring(true);
    let omega1 = (0..=N / 2)
        .map(|k| {
            modal_analysis_harmonic(&m, &[], k, &modal_options(4))
                .unwrap()
                .eigenvalues[0]
        })
        .fold(f64::INFINITY, f64::min)
        .sqrt();
    let speeds = [0.2 * omega1, 0.4 * omega1];
    println!("omega_1 = {omega1:.6} rad/s; speeds {speeds:?}");
    let mut fails: Vec<String> = Vec::new();
    let sets: [(&str, RotatingOptions, RotatingOptions); 3] = [
        ("MA (both effects)", opts(4), opts(30)),
        (
            "MB (pre-stressed)",
            opts(4).spin_softening(false),
            opts(30).spin_softening(false),
        ),
        (
            "MC (spin-softened)",
            opts(4).stress_stiffening(false),
            opts(30).stress_stiffening(false),
        ),
    ];
    for (name, so, ro) in &sets {
        let sec = RotatingSector::new(&m, so).unwrap();
        let part = RotatingPart::new(&full, axis(), ORIGIN, &ro.clone().beams(true)).unwrap();
        for &w in &speeds {
            let lists: Vec<Vec<f64>> = (0..=N / 2).map(|k| sector_eigenvalues(&sec, k, w)).collect();
            let rl = ring_eigenvalues(&part, w);
            let (ns, nr, complete, per) = compare(&lists, &rl, true);
            let ok = ns == nr && complete && per.iter().all(|&d| d <= 1e-8);
            println!(
                "{name} Omega {w:.4}: counts {ns} / {nr}, ring complete {complete}, per harmonic {:?} (limit <= 1e-8) {}",
                fmt_list(&per),
                met(ok)
            );
            println!(
                "    sector frequencies (Hz) k = 0..3: {:?}",
                lists
                    .iter()
                    .map(|v| v
                        .iter()
                        .map(|l| format!("{:.4}", l.sqrt() / (2.0 * PI)))
                        .collect::<Vec<_>>())
                    .collect::<Vec<_>>()
            );
            if !ok {
                fails.push(format!("{name} {w}: {ns} {nr} {complete} {per:?}"));
            }
        }
    }
    // W: the whirl modes, Coriolis on.
    let sec_w = RotatingSector::new(&m, &opts(4).coriolis(true)).unwrap();
    let part_w = RotatingPart::new(&full, axis(), ORIGIN, &opts(30).coriolis(true).beams(true)).unwrap();
    for &w in &speeds {
        let mut lists = Vec::new();
        let mut floor: f64 = 0.0;
        for k in 0..=N / 2 {
            let (om, nq, wmax) = sector_whirl(&sec_w, k, w);
            floor = floor.max(10.0 * nq as f64 * EPS * wmax / om[0]);
            lists.push(om);
        }
        let (rl, nq, wmax) = ring_whirl(&part_w, w);
        floor = floor.max(10.0 * nq as f64 * EPS * wmax / rl[0]);
        let (ns, nr, complete, per) = compare(&lists, &rl, false);
        let ok = ns == nr && complete && per.iter().all(|&d| d <= 1e-8);
        println!(
            "W (whirl) Omega {w:.4}: counts {ns} / {nr}, ring complete {complete}, per harmonic {:?} (limit <= 1e-8) {}; \
             ring omega_max {wmax:.4e} rad/s, n_q {nq}, largest 10 n_q eps omega_max / omega_lo {floor:.3e}",
            fmt_list(&per),
            met(ok)
        );
        println!(
            "    sector whirl omegas (rad/s) k = 0..3: {:?}",
            lists
                .iter()
                .map(|v| v.iter().map(|x| format!("{x:.4}")).collect::<Vec<_>>())
                .collect::<Vec<_>>()
        );
        if !ok {
            fails.push(format!("W {w}: {ns} {nr} {complete} {per:?}"));
        }
    }
    // W0: the Coriolis term moves the k = 1 frequencies at the top speed.
    let top = speeds[1];
    let (ow, _, _) = sector_whirl(&sec_w, 1, top);
    let sec_a = RotatingSector::new(&m, &opts(4)).unwrap();
    let la: Vec<f64> = sector_eigenvalues(&sec_a, 1, top).iter().map(|l| l.sqrt()).collect();
    let top_w = ow.iter().copied().fold(f64::NEG_INFINITY, f64::max);
    let top_a = la.iter().copied().fold(f64::NEG_INFINITY, f64::max);
    let c1 = (1.0 - 1e-6) * top_w.min(top_a);
    let mut ws: Vec<f64> = ow.iter().copied().filter(|&x| x < c1).collect();
    let mut wa: Vec<f64> = la.iter().copied().filter(|&x| x < c1).collect();
    ws.sort_by(|a, b| a.total_cmp(b));
    wa.sort_by(|a, b| a.total_cmp(b));
    let w0 = ws
        .iter()
        .zip(&wa)
        .map(|(x, y)| (x / y - 1.0).abs())
        .fold(0.0f64, f64::max);
    println!(
        "W0 Coriolis effect, k = 1, top speed: {w0:.4e} (limit >= 1e-4) {}; whirl {ws:?}, set A {wa:?}",
        met(w0 >= 1e-4)
    );
    if w0 < 1e-4 {
        fails.push(format!("W0 {w0:e}"));
    }
    // SM: smoke of the other paths on the same Coriolis matrix.
    let mut ok = true;
    let mut detail = String::new();
    for k in 0..=N / 2 {
        match sec_w.split_modes(k, top) {
            Ok(r) => {
                ok &= !r.modes.modes.is_empty() && r.modes.modes.iter().all(|x| x.omega.is_finite() && x.omega > 0.0)
            }
            Err(e) => {
                ok = false;
                detail.push_str(&format!("split_modes({k}): {e:?}; "));
            }
        }
        match sec_w.whirl_state(k, top) {
            Ok(r) => ok &= !r.state.modes.is_empty() && r.state.modes.iter().all(|x| x.omega.is_finite()),
            Err(e) => {
                ok = false;
                detail.push_str(&format!("whirl_state({k}): {e:?}; "));
            }
        }
    }
    match sec_w.whirl_campbell(&[0, 1, 2, 3], &speeds) {
        Ok(c) => ok &= c.families.len() == 4,
        Err(e) => {
            ok = false;
            detail.push_str(&format!("whirl_campbell: {e:?}; "));
        }
    }
    match sec_w.campbell(&[0, 1, 2, 3], &speeds) {
        Ok(c) => ok &= c.families.len() == 4,
        Err(e) => {
            ok = false;
            detail.push_str(&format!("campbell: {e:?}"));
        }
    }
    println!(
        "SM split_modes, whirl_state, whirl_campbell, campbell: Ok and finite {ok} {} {detail}",
        met(ok)
    );
    if !ok {
        fails.push(format!("SM {detail}"));
    }
    assert!(fails.is_empty(), "{fails:?}");
}
