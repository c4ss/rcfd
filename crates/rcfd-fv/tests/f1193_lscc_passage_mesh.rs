//! ADR 1158, F-1193: one of the 20 passages of the NASA Low-Speed Centrifugal Compressor (NASA TP-3527, Tables I and II as
//! `validation-data/reference/f126_lscc_blade_table1.csv` and `f126_lscc_flowpath_table2.csv`) built by
//! `rcfd_mesh::radial_impeller::impeller_passage`, and the checks K1 to K5 and N1 of the registration with its limits. The
//! test recomputes every place from the CSV files by another route (projection on the tabulated polylines).

use rcfd_fv::geometry::FvGeometry;
use rcfd_mesh::quality::check_mesh;
use rcfd_mesh::radial_impeller::{impeller_passage, ImpellerTables, PassageCounts};
use rcfd_mesh::Mesh;
use std::collections::BTreeSet;
use std::f64::consts::PI;
use std::path::PathBuf;
use std::sync::Arc;

/// Outlet radius of Table II, m.
const R_OUT: f64 = 1.3716;
/// Two routes, rounding only (tolerance table): 1e-12 relative, for lengths of order `R_OUT` and for angles.
const TOL_LEN: f64 = 1e-12 * R_OUT;
const TOL_ANGLE: f64 = 1e-12;
/// The published clearance and half its last digit, m (S1 page 3; ADR 1106 C3).
const GAP: f64 = 0.00254;
const GAP_TOL: f64 = 0.000005;
const PITCH: f64 = 2.0 * PI / 20.0;

fn table(name: &str, columns: usize) -> Vec<Vec<f64>> {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../validation-data/reference")
        .join(name);
    let text = std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
    text.lines()
        .filter(|l| !l.starts_with('#'))
        .skip(1)
        .map(|l| l.split(',').take(columns).map(|s| s.parse().unwrap()).collect())
        .collect()
}

/// Sections `[z, r, theta_1, theta_2]` (m, rad), Table II hub and casing `(z, r)` (m).
type Tables = (Vec<Vec<[f64; 4]>>, Vec<[f64; 2]>, Vec<[f64; 2]>);

fn tables() -> Tables {
    let mut secs = vec![Vec::new(); 6];
    for r in table("f126_lscc_blade_table1.csv", 6) {
        secs[r[0] as usize - 1].push([r[2] * 0.01, r[3] * 0.01, r[4], r[5]]);
    }
    let flow = table("f126_lscc_flowpath_table2.csv", 5);
    let hub = flow.iter().map(|r| [r[1] * 0.01, r[2] * 0.01]).collect();
    let cas = flow.iter().map(|r| [r[3] * 0.01, r[4] * 0.01]).collect();
    (secs, hub, cas)
}

/// The case of ADR 1158: inlet at Table II hub point 16, hub along the blade = section 1, 20 blades.
fn lscc() -> ImpellerTables {
    let (secs, hub, cas) = tables();
    let z_in = hub[15][0];
    let w = cas.windows(2).find(|w| w[0][0] <= z_in && z_in <= w[1][0]).unwrap();
    let mut casing = vec![[
        z_in,
        w[0][1] + (z_in - w[0][0]) / (w[1][0] - w[0][0]) * (w[1][1] - w[0][1]),
    ]];
    casing.extend(cas.iter().filter(|p| p[0] > z_in));
    let te = secs[0][74];
    let mut hub_outlet = vec![[te[0], te[1]]];
    hub_outlet.extend_from_slice(&hub[61..75]);
    ImpellerTables {
        sections: secs,
        hub_inlet: hub[15..20].to_vec(),
        hub_outlet,
        casing,
        blades: 20,
    }
}

fn counts(span_per_section: usize) -> PassageCounts {
    PassageCounts {
        n_up: 12,
        n_blade: 40,
        n_down: 24,
        n_pitch: 16,
        span_per_section,
        n_gap: 3,
    }
}

fn m1() -> Mesh {
    impeller_passage(&lscc(), &counts(1)).unwrap()
}

fn m2() -> Mesh {
    impeller_passage(&lscc(), &counts(2)).unwrap()
}

/// `(z, r, theta)` of a point.
fn cyl(p: [f64; 3]) -> (f64, f64, f64) {
    (p[2], p[0].hypot(p[1]), p[1].atan2(p[0]))
}

/// Distance of `(z, r)` to a polyline, the segment and the fraction along it.
fn project(q: [f64; 2], poly: &[[f64; 2]]) -> (f64, usize, f64) {
    let mut best = (f64::INFINITY, 0, 0.0);
    for (j, w) in poly.windows(2).enumerate() {
        let e = [w[1][0] - w[0][0], w[1][1] - w[0][1]];
        let t = (((q[0] - w[0][0]) * e[0] + (q[1] - w[0][1]) * e[1]) / (e[0] * e[0] + e[1] * e[1])).clamp(0.0, 1.0);
        let d = (q[0] - w[0][0] - t * e[0]).hypot(q[1] - w[0][1] - t * e[1]);
        if d < best.0 {
            best = (d, j, t);
        }
    }
    best
}

fn wrap(a: f64) -> f64 {
    (a + PI).rem_euclid(2.0 * PI) - PI
}

fn patch_nodes(m: &Mesh, name: &str) -> BTreeSet<usize> {
    let p = m.patch(name).unwrap_or_else(|| panic!("no patch {name}"));
    p.faces().flat_map(|f| m.face_points(f).to_vec()).collect()
}

/// K1 measure: the worst distance of a blade node to its nearest section, the worst angle to the nearest admissible
/// `theta` there, and which sections carry blade nodes.
fn k1_measure(m: &Mesh) -> (f64, f64, [bool; 6]) {
    let (secs, _, _) = tables();
    let polys: Vec<Vec<[f64; 2]>> = secs.iter().map(|s| s.iter().map(|p| [p[0], p[1]]).collect()).collect();
    let (mut worst_d, mut worst_t, mut hit) = (0.0f64, 0.0f64, [false; 6]);
    for n in patch_nodes(m, "blade") {
        let (z, r, th) = cyl(m.points()[n]);
        let (s, (d, j, t)) = polys
            .iter()
            .map(|p| project([z, r], p))
            .enumerate()
            .min_by(|a, b| a.1 .0.total_cmp(&b.1 .0))
            .unwrap();
        hit[s] = true;
        worst_d = worst_d.max(d);
        let t1 = secs[s][j][2] + t * (secs[s][j + 1][2] - secs[s][j][2]);
        let t2 = secs[s][j][3] + t * (secs[s][j + 1][3] - secs[s][j][3]);
        let tc = 0.5 * (t1 + t2);
        let off = [t1, t2 + PITCH, tc, tc + PITCH]
            .iter()
            .map(|c| wrap(th - c).abs())
            .fold(f64::INFINITY, f64::min);
        worst_t = worst_t.max(off);
    }
    (worst_d, worst_t, hit)
}

/// K4 measure: the worst distance from a node of `periodic_low` turned by `angle` about `z` to the nearest node of
/// `periodic_high`.
fn k4_node_measure(m: &Mesh, angle: f64) -> f64 {
    let high: Vec<[f64; 3]> = patch_nodes(m, "periodic_high").iter().map(|&n| m.points()[n]).collect();
    let (s, c) = angle.sin_cos();
    patch_nodes(m, "periodic_low")
        .iter()
        .map(|&n| {
            let p = m.points()[n];
            let q = [c * p[0] - s * p[1], s * p[0] + c * p[1], p[2]];
            high.iter()
                .map(|h| ((h[0] - q[0]).powi(2) + (h[1] - q[1]).powi(2) + (h[2] - q[2]).powi(2)).sqrt())
                .fold(f64::INFINITY, f64::min)
        })
        .fold(0.0, f64::max)
}

#[test]
fn k1_blade_nodes_lie_on_the_tabulated_sections() {
    let (d, t, hit) = k1_measure(&m1());
    eprintln!("K1 M1: worst distance to a section {d:.3e} m, worst theta {t:.3e} rad, sections {hit:?}");
    assert!(
        d <= TOL_LEN,
        "a blade node is {d:.3e} m off its section (limit {TOL_LEN:.3e})"
    );
    assert!(
        t <= TOL_ANGLE,
        "a blade node is {t:.3e} rad off the blade surface (limit {TOL_ANGLE:.0e})"
    );
    assert_eq!(hit, [true; 6], "every section carries blade nodes");
}

#[test]
fn k2_tip_gap_is_the_tabulated_gap_and_is_meshed() {
    let (secs, _, _) = tables();
    let tip: Vec<[f64; 2]> = secs[5].iter().map(|p| [p[0], p[1]]).collect();
    for (name, m, n_gap) in [("M1", m1(), 3), ("M2", m2(), 3)] {
        let pts = m.points();
        let shroud: Vec<usize> = patch_nodes(&m, "shroud").into_iter().collect();
        let tips: Vec<usize> = patch_nodes(&m, "blade")
            .into_iter()
            .filter(|&n| {
                let (z, r, _) = cyl(pts[n]);
                project([z, r], &tip).0 <= TOL_LEN
            })
            .collect();
        assert!(!tips.is_empty());
        let (z_le, r_te) = tips.iter().fold((f64::INFINITY, 0.0f64), |(a, b), &n| {
            let (z, r, _) = cyl(pts[n]);
            (a.min(z), b.max(r))
        });
        let (mut edge_worst, mut edges, mut lo, mut hi) = (0.0f64, 0, f64::INFINITY, 0.0f64);
        for &t in &tips {
            let (z, r, th) = cyl(pts[t]);
            let dist = |n: usize| {
                let p = pts[n];
                let q = pts[t];
                ((p[0] - q[0]).powi(2) + (p[1] - q[1]).powi(2) + (p[2] - q[2]).powi(2)).sqrt()
            };
            let c = *shroud
                .iter()
                .filter(|&&n| wrap(cyl(pts[n]).2 - th).abs() <= TOL_ANGLE)
                .min_by(|&&a, &&b| dist(a).total_cmp(&dist(b)))
                .unwrap_or_else(|| panic!("{name}: no shroud node above the tip node at z {z}, r {r}"));
            let gap = dist(c);
            (lo, hi) = (lo.min(gap), hi.max(gap));
            // nodes at the same theta strictly inside the segment tip..shroud
            let (a, b) = (pts[t], pts[c]);
            let inside = (0..pts.len())
                .filter(|&n| n != t && n != c && wrap(cyl(pts[n]).2 - th).abs() <= TOL_ANGLE)
                .filter(|&n| {
                    let p = pts[n];
                    let e = [b[0] - a[0], b[1] - a[1], b[2] - a[2]];
                    let w = [p[0] - a[0], p[1] - a[1], p[2] - a[2]];
                    let s = (w[0] * e[0] + w[1] * e[1] + w[2] * e[2]) / (gap * gap);
                    let off = [w[0] - s * e[0], w[1] - s * e[1], w[2] - s * e[2]];
                    s > 0.0 && s < 1.0 && (off[0].powi(2) + off[1].powi(2) + off[2].powi(2)).sqrt() <= TOL_LEN
                })
                .count();
            assert_eq!(
                inside,
                n_gap - 1,
                "{name}: gap nodes above the tip node at z {z}, r {r}"
            );
            if z <= z_le + TOL_LEN || r >= r_te - TOL_LEN {
                edges += 1;
                edge_worst = edge_worst.max((gap - GAP).abs());
            }
        }
        eprintln!(
            "K2 {name}: {} tip nodes, gap {lo:.6e} to {hi:.6e} m; at the edges ({edges} nodes) |gap - 2.54 mm| <= {edge_worst:.3e} m",
            tips.len()
        );
        assert!(edges >= 4, "{name}: tip nodes at the edges found");
        assert!(
            edge_worst <= GAP_TOL,
            "{name}: edge gap off by {edge_worst:.3e} m (limit {GAP_TOL:.0e})"
        );
    }
}

#[test]
fn k3_flow_path_and_vaneless_diffuser_to_r_137_16_cm() {
    let (secs, hub2, cas2) = tables();
    let mut hub: Vec<[f64; 2]> = hub2[15..20].to_vec();
    hub.extend(secs[0][1..].iter().map(|p| [p[0], p[1]]));
    hub.extend_from_slice(&hub2[61..75]);
    let z_in = hub2[15][0];
    for (name, m) in [("M1", m1()), ("M2", m2())] {
        let pts = m.points();
        let worst = |patch: &str, f: &dyn Fn(f64, f64) -> f64| {
            patch_nodes(&m, patch)
                .iter()
                .map(|&n| {
                    let (z, r, _) = cyl(pts[n]);
                    f(z, r)
                })
                .fold(0.0, f64::max)
        };
        let w = [
            ("hub", worst("hub", &|z, r| project([z, r], &hub).0)),
            ("shroud", worst("shroud", &|z, r| project([z, r], &cas2).0)),
            ("outlet", worst("outlet", &|_, r| (r - R_OUT).abs())),
            ("inlet", worst("inlet", &|z, _| (z - z_in).abs())),
            ("blade beyond r = 0.762 m", worst("blade", &|_, r| (r - 0.762).max(0.0))),
        ];
        eprintln!("K3 {name}: {w:?}");
        for (what, v) in w {
            assert!(v <= TOL_LEN, "{name}: {what} off by {v:.3e} m (limit {TOL_LEN:.3e})");
        }
    }
}

#[test]
fn k4_cyclic_pair_matches() {
    for (name, m) in [("M1", m1()), ("M2", m2())] {
        let (lo, hi) = (m.patch("periodic_low").unwrap(), m.patch("periodic_high").unwrap());
        for (p, q) in [(lo, hi), (hi, lo)] {
            assert_eq!(p.kind, rcfd_mesh::PatchKind::Cyclic);
            assert_eq!(p.periodic_with.as_deref(), Some(q.name.as_str()));
        }
        let rot = lo.rotation.expect("rotation");
        assert!((rot.angle - PITCH).abs() <= 1e-15 && rot.axis == [0.0, 0.0, 1.0] && rot.origin == [0.0; 3]);
        assert_eq!(lo.size, hi.size, "{name}: face counts");
        let node = k4_node_measure(&m, PITCH);
        let (cf, (s, c)) = (m.face_centres(), PITCH.sin_cos());
        let mut used = vec![false; hi.size];
        let (mut centre, mut area) = (0.0f64, 0.0f64);
        for f in lo.faces() {
            let p = cf[f];
            let q = [c * p[0] - s * p[1], s * p[0] + c * p[1], p[2]];
            let (g, d) = hi
                .faces()
                .map(|g| {
                    let h = cf[g];
                    (
                        g,
                        ((h[0] - q[0]).powi(2) + (h[1] - q[1]).powi(2) + (h[2] - q[2]).powi(2)).sqrt(),
                    )
                })
                .min_by(|a, b| a.1.total_cmp(&b.1))
                .unwrap();
            assert!(!used[g - hi.start], "{name}: face {g} matched twice");
            used[g - hi.start] = true;
            centre = centre.max(d);
            area = area.max((m.face_area(f) - m.face_area(g)).abs() / m.face_area(f));
        }
        eprintln!(
            "K4 {name}: {} face pairs; nodes {node:.3e} m, centres {centre:.3e} m, areas {area:.3e}",
            lo.size
        );
        assert!(
            node <= TOL_LEN && centre <= TOL_LEN,
            "{name}: pair mismatch {node:.3e} / {centre:.3e} m"
        );
        assert!(area <= 1e-12, "{name}: area mismatch {area:.3e}");
    }
}

#[test]
fn k5_mesh_passes_the_solver_mesh_checks() {
    for (name, m) in [("M1", m1()), ("M2", m2())] {
        let rep = check_mesh(&m);
        let n_low = m.patch("periodic_low").unwrap().size;
        assert!(m.patch("defaultFaces").is_none(), "{name}: unclassified boundary faces");
        // information for F-126 (no limit): the frame flux of hub and shroud faces about z
        let (cf, sf) = (m.face_centres(), m.face_area_vectors());
        let flux = |patch: &str| {
            m.patch(patch)
                .unwrap()
                .faces()
                .map(|f| {
                    let (c, s) = (cf[f], sf[f]);
                    (-c[1] * s[0] + c[0] * s[1]).abs() / (c[0].hypot(c[1]) * m.face_area(f))
                })
                .fold(0.0, f64::max)
        };
        eprintln!(
            "K5 {name}: {} cells, errors {:?}, warnings {:?}, max non-orthogonality {:.2} deg, max skewness {:.3}, max aspect ratio {:.1}, max volume ratio {:.1}; frame flux of hub {:.3e}, shroud {:.3e}",
            rep.n_cells,
            rep.errors,
            rep.warnings,
            rep.max_non_orthogonality,
            rep.max_skewness,
            rep.max_aspect_ratio,
            rep.max_volume_ratio,
            flux("hub"),
            flux("shroud")
        );
        assert!(rep.errors.is_empty(), "{name}: {:?}", rep.errors);
        assert!(rep.max_non_orthogonality <= 85.0);
        let geom = FvGeometry::new(Arc::new(m)).unwrap_or_else(|e| panic!("{name}: {e}"));
        let pairs = geom.periodic_pairs().unwrap_or_else(|e| panic!("{name}: {e}"));
        assert_eq!(pairs.len(), n_low, "{name}: every face of the cyclic pair paired");
    }
}

#[test]
fn n1_negative_controls() {
    // (a) refusals
    let mut c = counts(1);
    c.n_pitch = 0;
    assert!(impeller_passage(&lscc(), &c).is_err(), "a zero count is refused");
    let mut t = lscc();
    t.sections[3].pop();
    assert!(
        impeller_passage(&t, &counts(1)).is_err(),
        "sections of unequal length are refused"
    );
    // (b) the wrong rotation of the pair
    let mut m = m1();
    m.set_periodic_rotation(
        "periodic_low",
        "periodic_high",
        [0.0; 3],
        [0.0, 0.0, 1.0],
        2.0 * PI / 19.0,
    )
    .unwrap();
    assert!(
        FvGeometry::new(Arc::new(m.clone())).is_err(),
        "a pair under the wrong rotation is refused"
    );
    let wrong = k4_node_measure(&m, 2.0 * PI / 19.0);
    eprintln!("N1 (b): K4 node measure under 2 pi / 19: {wrong:.3e} m");
    assert!(wrong >= 1e-3);
    // (c) one blade node turned by 1e-9 rad about z
    let m = m1();
    let n = *patch_nodes(&m, "blade").iter().next().unwrap();
    let mut topo = m.topology().clone();
    let (s, c) = 1e-9f64.sin_cos();
    let p = topo.points[n];
    topo.points[n] = [c * p[0] - s * p[1], s * p[0] + c * p[1], p[2]];
    let (_, t, _) = k1_measure(&Mesh::from_topology(topo).unwrap());
    eprintln!("N1 (c): K1 theta measure with one node turned by 1e-9 rad: {t:.3e}");
    assert!(t >= 1e-10);
}
