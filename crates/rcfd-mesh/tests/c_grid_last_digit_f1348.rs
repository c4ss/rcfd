// ADR 1424: the record of this file, the primary ADR of its tests.
//! F-1348 (ADR 1424): the link of the fallback chain and the largest angle of the `pursuit`, `smoothed`, `camber_seam` and
//! `camber_seam_h` meshes do not hang on the last digit of the staggers, except beside a stagger at which the chain switches.

use rcfd_mesh::fan::*;
use rcfd_mesh::fan_cgrid::*;
use rcfd_mesh::fan_design::ComputerFan;
use rcfd_mesh::fan_mesh::FirstCell;
use rcfd_mesh::fan_offset::build_offset_seam_mesh;
use rcfd_mesh::quality::check_mesh;

/// `n_up, n_chord, n_down, n_side, n_nose, n_core, n_span, n_gap, n_bl` and the first cell [m].
type Counts = ([usize; 9], f64);

const NAMES: [&str; 4] = ["pursuit", "smoothed", "camber_seam", "camber_seam_h"];
/// The largest accepted spread of the largest angle [deg] (A2, B2, C1).
const SPREAD: f64 = 0.1;
/// A set-up that is refused.
const REFUSED: usize = usize::MAX;

/// The options of a case value, as `fan_case::build` sets them.
fn options(name: &str) -> CGridOptions {
    match name {
        "pursuit" => CGridOptions::default(),
        "smoothed" => CGridOptions {
            radial_remap: true,
            smoothing: true,
            ..CGridOptions::default()
        },
        "camber_seam" => CGridOptions::camber_seam_construction(),
        "camber_seam_h" => CGridOptions::camber_seam_h_construction(),
        _ => panic!("{name}"),
    }
}

fn spec((n, h): Counts) -> CGridSpec {
    CGridSpec {
        n_up: n[0],
        n_chord: n[1],
        n_down: n[2],
        n_side: n[3],
        n_nose: n[4],
        n_core: n[5],
        n_span: n[6],
        n_gap: n[7],
        n_bl: n[8],
        growth: 1.2,
        first_cell: FirstCell::Height(h),
        front_gap: 0.3,
        include_blade: true,
    }
}

/// A blade between two stations: hub and tip of each pair; stagger in degrees.
struct Linear {
    n_blades: usize,
    r: [f64; 3],
    chord: [f64; 2],
    stagger: [f64; 2],
    camber: [f64; 2],
    thickness: [f64; 2],
    tip: [f64; 2],
}

impl Linear {
    fn fan(&self) -> AxialFan {
        let station = |i: usize| Station {
            radius: self.r[i],
            chord: self.chord[i],
            stagger: self.stagger[i].to_radians(),
            camber: self.camber[i],
            camber_pos: 0.4,
            thickness: self.thickness[i],
            sweep: self.tip[0] * i as f64,
            lean: self.tip[1] * i as f64,
        };
        AxialFan {
            n_blades: self.n_blades,
            r_hub: self.r[0],
            r_tip: self.r[1],
            tip_clearance: self.r[2],
            axial_extent: 0.7,
            z_le_root: 0.3,
            family: SectionFamily::Naca4,
            stations: vec![station(0), station(1)],
        }
    }
}

/// FAN-01 (ADR 0075 amendment 1): its 16 registered sections.
fn fan01() -> AxialFan {
    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../validation-data/reference/w34d_fan01_cad_sections.csv"
    );
    let text = std::fs::read_to_string(path).unwrap();
    let rows: Vec<Vec<f64>> = text
        .lines()
        .filter(|l| !l.starts_with('#') && !l.starts_with("r_mm"))
        .map(|l| l.split(',').take(8).map(|v| v.trim().parse().unwrap()).collect())
        .filter(|r: &Vec<f64>| r[0] != 247.0)
        .collect();
    assert_eq!(rows.len(), 16);
    let (x0, t0) = (rows[0][6], rows[0][7]);
    AxialFan {
        n_blades: 9,
        r_hub: 0.124,
        r_tip: 0.2475,
        tip_clearance: 0.0025,
        axial_extent: 0.4,
        z_le_root: 0.1,
        family: SectionFamily::Naca4,
        stations: rows
            .iter()
            .map(|s| Station {
                radius: s[0] * 1e-3,
                chord: s[1] * 1e-3,
                stagger: s[2].to_radians(),
                camber: s[3],
                camber_pos: s[4],
                thickness: s[5],
                sweep: (s[6] - x0) * 1e-3,
                lean: s[0] * 1e-3 * (s[7] - t0).to_radians(),
            })
            .collect(),
    }
}

fn fan(name: &str) -> AxialFan {
    match name {
        // blade B of ADR 0065 and the third passage of ADR 1367
        "b" | "t" => {
            let b = name == "b";
            Linear {
                n_blades: if b { 5 } else { 6 },
                r: [0.10, 0.30, 0.01],
                chord: if b { [0.10, 0.07] } else { [0.085, 0.06] },
                stagger: if b { [35.0, 20.0] } else { [30.0, 15.0] },
                camber: [0.04, 0.04],
                thickness: [0.10, 0.06],
                tip: [0.01, 0.005],
            }
            .fan()
        }
        "f" => fan01(),
        "d" => ComputerFan::default().axial_fan(0, 0.03, 0.04),
        "N1" => Linear {
            n_blades: 4,
            r: [0.09, 0.26, 0.009],
            chord: [0.09, 0.065],
            stagger: [28.0, 14.0],
            camber: [0.03, 0.03],
            thickness: [0.11, 0.07],
            tip: [0.006, 0.003],
        }
        .fan(),
        "N2" => Linear {
            n_blades: 7,
            r: [0.12, 0.28, 0.008],
            chord: [0.08, 0.06],
            stagger: [33.0, 19.0],
            camber: [0.05, 0.04],
            thickness: [0.09, 0.06],
            tip: [0.008, 0.0],
        }
        .fan(),
        _ => panic!("{name}"),
    }
}

/// The blade with every stagger times `factor (1 + k 2.3e-16)`.
fn turned(f: &AxialFan, factor: f64, k: i32) -> AxialFan {
    let mut f = f.clone();
    for s in &mut f.stations {
        s.stagger *= factor * (1.0 + 2.3e-16 * f64::from(k));
    }
    f
}

/// The link of the chain, one for all layers, and the largest angle [deg] of a mesh.
#[derive(Clone, Copy, Debug)]
struct Outcome {
    link: usize,
    angle: f64,
}

fn outcome(f: &AxialFan, s: &CGridSpec, name: &str) -> Outcome {
    match build_cgrid_mesh_with(f, s, &options(name)) {
        Ok(m) => Outcome {
            link: m.construction_step,
            angle: check_mesh(&m.mesh).max_non_orthogonality,
        },
        Err(_) => Outcome {
            link: REFUSED,
            angle: f64::NAN,
        },
    }
}

/// The meshes of `k` in `-most..=most`, summed up.
struct Row {
    base: Outcome,
    links: Vec<usize>,
    spread: f64,
}

impl Row {
    fn of(f: &AxialFan, factor: f64, s: &CGridSpec, name: &str, most: i32) -> Row {
        let all: Vec<Outcome> = (-most..=most)
            .map(|k| outcome(&turned(f, factor, k), s, name))
            .collect();
        // refused meshes have no angle: `min` and `max` skip NaN
        let (lo, hi) = all.iter().fold((f64::INFINITY, f64::NEG_INFINITY), |a, o| {
            (a.0.min(o.angle), a.1.max(o.angle))
        });
        Row {
            base: all[most as usize],
            links: all.iter().map(|o| o.link).collect(),
            spread: if hi >= lo { hi - lo } else { 0.0 },
        }
    }

    fn changed(&self) -> usize {
        self.links.iter().filter(|l| **l != self.base.link).count()
    }

    fn say(&self) -> String {
        let link = |l: usize| {
            if l == REFUSED {
                "refused".into()
            } else {
                format!("link {l}")
            }
        };
        let mut seen: Vec<usize> = self.links.clone();
        seen.sort_unstable();
        seen.dedup();
        let seen: Vec<String> = seen
            .iter()
            .map(|l| format!("{} x {}", self.links.iter().filter(|m| *m == l).count(), link(*l)))
            .collect();
        format!(
            "{}, angle {:.4}, spread {:.1e}, changed {}",
            seen.join(" + "),
            self.base.angle,
            self.spread,
            self.changed()
        )
    }

    fn missed(&self) -> bool {
        self.changed() > 0 || self.spread > SPREAD
    }
}

const SMALL: [usize; 9] = [8, 16, 8, 10, 4, 1, 14, 7, 2];
const LARGE: [usize; 9] = [12, 24, 12, 15, 6, 1, 20, 9, 3];
const FAN_SMALL: Counts = ([8, 24, 8, 10, 6, 2, 10, 7, 2], 1e-4);
const FAN_LARGE: Counts = ([12, 36, 12, 15, 9, 2, 15, 9, 3], 7e-5);
const H1: Counts = ([7, 15, 9, 11, 4, 1, 11, 6, 2], 9e-4);
const H2: Counts = ([9, 20, 11, 13, 5, 2, 15, 8, 2], 8e-4);

#[test]
fn a_the_last_digit_changes_neither_link_nor_angle() {
    let mut missed = Vec::new();
    for (f, counts, names) in [("b", (SMALL, 1e-3), &NAMES[..]), ("d", FAN_SMALL, &NAMES[2..])] {
        for name in names {
            let r = Row::of(&fan(f), 1.0, &spec(counts), name, 2);
            println!("A {f} {name}: {}", r.say());
            assert_ne!(r.base.link, REFUSED, "{f} {name}");
            if r.missed() {
                missed.push(format!("{f} {name}: {}", r.say()));
            }
        }
    }
    assert!(missed.is_empty(), "{missed:#?}");
}

#[test]
#[ignore = "600 meshes, half an hour; run once for ADR 1424 (F-1348)"]
fn a_the_last_digit_on_all_known_set_ups() {
    let mut missed = Vec::new();
    for f in ["b", "t", "f", "d"] {
        let camber_only = f == "f" || f == "d";
        for name in &NAMES[if camber_only { 2 } else { 0 }..] {
            let sizes: [Counts; 2] = match f {
                "d" => [FAN_SMALL, FAN_LARGE],
                "f" => [(SMALL, 5e-4), (LARGE, 4e-4)],
                _ if *name == "pursuit" => [(SMALL, 1e-3), ([10, 16, 10, 14, 4, 1, 18, 9, 2], 8e-4)],
                _ => [(SMALL, 1e-3), (LARGE, 7e-4)],
            };
            for c in sizes {
                let r = Row::of(&fan(f), 1.0, &spec(c), name, 12);
                println!("A {f} {name} {:?}: {}", c.0, r.say());
                if r.missed() || r.base.link == REFUSED {
                    missed.push(format!("{f} {name} {:?}: {}", c.0, r.say()));
                }
            }
        }
    }
    assert!(missed.is_empty(), "{missed:#?}");
}

#[test]
#[ignore = "400 meshes, many minutes; run once for ADR 1424 (F-1348)"]
fn b_the_last_digit_on_two_blades_not_seen_before() {
    let mut missed = Vec::new();
    for name in NAMES {
        let mut built = 0;
        for f in ["N1", "N2"] {
            for c in [H1, H2] {
                let r = Row::of(&fan(f), 1.0, &spec(c), name, 12);
                println!("B {f} {name} {:?}: {}", c.0, r.say());
                built += usize::from(r.base.link != REFUSED);
                if r.missed() {
                    missed.push(format!("{f} {name} {:?}: {}", c.0, r.say()));
                }
            }
        }
        println!("B3 {name}: {built} of 4 built");
        if built == 0 {
            missed.push(format!("B3 {name}: none is built"));
        }
    }
    assert!(missed.is_empty(), "{missed:#?}");
}

/// Two neighbouring stagger factors with different links: both built if the scan finds such a pair, else the first built one beside
/// a refused one.
fn switch(f: &AxialFan, s: &CGridSpec, name: &str) -> Option<([f64; 2], [Outcome; 2])> {
    let scan: Vec<(f64, Outcome)> = (0..=24)
        .map(|q| 1.0 + 0.05 * f64::from(q))
        .map(|x| (x, outcome(&turned(f, x, 0), s, name)))
        .collect();
    let of_kind = |both: bool| {
        scan.windows(2).find(|w| {
            let refused = w.iter().filter(|x| x.1.link == REFUSED).count();
            w[0].1.link != w[1].1.link && refused == usize::from(!both)
        })
    };
    let w = of_kind(true).or_else(|| of_kind(false))?;
    let ([mut lo, mut hi], [mut a, mut b]) = ([w[0].0, w[1].0], [w[0].1, w[1].1]);
    while hi.to_bits() - lo.to_bits() > 1 {
        let mid = f64::from_bits((lo.to_bits() + hi.to_bits()) / 2);
        let m = outcome(&turned(f, mid, 0), s, name);
        if m.link == a.link {
            (lo, a) = (mid, m);
        } else {
            (hi, b) = (mid, m);
        }
    }
    Some(([lo, hi], [a, b]))
}

#[test]
#[ignore = "about 3000 meshes, hours; run once for ADR 1424 (F-1348)"]
fn c_beside_a_switch_of_the_chain() {
    let (mut missed, mut two) = (Vec::new(), 0);
    for f in ["N1", "N2"] {
        for name in NAMES {
            let (blade, s) = (fan(f), spec(H1));
            let Some(([lo, hi], ends)) = switch(&blade, &s, name) else {
                println!("C {f} {name}: no switch between 1.00 and 2.20");
                continue;
            };
            println!("C {f} {name}: switch at {lo:.17}, {ends:?}");
            let at = Row::of(&blade, lo, &s, name, 12);
            println!("C2 {f} {name} at the switch: {}", at.say());
            two += usize::from(at.changed() > 0);
            for d in [1e-14, 1e-13, 1e-12, 1e-11, 1e-10, 1e-9] {
                for (side, x) in [("below", lo * (1.0 - d)), ("above", hi * (1.0 + d))] {
                    let r = Row::of(&blade, x, &s, name, 12);
                    println!("C2 {f} {name} {d:e} {side}: {}", r.say());
                    if d == 1e-9 && r.missed() {
                        missed.push(format!("C1 {f} {name} {side}: {}", r.say()));
                    }
                }
            }
        }
    }
    println!("K1: {two} switches with two outcomes");
    assert!(two >= 1, "K1");
    assert!(missed.is_empty(), "{missed:#?}");
}

/// K2: the construction with the known fault, on the mesh that shows it (ADR 1422, row X2).
#[test]
#[ignore = "25 meshes; a control and record of ADR 1424 (F-1348)"]
fn k2_offset_seam_hangs_on_the_last_digit() {
    let (f, s) = (fan("d"), spec(([10, 21, 14, 10, 3, 1, 21, 8, 3], 7.07e-5)));
    let v: Vec<f64> = (-12..=12)
        .map(|k| {
            let m = build_offset_seam_mesh(&turned(&f, 1.0, k), &s).unwrap_or_else(|e| panic!("{e:?}"));
            check_mesh(&m.mesh).max_non_orthogonality
        })
        .collect();
    println!("K2: {v:.2?}");
    let spread = v.iter().fold(f64::MIN, |a, b| a.max(*b)) - v.iter().fold(f64::MAX, |a, b| a.min(*b));
    assert!(!cfg!(windows) || spread >= 1.0, "K2: {spread}");
}
