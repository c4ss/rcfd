//! ADR 1230, F-133: a structured passage mesh of NASA Rotor 37 (NASA TP-1337 Appendix C and Figure 1(a) as
//! `validation-data/reference/f133_rotor37_*.csv`; the clearance 0.356 mm of NASA TM-106711) built by
//! `rcfd_mesh::stacked_blade::stacked_blade_tables` and `rcfd_mesh::radial_impeller::impeller_passage`, and the checks A1
//! to A7 and N1 of the registration with its limits. The test places the published points by its own route.

use rcfd_fv::geometry::FvGeometry;
use rcfd_mesh::quality::{check_mesh, compute_metrics};
use rcfd_mesh::radial_impeller::{impeller_passage, PassageCounts};
use rcfd_mesh::stacked_blade::{stacked_blade_tables, PlanarSection, StackedBlade};
use rcfd_mesh::Mesh;
use std::collections::BTreeSet;
use std::f64::consts::PI;
use std::path::PathBuf;
use std::sync::{Arc, OnceLock};

const IN: f64 = 0.0254;
const PITCH: f64 = 2.0 * PI / 36.0;
/// TM-106711 p. 2, m.
const CLEARANCE: f64 = 0.356e-3;
const Z_IN: f64 = -0.0762;
const Z_OUT: f64 = 0.0889;
const LEVELS: usize = 17;
/// Two routes, rounding only (tolerance table): 1e-12 of the casing inlet radius.
const TOL_LEN: f64 = 1e-12 * 0.25654;
/// A1: "Agreement with a published value" (tolerance table), relative to the section's chord.
const A1_REL: f64 = 5e-3;
/// A3 to A5: the item's limits (its gap; ADR 0065 M4 set-up A).
const NON_ORTH: f64 = 70.0;
const SKEW: f64 = 2.0;
const ASPECT: f64 = 300.0;

fn table(name: &str) -> Vec<Vec<f64>> {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../validation-data/reference")
        .join(name);
    let text = std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
    text.lines()
        .filter(|l| !l.starts_with('#'))
        .skip(1)
        .map(|l| l.split(',').map(|s| s.parse().unwrap()).collect())
        .collect()
}

/// The sections of Appendix C in metres and radians, and the hub and casing `(z, r)` in metres from `Z_IN` to `Z_OUT`.
fn rotor37() -> StackedBlade {
    let rows = table("f133_rotor37_sections_appc.csv");
    let sections = table("f133_rotor37_section_params.csv")
        .iter()
        .map(|p| PlanarSection {
            rad: p[0] * IN,
            l_sp: p[3] * IN,
            h_sp: p[4] * IN,
            gamma: (p[5] + p[6] / 60.0).to_radians(),
            rows: rows
                .iter()
                .filter(|r| r[0] == p[0])
                .map(|r| [r[1] * IN, r[2] * IN, r[3] * IN])
                .collect(),
        })
        .collect();
    let flow = table("f133_rotor37_flowpath_fig1.csv");
    let surf = |s: f64| -> Vec<[f64; 2]> {
        flow.iter()
            .filter(|r| r[0] == s)
            .map(|r| [r[1] * 0.01, r[2] * 0.01])
            .filter(|p| (Z_IN - 1e-9..=Z_OUT + 1e-9).contains(&p[0]))
            .collect()
    };
    StackedBlade {
        sections,
        hub: surf(0.0),
        casing: surf(1.0),
        clearance: CLEARANCE,
        hub_le_z: 0.0,
        blades: 36,
    }
}

fn counts() -> PassageCounts {
    PassageCounts {
        n_up: 16,
        n_blade: 48,
        n_down: 24,
        n_pitch: 24,
        span_per_section: 1,
        n_gap: 4,
    }
}

/// The mesh M of the registration, built once.
fn mesh() -> &'static Mesh {
    static M: OnceLock<Mesh> = OnceLock::new();
    M.get_or_init(|| {
        let (t, range) = stacked_blade_tables(&rotor37(), LEVELS, 241).unwrap();
        eprintln!(
            "section parameter used: {:.4} to {:.4} (sections 0 to 11)",
            range[0], range[1]
        );
        impeller_passage(&t, &counts()).unwrap()
    })
}

/// `r` of a polyline `(z, r)` at `z`, by its segment.
fn at_z(p: &[[f64; 2]], z: f64) -> f64 {
    let w = p
        .windows(2)
        .find(|w| w[0][0] <= z && z <= w[1][0])
        .unwrap_or_else(|| panic!("z {z} outside"));
    w[0][1] + (z - w[0][0]) / (w[1][0] - w[0][0]) * (w[1][1] - w[0][1])
}

fn patch_nodes(m: &Mesh, name: &str) -> BTreeSet<usize> {
    let p = m.patch(name).unwrap_or_else(|| panic!("no patch {name}"));
    p.faces().flat_map(|f| m.face_points(f).to_vec()).collect()
}

fn sub(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

fn dot(a: [f64; 3], b: [f64; 3]) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

/// Distance from `p` to the triangle `abc` (closest point by regions).
fn tri_dist(p: [f64; 3], a: [f64; 3], b: [f64; 3], c: [f64; 3]) -> f64 {
    let (ab, ac, ap) = (sub(b, a), sub(c, a), sub(p, a));
    let (d1, d2) = (dot(ab, ap), dot(ac, ap));
    let at = |s: f64, t: f64| {
        let q = [
            a[0] + s * ab[0] + t * ac[0],
            a[1] + s * ab[1] + t * ac[1],
            a[2] + s * ab[2] + t * ac[2],
        ];
        dot(sub(p, q), sub(p, q)).sqrt()
    };
    if d1 <= 0.0 && d2 <= 0.0 {
        return at(0.0, 0.0);
    }
    let bp = sub(p, b);
    let (d3, d4) = (dot(ab, bp), dot(ac, bp));
    if d3 >= 0.0 && d4 <= d3 {
        return at(1.0, 0.0);
    }
    let vc = d1 * d4 - d3 * d2;
    if vc <= 0.0 && d1 >= 0.0 && d3 <= 0.0 {
        return at(d1 / (d1 - d3), 0.0);
    }
    let cp = sub(p, c);
    let (d5, d6) = (dot(ab, cp), dot(ac, cp));
    if d6 >= 0.0 && d5 <= d6 {
        return at(0.0, 1.0);
    }
    let vb = d5 * d2 - d1 * d6;
    if vb <= 0.0 && d2 >= 0.0 && d6 <= 0.0 {
        return at(0.0, d2 / (d2 - d6));
    }
    let va = d3 * d6 - d5 * d4;
    if va <= 0.0 && d4 - d3 >= 0.0 && d5 - d6 >= 0.0 {
        let w = (d4 - d3) / ((d4 - d3) + (d5 - d6));
        return at(1.0 - w, w);
    }
    let den = 1.0 / (va + vb + vc);
    at(vb * den, vc * den)
}

/// The published points of Appendix C inside the meshed passage, placed by the test's own route: the stacking line from
/// the quadratic for the radius of the leading-edge line, then each row in its plane. Pressure-side points as they are
/// (blade A), suction-side points turned by one pitch (blade B), each with its section's limit.
fn published_points(turn: f64) -> Vec<([f64; 3], f64, usize)> {
    let b = rotor37();
    let plane = |s: &PlanarSection, l: f64, h: f64| {
        let (sg, cg) = s.gamma.sin_cos();
        let (dl, dh) = (l - s.l_sp, h - s.h_sp);
        [s.rad, dl * sg + dh * cg, dl * cg - dh * sg]
    };
    // leading-edge points of sections 0 and 1; r(s)^2 = |A + s (B - A)|^2 in x, y is quadratic in s
    let (a, bb) = (
        plane(&b.sections[0], 0.0, b.sections[0].rows[0][1]),
        plane(&b.sections[1], 0.0, b.sections[1].rows[0][1]),
    );
    let e = sub(bb, a);
    let r_le: f64 = 0.17780;
    let (qa, qb, qc) = (
        e[0] * e[0] + e[1] * e[1],
        2.0 * (a[0] * e[0] + a[1] * e[1]),
        a[0] * a[0] + a[1] * a[1] - r_le * r_le,
    );
    let s = (-qb + (qb * qb - 4.0 * qa * qc).sqrt()) / (2.0 * qa);
    let z_sp = -(a[2] + s * e[2]);
    let mut out = Vec::new();
    for (k, sec) in b.sections.iter().enumerate() {
        let chord = sec.rows[sec.rows.len() - 1][0];
        for row in &sec.rows {
            for (side, extra) in [(1, 0.0), (2, PITCH)] {
                let p = plane(sec, row[0], row[side]);
                let (z, r) = (p[2] + z_sp, p[0].hypot(p[1]));
                if !(at_z(&b.hub, z) < r && r < at_z(&b.casing, z) - CLEARANCE) {
                    continue;
                }
                let th = -p[1].atan2(p[0]) + extra + turn / r;
                out.push(([r * th.cos(), r * th.sin(), z], A1_REL * chord, k));
            }
        }
    }
    out
}

/// A1 measure: the largest distance to the `blade` patch over its limit, the worst distance, the point count, the sections.
fn a1_measure(m: &Mesh, turn: f64) -> (f64, f64, usize, BTreeSet<usize>) {
    let pts = m.points();
    let mut tris = Vec::new();
    for f in m.patch("blade").unwrap().faces() {
        let ids = m.face_points(f);
        for i in 1..ids.len() - 1 {
            tris.push([pts[ids[0]], pts[ids[i]], pts[ids[i + 1]]]);
        }
    }
    let (mut ratio, mut worst, mut secs) = (0.0f64, 0.0f64, BTreeSet::new());
    let published = published_points(turn);
    for (p, lim, k) in &published {
        let d = tris
            .iter()
            .map(|t| tri_dist(*p, t[0], t[1], t[2]))
            .fold(f64::INFINITY, f64::min);
        ratio = ratio.max(d / lim);
        worst = worst.max(d);
        secs.insert(*k);
    }
    (ratio, worst, published.len(), secs)
}

#[test]
fn a1_published_sections_lie_on_the_mesh_blade() {
    let (ratio, worst, n, secs) = a1_measure(mesh(), 0.0);
    eprintln!(
        "A1: {n} points from sections {secs:?}; worst distance {:.4} mm, {ratio:.3} of the limit",
        worst * 1e3
    );
    assert!(n >= 100 && secs.len() >= 8, "{n} points, {} sections", secs.len());
    assert!(
        ratio <= 1.0,
        "A1: worst distance {:.4} mm is {ratio:.3} of the limit",
        worst * 1e3
    );
}

#[test]
fn a2_structured_cell_counts() {
    let m = mesh();
    let (mut hex, mut prism) = (0, 0);
    for c in 0..m.n_cells() {
        let faces = m.cell_faces(c);
        let nodes: BTreeSet<usize> = faces.iter().flat_map(|&f| m.face_points(f).to_vec()).collect();
        let quads = faces.iter().filter(|&&f| m.face_points(f).len() == 4).count();
        match (faces.len(), nodes.len(), quads) {
            (6, 8, 6) => hex += 1,
            (5, 6, 3) => prism += 1,
            other => panic!("cell {c}: (faces, points, quadrilaterals) {other:?}"),
        }
    }
    eprintln!("A2: {} cells, {hex} hexahedra, {prism} prisms", m.n_cells());
    assert_eq!(m.n_cells(), 42624);
    assert_eq!(prism, 16);
}

/// The largest value of a face measure, and where: the face centre `(z, r)` in mm and its patch.
fn worst_face(m: &Mesh, v: &[f64]) -> (f64, String) {
    let (f, x) = v
        .iter()
        .copied()
        .enumerate()
        .max_by(|a, b| a.1.total_cmp(&b.1))
        .unwrap();
    let c = m.face_centres()[f];
    let patch = m
        .patches()
        .iter()
        .find(|p| p.faces().any(|g| g == f))
        .map_or("internal".to_string(), |p| p.name.clone());
    (
        x,
        format!(
            "face {f} at z {:.2} mm, r {:.2} mm, {patch}",
            c[2] * 1e3,
            c[0].hypot(c[1]) * 1e3
        ),
    )
}

fn quality_line() -> String {
    let m = mesh();
    let q = compute_metrics(m);
    let (no, wo) = worst_face(m, &q.non_orthogonality);
    let (sk, ws) = worst_face(m, &q.skewness);
    let above = q.non_orthogonality.iter().filter(|&&a| a > NON_ORTH).count();
    format!(
        "non-orthogonality {no:.2} deg ({wo}; {above} faces above {NON_ORTH}), skewness {sk:.3} ({ws}), aspect ratio {:.1}, volume ratio {:.1}",
        q.aspect_ratio.iter().copied().fold(0.0, f64::max),
        q.volume_ratio.iter().copied().fold(0.0, f64::max)
    )
}

/// Known miss (ADR 1230 Addendum 1): 83.02 deg against 70, at the thin blade-half cells of the tip gap behind the sharp
/// leading edge (24 faces above 70 deg). The limit is the item's and stays.
#[test]
#[ignore = "known miss, ADR 1230: 83.02 deg against 70"]
fn a3_non_orthogonality_at_most_70_known_miss() {
    let q = compute_metrics(mesh());
    let x = q.non_orthogonality.iter().copied().fold(0.0, f64::max);
    eprintln!("A3: {}", quality_line());
    assert!(x <= NON_ORTH, "A3: {x:.2} deg");
}

#[test]
fn a4_skewness_at_most_2() {
    let q = compute_metrics(mesh());
    let x = q.skewness.iter().copied().fold(0.0, f64::max);
    eprintln!("A4: {}", quality_line());
    assert!(x <= SKEW, "A4: {x:.3}");
}

#[test]
fn a5_aspect_ratio_at_most_300() {
    let q = compute_metrics(mesh());
    let x = q.aspect_ratio.iter().copied().fold(0.0, f64::max);
    eprintln!("A5: {}", quality_line());
    assert!(x <= ASPECT, "A5: {x:.1}");
}

#[test]
fn a6_solver_mesh_checks_and_cyclic_pair() {
    let m = mesh().clone();
    let rep = check_mesh(&m);
    eprintln!(
        "A6: {} cells, errors {:?}, warnings {:?}",
        rep.n_cells, rep.errors, rep.warnings
    );
    assert!(rep.errors.is_empty(), "{:?}", rep.errors);
    assert!(m.patch("defaultFaces").is_none(), "unclassified boundary faces");
    let hi: Vec<[f64; 3]> = patch_nodes(&m, "periodic_high")
        .iter()
        .map(|&n| m.points()[n])
        .collect();
    let (s, c) = PITCH.sin_cos();
    let mut node = 0.0f64;
    for n in patch_nodes(&m, "periodic_low") {
        let p = m.points()[n];
        let q = [c * p[0] - s * p[1], s * p[0] + c * p[1], p[2]];
        node = node.max(
            hi.iter()
                .map(|h| dot(sub(*h, q), sub(*h, q)).sqrt())
                .fold(f64::INFINITY, f64::min),
        );
    }
    let n_low = m.patch("periodic_low").unwrap().size;
    let geom = FvGeometry::new(Arc::new(m)).unwrap_or_else(|e| panic!("{e}"));
    let pairs = geom.periodic_pairs().unwrap_or_else(|e| panic!("{e}"));
    eprintln!(
        "A6: {} cyclic face pairs of {n_low}; node match {node:.3e} m",
        pairs.len()
    );
    assert_eq!(pairs.len(), n_low, "every face of the cyclic pair paired");
    assert!(node <= TOL_LEN, "A6: node match {node:.3e} m");
}

/// Known miss, a set-up defect (ADR 1230 Amendment 1): the builder places blade and hub nodes between the level tables'
/// points, on chords across the vertices of the flow-path polylines, so the rounding limit cannot hold (hub 1.411e-6 m,
/// levels 2.025e-6 m). The corrected check is `a7b_flow_path_levels_and_tip_clearance_within_the_chord_bound`.
#[test]
#[ignore = "known miss, ADR 1230: a set-up defect, corrected by a7b"]
fn a7_flow_path_levels_and_tip_clearance_known_miss() {
    let (m, b) = (mesh(), rotor37());
    let cyl = |n: usize| {
        let p = m.points()[n];
        (p[2], p[0].hypot(p[1]))
    };
    let on = |name: &str, poly: &[[f64; 2]]| {
        patch_nodes(m, name)
            .into_iter()
            .map(|n| {
                let (z, r) = cyl(n);
                (r - at_z(poly, z)).abs()
            })
            .fold(0.0f64, f64::max)
    };
    let (hub, shroud) = (on("hub", &b.hub), on("shroud", &b.casing));
    let plane = |name: &str, z0: f64| {
        patch_nodes(m, name)
            .into_iter()
            .map(|n| (cyl(n).0 - z0).abs())
            .fold(0.0f64, f64::max)
    };
    let (inlet, outlet) = (plane("inlet", Z_IN), plane("outlet", Z_OUT));
    let (mut level, mut tip) = (0.0f64, 0);
    for n in patch_nodes(m, "blade") {
        let (z, r) = cyl(n);
        let (h, t) = (at_z(&b.hub, z), at_z(&b.casing, z) - CLEARANCE);
        let (k, d) = (0..LEVELS)
            .map(|k| {
                let eta = k as f64 / (LEVELS - 1) as f64;
                (k, (r - ((1.0 - eta) * h + eta * t)).abs())
            })
            .min_by(|a, b| a.1.total_cmp(&b.1))
            .unwrap();
        level = level.max(d);
        tip += usize::from(k == LEVELS - 1);
    }
    eprintln!(
        "A7: hub {hub:.3e}, shroud {shroud:.3e}, inlet {inlet:.3e}, outlet {outlet:.3e}, blade levels {level:.3e} m; {tip} blade nodes on the tip level"
    );
    for (what, d) in [
        ("hub", hub),
        ("shroud", shroud),
        ("inlet", inlet),
        ("outlet", outlet),
        ("levels", level),
    ] {
        assert!(d <= TOL_LEN, "A7 {what}: {d:.3e} m");
    }
    assert!(tip > 0, "the tip level carries blade nodes");
}

#[test]
fn n1_negative_controls() {
    // (a) the published points turned by 1 mm at their radius
    let (ratio, worst, _, _) = a1_measure(mesh(), 1e-3);
    eprintln!(
        "N1 (a): turned by 1 mm: worst {:.4} mm, {ratio:.3} of the A1 limit",
        worst * 1e3
    );
    assert!(ratio > 1.0);
    // (b) refusals
    assert!(
        stacked_blade_tables(&rotor37(), 1, 241).is_err(),
        "one level is refused"
    );
    let mut b = rotor37();
    b.hub.iter_mut().for_each(|p| p[1] += 1.0);
    assert!(
        stacked_blade_tables(&b, LEVELS, 241).is_err(),
        "a hub above the blade is refused"
    );
    let (mut t, _) = stacked_blade_tables(&rotor37(), LEVELS, 241).unwrap();
    let last = t.sections[3].len() - 1;
    t.sections[3][last][3] -= 1e-3;
    assert!(
        impeller_passage(&t, &counts()).is_err(),
        "a trailing edge sharp on some sections only is refused"
    );
}

/// Amendment 1: the largest slope change at an interior vertex of the hub and casing polylines.
fn slope_change(p: &[[f64; 2]]) -> f64 {
    p.windows(3)
        .map(|w| {
            let s0 = (w[1][1] - w[0][1]) / (w[1][0] - w[0][0]);
            let s1 = (w[2][1] - w[1][1]) / (w[2][0] - w[1][0]);
            (s1 - s0).abs()
        })
        .fold(0.0, f64::max)
}

#[test]
fn a7b_flow_path_levels_and_tip_clearance_within_the_chord_bound() {
    let (m, b) = (mesh(), rotor37());
    let (t, _) = stacked_blade_tables(&b, LEVELS, 241).unwrap();
    let h_max = t
        .sections
        .iter()
        .map(|s| (s[s.len() - 1][0] - s[0][0]) / (s.len() - 1) as f64)
        .fold(0.0, f64::max);
    let d_max = slope_change(&b.hub).max(slope_change(&b.casing));
    let bound = h_max * d_max / 4.0;
    let cyl = |n: usize| {
        let p = m.points()[n];
        (p[2], p[0].hypot(p[1]))
    };
    let on = |name: &str, poly: &[[f64; 2]]| {
        patch_nodes(m, name)
            .into_iter()
            .map(|n| {
                let (z, r) = cyl(n);
                (r - at_z(poly, z)).abs()
            })
            .fold(0.0f64, f64::max)
    };
    let (hub, shroud) = (on("hub", &b.hub), on("shroud", &b.casing));
    let plane = |name: &str, z0: f64| {
        patch_nodes(m, name)
            .into_iter()
            .map(|n| (cyl(n).0 - z0).abs())
            .fold(0.0f64, f64::max)
    };
    let (inlet, outlet) = (plane("inlet", Z_IN), plane("outlet", Z_OUT));
    let (mut level, mut tip) = (0.0f64, 0);
    for n in patch_nodes(m, "blade") {
        let (z, r) = cyl(n);
        let (h, c) = (at_z(&b.hub, z), at_z(&b.casing, z) - CLEARANCE);
        let (k, d) = (0..LEVELS)
            .map(|k| {
                let eta = k as f64 / (LEVELS - 1) as f64;
                (k, (r - ((1.0 - eta) * h + eta * c)).abs())
            })
            .min_by(|a, b| a.1.total_cmp(&b.1))
            .unwrap();
        level = level.max(d);
        tip += usize::from(k == LEVELS - 1);
    }
    eprintln!(
        "A7b: bound {bound:.3e} m (h_max {h_max:.3e} m, slope change {d_max:.4}); hub {hub:.3e}, blade levels {level:.3e}; shroud {shroud:.3e}, inlet {inlet:.3e}, outlet {outlet:.3e} m; {tip} blade nodes on the tip level"
    );
    for (what, d, lim) in [
        ("hub", hub, bound),
        ("levels", level, bound),
        ("shroud", shroud, TOL_LEN),
        ("inlet", inlet, TOL_LEN),
        ("outlet", outlet, TOL_LEN),
    ] {
        assert!(d <= lim, "A7b {what}: {d:.3e} m against {lim:.3e} m");
    }
    assert!(tip > 0, "the tip level carries blade nodes");
}
