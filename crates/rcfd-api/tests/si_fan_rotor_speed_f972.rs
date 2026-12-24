//! F-972 (ADR 1504): the bladed hub of F-406 (7 tied blades) at speed, one cyclic sector against the full rotor. Table A has
//! stress stiffening and spin softening, table B also the Coriolis term. For every nodal diameter 0 to 3 and every speed the
//! sector's frequencies equal the full rotor's (A1, B1; the diameter of a full mode by its share, IX); at rest they have the
//! bits of F-406's sector (R1, R2); the crossings of engine orders 1 to 7 are listed with their nodal diameter (X1 to X3);
//! N1 and N2 are negative controls. The fast test uses a coarser mesh and 3 speeds; the two ignored tests are the heavy
//! records on F-406's coarse mesh with 9 speeds. Nothing here is validated against a measured rotor.

use rcfd_fem::builders::{computer_fan_blade_tet10, hex_box};
use rcfd_fem::cyclic::{full_rotor, modal_analysis_harmonic, FullRotor};
use rcfd_fem::modal::ModalOptions;
use rcfd_fem::rotating::{
    engine_order_crossings, whirl_order_crossings, CampbellTable, RotatingOptions, RotatingPart, RotatingSector,
    WhirlSolver,
};
use rcfd_fem::tie::{add_tie, assemble_parts, TieMethod, TieOptions};
use rcfd_fem::{Constraint, Material, SolidMesh, SolidModel};
use rcfd_linalg::eigen::ResidualTest;
use rcfd_mesh::fan_design::ComputerFan;
use std::f64::consts::PI;

const E_MOD: f64 = 2.5e9;
const NU: f64 = 0.38;
const RHO: f64 = 1300.0;
const AXIS: [f64; 3] = [0.0, 0.0, 1.0];
const SECTORS: usize = 7;
const DIAMETERS: [usize; 4] = [0, 1, 2, 3];
const ORDERS: [u32; 7] = [1, 2, 3, 4, 5, 6, 7];
/// The nodal diameter that engine orders 1 to 7 excite on 7 sectors, by hand (ADR 1504 D7).
const EXCITED_DIAMETER: [usize; 7] = [1, 2, 3, 3, 2, 1, 0];
/// Families (blade modes) per index; the lowest third one gives the cut-off (D5).
const MODES: usize = 3;

/// The record: every row is printed, the test fails at the end if one missed. A non-finite value is a miss.
struct Record {
    text: String,
    missed: Vec<String>,
}

impl Record {
    fn new() -> Record {
        Record {
            text: String::new(),
            missed: Vec::new(),
        }
    }
    fn say(&mut self, line: &str) {
        println!("{line}");
        self.text.push_str(line);
        self.text.push('\n');
    }
    fn holds(&mut self, id: &str, ok: bool, detail: &str) {
        self.say(&format!("{id}: {} ({detail})", if ok { "met" } else { "MISSED" }));
        if !ok {
            self.missed.push(format!("{id}: {detail}"));
        }
    }
    fn at_most(&mut self, id: &str, v: f64, limit: f64) {
        self.holds(id, v.is_finite() && v <= limit, &format!("{v:.4e}, limit <= {limit:e}"));
    }
    fn at_least(&mut self, id: &str, v: f64, limit: f64) {
        self.holds(id, v.is_finite() && v >= limit, &format!("{v:.6e}, limit >= {limit:e}"));
    }
    /// Writes the record to `CARGO_TARGET_TMPDIR/f972/<name>.txt` and fails on a miss.
    fn finish(self, name: &str) {
        let dir = std::path::PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("f972");
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join(format!("{name}.txt")), &self.text).unwrap();
        assert!(self.missed.is_empty(), "missed: {:#?}", self.missed);
    }
}

fn rpm(n: f64) -> f64 {
    n * 2.0 * PI / 60.0
}

fn material() -> Material {
    Material::isotropic_elastic(E_MOD, NU, RHO, 0.0).unwrap()
}

/// The modal options of F-406.
fn modal_options(modes: usize) -> ModalOptions {
    ModalOptions::new(modes)
        .tolerance(1e-12)
        .residual_test(ResidualTest::Backward)
}

/// D4: table A, or table B with the Coriolis term and the sparse whirl solver.
fn options(modes: usize, coriolis: bool) -> RotatingOptions {
    let mut o = RotatingOptions::new(modes).modal(modal_options(modes));
    o.coriolis = coriolis;
    o.whirl_solver = WhirlSolver::Sparse;
    o
}

/// The Hex8 hub sector of ADR 1118 D3 about `theta_c`.
fn hub_sector(cf: &ComputerFan, theta_c: f64, div: [usize; 3]) -> SolidMesh {
    let a = PI / SECTORS as f64;
    let r0 = cf.r_hub - 0.003;
    let b = hex_box([r0, theta_c - a, cf.hub.z_start], [0.003, 2.0 * a, cf.hub.length], div).unwrap();
    let nodes = b
        .nodes()
        .iter()
        .map(|p| [p[0] * p[1].cos(), p[0] * p[1].sin(), p[2]])
        .collect();
    let mut m = SolidMesh::new(nodes).unwrap();
    for blk in b.blocks() {
        m.add_block(blk.kind(), blk.connectivity().to_vec()).unwrap();
    }
    let names: Vec<String> = b.node_set_names().map(String::from).collect();
    for s in names {
        m.add_node_set(&s, b.node_set(&s).unwrap().to_vec()).unwrap();
    }
    let names: Vec<String> = b.element_set_names().map(String::from).collect();
    for s in names {
        m.add_element_set(&s, b.element_set(&s).unwrap().to_vec()).unwrap();
    }
    let names: Vec<String> = b.surface_set_names().map(String::from).collect();
    for s in names {
        m.add_surface_set(&s, b.surface_set(&s).unwrap().to_vec()).unwrap();
    }
    m
}

/// The materials, the bore held, and the tie of the blade roots to the hub's outer surface; the tie's projections.
fn bladed_model(mesh: SolidMesh, cyclic: bool) -> (SolidModel, usize) {
    let mut m = SolidModel::new(mesh);
    m.add_material("hub.all", material()).unwrap();
    m.add_material("blade.all", material()).unwrap();
    for c in 0..3 {
        m.add_constraint(Constraint::displacement("hub.xmin", c, 0.0)).unwrap();
    }
    if cyclic {
        m.add_constraint(Constraint::cyclic("hub.ymin", "hub.ymax", AXIS, [0.0; 3], SECTORS))
            .unwrap();
    }
    let rep = add_tie(
        &mut m,
        "blade.hub",
        "hub.xmax",
        &TieOptions::new(TieMethod::NodeToSurface),
    )
    .unwrap();
    (m, rep.projections.len())
}

/// The sector of ADR 1118 D3 and its set-up row HB0 (whether it holds, and its record).
fn bladed_sector(blade_div: [usize; 3], hub_div: [usize; 3]) -> (SolidModel, bool, String) {
    let cf = ComputerFan::default();
    let blade = computer_fan_blade_tet10(&cf, 0, blade_div).unwrap();
    let root: Vec<usize> = blade.surface_set_nodes("hub").unwrap();
    let th: Vec<f64> = root
        .iter()
        .map(|&n| blade.nodes()[n][1].atan2(blade.nodes()[n][0]))
        .collect();
    let z: Vec<f64> = root.iter().map(|&n| blade.nodes()[n][2]).collect();
    let (t_lo, t_hi) = th
        .iter()
        .fold((f64::INFINITY, f64::NEG_INFINITY), |(a, b), &x| (a.min(x), b.max(x)));
    let (z_lo, z_hi) = z
        .iter()
        .fold((f64::INFINITY, f64::NEG_INFINITY), |(a, b), &x| (a.min(x), b.max(x)));
    let theta_c = 0.5 * (t_lo + t_hi);
    let a = PI / SECTORS as f64;
    let hub = hub_sector(&cf, theta_c, hub_div);
    let mesh = assemble_parts(&[("hub", &hub), ("blade", &blade)]).unwrap();
    let (sector, projected) = bladed_model(mesh, true);
    let inside = t_hi - t_lo < 2.0 * a && z_lo > cf.hub.z_start && z_hi < cf.hub.z_start + cf.hub.length;
    let detail = format!(
        "theta {t_lo:.5} to {t_hi:.5} rad (sector {:.5}), z {z_lo:.5} to {z_hi:.5} m, {projected} of {} projected",
        2.0 * a,
        root.len()
    );
    (sector, inside && projected == root.len(), detail)
}

/// The table of one index: its tracks and its crossings are the library's.
struct Family {
    table: CampbellTable,
    crossings: Vec<rcfd_fem::rotating::Crossing>,
    excited: Vec<bool>,
}

/// The sector's table over the diameters 0 to 3: A (`whirl` false) or B.
fn sector_table(sec: &RotatingSector, speeds: &[f64], whirl: bool) -> Vec<Family> {
    let excites = |o: u32, k: usize| rcfd_fem::rotating::engine_order_excites(o, k, SECTORS);
    if whirl {
        let c = sec.whirl_campbell(&DIAMETERS, speeds).unwrap();
        c.families
            .iter()
            .zip(&c.harmonics)
            .map(|(f, &k)| {
                let crossings: Vec<_> = ORDERS.iter().flat_map(|&o| f.crossings(o)).collect();
                Family {
                    table: f.table.clone(),
                    excited: crossings.iter().map(|x| excites(x.order, k)).collect(),
                    crossings,
                }
            })
            .collect()
    } else {
        let c = sec.campbell(&DIAMETERS, speeds).unwrap();
        let all: Vec<_> = ORDERS.iter().flat_map(|&o| c.crossings(o)).collect();
        c.families
            .iter()
            .map(|f| {
                let mine: Vec<_> = all.iter().filter(|x| x.harmonic == f.harmonic).collect();
                Family {
                    table: f.table.clone(),
                    crossings: mine.iter().map(|x| x.crossing).collect(),
                    excited: mine.iter().map(|x| x.excited).collect(),
                }
            })
            .collect()
    }
}

/// The frequencies of one index at speed `j`, ascending.
fn sorted_at(table: &CampbellTable, j: usize) -> Vec<f64> {
    let mut v: Vec<f64> = table.tracks.iter().filter_map(|t| t.frequencies[j]).collect();
    v.sort_by(f64::total_cmp);
    v
}

/// Copies of each table entry in the full rotor: a pair of table A stands for two modes, a wave of table B for one.
fn copies(k: usize, whirl: bool) -> usize {
    if k > 0 && !whirl {
        2
    } else {
        1
    }
}

/// D5: per diameter the full-rotor list the sector predicts below the cut-off, and the cut-off, Hz.
fn predicted(lists: &[Vec<f64>], whirl: bool) -> (Vec<Vec<f64>>, f64) {
    let third = |k: usize| if whirl && k > 0 { 2 * (MODES - 1) } else { MODES - 1 };
    let f_c = lists
        .iter()
        .enumerate()
        .map(|(k, l)| l[third(k)])
        .fold(f64::INFINITY, f64::min);
    let cut = f_c * (1.0 - 1e-6);
    let out = lists
        .iter()
        .enumerate()
        .map(|(k, l)| {
            l.iter()
                .filter(|&&f| f < cut)
                .flat_map(|&f| vec![f; copies(k, whirl)])
                .collect()
        })
        .collect();
    (out, cut)
}

/// D6: the share of each nodal diameter in a full mode `re + i im` (`im` empty for a real mode).
fn shares(fr: &FullRotor, sector: &SolidModel, full: &SolidModel, re: &[f64], im: &[f64]) -> [f64; 4] {
    let dofs = full.dof_map();
    let nodes = sector.mesh().nodes().len();
    let mut out = [0.0; 4];
    let mut total = 0.0;
    for p in 0..nodes {
        // The displacement of node p on each sector, turned back by the sector's angle.
        let mut v = [[(0.0f64, 0.0f64); 3]; SECTORS];
        for (j, vj) in v.iter_mut().enumerate() {
            let (s, c) = (2.0 * PI * j as f64 / SECTORS as f64).sin_cos();
            let node = fr.node(j, p);
            let eq: Vec<usize> = (0..3).map(|i| dofs.equation(node, i).unwrap()).collect();
            let back = |x: &[f64]| {
                let (a, b) = (x[eq[0]], x[eq[1]]);
                [c * a + s * b, -s * a + c * b, x[eq[2]]]
            };
            let r = back(re);
            let i = if im.is_empty() { [0.0; 3] } else { back(im) };
            for d in 0..3 {
                vj[d] = (r[d], i[d]);
                total += r[d] * r[d] + i[d] * i[d];
            }
        }
        for m in 0..SECTORS {
            for d in 0..3 {
                let (mut cr, mut ci) = (0.0, 0.0);
                for (j, vj) in v.iter().enumerate() {
                    let (s, c) = (2.0 * PI * ((j * m) % SECTORS) as f64 / SECTORS as f64).sin_cos();
                    cr += c * vj[d].0 + s * vj[d].1;
                    ci += c * vj[d].1 - s * vj[d].0;
                }
                out[m.min(SECTORS - m)] += (cr * cr + ci * ci) / SECTORS as f64;
            }
        }
    }
    out.map(|x| x / total)
}

/// The largest relative difference of two lists over their common length.
fn worst(a: &[f64], b: &[f64]) -> f64 {
    a.iter()
        .zip(b)
        .fold(0.0, |s, (x, y)| f64::max(s, (x - y).abs() / y.abs()))
}

/// F-406's recorded values at rest, Hz: k = 0, k = 1, and the cut-off `f_c (1 - 1e-6)` (ADR 1118 addendum 1; ADR 1504
/// amendment 1).
const F406: [f64; 3] = [185.798880, 185.799444, 1269.207986];

/// The largest difference, Hz, of the frequencies at rest from F-406's: k = 0, k = 1 and `factor` times the smallest third.
fn f406_difference(rest: &[Vec<f64>], factor: f64) -> f64 {
    let f_c = rest.iter().map(|f| f[2]).fold(f64::INFINITY, f64::min);
    [rest[0][0], rest[1][0], f_c * factor]
        .iter()
        .zip(&F406)
        .fold(0.0f64, |s, (a, b)| s.max((a - b).abs()))
}

/// One table on one mesh: every row of ADR 1504.
fn run(rec: &mut Record, blade_div: [usize; 3], hub_div: [usize; 3], speeds: &[f64], whirl: bool, f406_mesh: bool) {
    let t = if whirl { "B" } else { "A" };
    let clock = std::time::Instant::now();
    let (sector, s0, detail) = bladed_sector(blade_div, hub_div);
    rec.holds("S0 root inside the hub sector, every root node projected", s0, &detail);
    let sec = RotatingSector::new(&sector, &options(MODES, whirl)).unwrap();
    let fams = sector_table(&sec, speeds, whirl);

    // R1: the bits of F-406's call at rest.
    let (mut same, mut rest) = (speeds[0] == 0.0, Vec::new());
    for &k in &DIAMETERS {
        let h = modal_analysis_harmonic(&sector, &[], k, &modal_options(MODES)).unwrap();
        let bits = |v: &[f64]| v.iter().map(|x| x.to_bits()).collect::<Vec<_>>();
        let col: Vec<f64> = fams[k].table.tracks.iter().map(|t| t.eigenvalues[0].unwrap()).collect();
        if whirl {
            let r = sec.whirl_modes(k, 0.0).unwrap();
            let v: Vec<f64> = r.modes().unwrap().modes.iter().map(|m| m.eigenvalue).collect();
            same &= bits(&v) == bits(&h.eigenvalues) && bits(&col) == bits(&h.eigenvalues);
        } else {
            let r = sec.modes(k, 0.0).unwrap();
            same &= bits(&r.modes().unwrap().eigenvalues) == bits(&h.eigenvalues) && bits(&col) == bits(&h.values);
        }
        rest.push(h.frequencies.clone());
    }
    rec.holds("R1 the bits of F-406's sector at rest", same, "4 diameters");
    if f406_mesh {
        let d = f406_difference(&rest, 1.0 - 1e-6);
        rec.at_most("R2 F-406's recorded frequencies, Hz", d, 1e-6);
    }

    // L0: stiffness at every speed, complete tracks.
    let complete = fams
        .iter()
        .all(|f| f.table.losses.is_empty() && f.table.tracks.iter().all(|t| t.frequencies.iter().all(Option::is_some)));
    rec.holds(
        "L0 no loss of stiffness, complete tracks",
        complete,
        "every diameter and speed",
    );
    for (k, f) in fams.iter().enumerate() {
        for (j, w) in speeds.iter().enumerate() {
            rec.say(&format!(
                "table {t}: diameter {k}, {:.0} rpm: {:?} Hz",
                w * 60.0 / (2.0 * PI),
                sorted_at(&f.table, j)
            ));
        }
    }
    rec.say(&format!("sector done after {:.0} s", clock.elapsed().as_secs_f64()));

    // The full rotor, speed by speed.
    let fr = full_rotor(&sector).unwrap();
    let (full, _) = bladed_model(fr.mesh().clone(), false);
    rec.say(&format!(
        "full rotor: {} nodes, {} equations",
        full.mesh().nodes().len(),
        full.dof_map().n_equations()
    ));
    let lists_at = |j: usize| -> Vec<Vec<f64>> { fams.iter().map(|f| sorted_at(&f.table, j)).collect() };
    let mut modes_of_full = 0;
    for j in 0..speeds.len() {
        let n: usize = predicted(&lists_at(j), whirl).0.iter().map(Vec::len).sum();
        modes_of_full = modes_of_full.max(n + 2);
    }
    let part = RotatingPart::new(&full, AXIS, [0.0; 3], &options(modes_of_full, whirl)).unwrap();
    let (mut counts, mut diff, mut share) = (true, 0.0f64, 1.0f64);
    let mut by_diameter: Vec<Vec<Vec<f64>>> = Vec::new();
    for (j, &w) in speeds.iter().enumerate() {
        let (want, cut) = predicted(&lists_at(j), whirl);
        // (frequency, re, im) of the full modes.
        let modes: Vec<(f64, Vec<f64>, Vec<f64>)> = if whirl {
            let r = part.whirl_modes(w).unwrap();
            let m = r.modes().expect("the full rotor has its stiffness");
            m.modes
                .iter()
                .map(|m| (m.frequency, m.re.clone(), m.im.clone()))
                .collect()
        } else {
            let r = part.modes(w).unwrap();
            let m = r.modes().expect("the full rotor has its stiffness");
            m.frequencies
                .iter()
                .zip(&m.modes)
                .map(|(&f, x)| (f, x.clone(), Vec::new()))
                .collect()
        };
        let mut got: Vec<Vec<f64>> = vec![Vec::new(); 4];
        for (f, re, im) in modes.iter().filter(|m| m.0 < cut) {
            let s = shares(&fr, &sector, &full, re, im);
            let k = (0..4).max_by(|&a, &b| s[a].total_cmp(&s[b])).unwrap();
            share = share.min(s[k]);
            got[k].push(*f);
        }
        let equal = modes.last().is_some_and(|m| m.0 >= cut) && (0..4).all(|k| got[k].len() == want[k].len());
        counts &= equal;
        let d = (0..4).fold(0.0f64, |s, k| s.max(worst(&want[k], &got[k])));
        diff = diff.max(d);
        rec.say(&format!(
            "{t} at {:.0} rpm: counts per diameter {:?} against {:?}, largest difference {d:.3e}, {:.0} s",
            w * 60.0 / (2.0 * PI),
            want.iter().map(Vec::len).collect::<Vec<_>>(),
            got.iter().map(Vec::len).collect::<Vec<_>>(),
            clock.elapsed().as_secs_f64()
        ));
        by_diameter.push(got);
    }
    rec.holds(&format!("{t}1 equal counts per diameter"), counts, "every speed");
    rec.at_most(&format!("{t}1 sector against full rotor"), diff, 1e-6);
    rec.at_least("IX smallest share of the diameter of a full mode", share, 0.9);

    // X1, X2: the crossings, with those of the full rotor's lists.
    let (mut count_ok, mut speed_diff, mut flags, mut listed) = (true, 0.0f64, true, 0);
    for (k, f) in fams.iter().enumerate() {
        let c = copies(k, whirl);
        let width = by_diameter.iter().map(|g| g[k].len() / c).min().unwrap();
        let branch = |i: usize| -> Vec<f64> {
            by_diameter
                .iter()
                .map(|g| 2.0 * PI * g[k][c * i..c * i + c].iter().sum::<f64>() / c as f64)
                .collect()
        };
        for (e, &order) in ORDERS.iter().enumerate() {
            let mut want: Vec<f64> = Vec::new();
            for i in 0..width {
                let w = branch(i);
                want.extend(if whirl {
                    whirl_order_crossings(speeds, &w.iter().map(|&x| Some(x)).collect::<Vec<_>>(), order)
                } else {
                    engine_order_crossings(speeds, &w.iter().map(|&x| Some(x * x)).collect::<Vec<_>>(), order)
                });
            }
            want.sort_by(f64::total_cmp);
            let mut got: Vec<f64> = f
                .crossings
                .iter()
                .filter(|x| x.order == order)
                .map(|x| x.speed)
                .collect();
            got.sort_by(f64::total_cmp);
            count_ok &= want.len() == got.len();
            speed_diff = speed_diff.max(worst(&got, &want));
            for (x, &excited) in f.crossings.iter().zip(&f.excited).filter(|(x, _)| x.order == order) {
                listed += 1;
                flags &= excited == (EXCITED_DIAMETER[e] == k);
                // X3 (reported): the sector solved at the crossing speed.
                let direct = if excited {
                    let all: Vec<f64> = if whirl {
                        let r = sec.whirl_modes(k, x.speed).unwrap();
                        r.modes().unwrap().modes.iter().map(|m| m.frequency).collect()
                    } else {
                        sec.modes(k, x.speed).unwrap().modes().unwrap().frequencies.clone()
                    };
                    let d = all
                        .iter()
                        .map(|f| (f / x.frequency - 1.0).abs())
                        .fold(f64::INFINITY, f64::min);
                    format!(", direct solve {d:.2e}")
                } else {
                    String::new()
                };
                rec.say(&format!(
                    "crossing {t}: order {order}, nodal diameter {k}, track {}, {:.6} rad/s ({:.2} rpm), {:.6} Hz, {}{direct}",
                    x.track,
                    x.speed,
                    x.speed * 60.0 / (2.0 * PI),
                    x.frequency,
                    if excited { "excited" } else { "not excited" }
                ));
            }
        }
    }
    rec.holds(
        "X1 equal number of crossings",
        count_ok && listed > 0,
        &format!("{listed} listed"),
    );
    rec.at_most("X1 crossing speeds against the full rotor's", speed_diff, 1e-6);
    rec.holds("X2 excited nodal diameters", flags, "hand list of D7");

    // N1, N2: the sector without the term against the full rotor with it, at the largest speed.
    let mut o = options(MODES, false);
    o.spin_softening = whirl;
    let off = RotatingSector::new(&sector, &o).unwrap();
    let top = &speeds[speeds.len() - 1..];
    let lists: Vec<Vec<f64>> = sector_table(&off, top, whirl)
        .iter()
        .map(|f| sorted_at(&f.table, 0))
        .collect();
    let got = by_diameter.last().unwrap();
    let d = (0..4).fold(0.0f64, |s, k| {
        let l: Vec<f64> = lists[k].iter().flat_map(|&f| vec![f; copies(k, whirl)]).collect();
        s.max(worst(&l, &got[k]))
    });
    let id = if whirl {
        "N2 without the Coriolis term"
    } else {
        "N1 without spin softening"
    };
    rec.at_least(id, d, 1e-5);
    rec.say(&format!("table {t} done after {:.0} s", clock.elapsed().as_secs_f64()));
}

#[test]
fn bladed_hub_campbell_sector_against_full_rotor() {
    let speeds = [0.0, rpm(2000.0), rpm(4000.0)];
    let mut rec = Record::new();
    run(&mut rec, [6, 1, 4], [1, 6, 8], &speeds, false, false);
    run(&mut rec, [6, 1, 4], [1, 6, 8], &speeds, true, false);
    rec.finish("fast");
}

/// The 9 speeds of the heavy records, 0 to 4000 rpm in steps of 500 rpm.
fn heavy_speeds() -> Vec<f64> {
    (0..=8).map(|j| rpm(500.0 * j as f64)).collect()
}

#[test]
#[ignore = "heavy record of ADR 1504, table A on the coarse mesh of F-406; the fast test runs the same path"]
fn bladed_hub_campbell_heavy() {
    let mut rec = Record::new();
    run(&mut rec, [12, 2, 8], [2, 12, 16], &heavy_speeds(), false, true);
    rec.finish("heavy_a");
}

#[test]
#[ignore = "heavy record of ADR 1504, table B (Coriolis) on the coarse mesh of F-406; the fast test runs the same path"]
fn bladed_hub_whirl_campbell_heavy() {
    let mut rec = Record::new();
    run(&mut rec, [12, 2, 8], [2, 12, 16], &heavy_speeds(), true, true);
    rec.finish("heavy_b");
}

/// R2 as first registered, which takes F-406's printed cut-off for `f_c` itself (ADR 1504 amendment 1).
#[test]
#[ignore = "ADR 1504 R2 known miss: 1.2692e-3 Hz against <= 1e-6 (the recorded cut-off is f_c (1 - 1e-6), not f_c)"]
fn f406_cut_off_reference_known_miss() {
    let (sector, _, _) = bladed_sector([12, 2, 8], [2, 12, 16]);
    let at_rest = |&k: &usize| {
        modal_analysis_harmonic(&sector, &[], k, &modal_options(MODES))
            .unwrap()
            .frequencies
    };
    let rest: Vec<Vec<f64>> = DIAMETERS.iter().map(at_rest).collect();
    let mut rec = Record::new();
    rec.at_most("R2 as first registered, Hz", f406_difference(&rest, 1.0), 1e-6);
    rec.finish("r2_first");
}

/// P1: the page names the test, the tables, the crossings and the limits.
#[test]
fn doc_page_states_scope() {
    let page = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../docs/structural-solver.md");
    let text = std::fs::read_to_string(page).unwrap();
    let from = text
        .find("## Bladed hub at speed (F-972, ADR 1504)")
        .expect("the section");
    let part = &text[from..];
    let part = &part[..part[3..].find("\n## ").map_or(part.len(), |i| i + 3)];
    for word in [
        "si_fan_rotor_speed_f972.rs",
        "Table A",
        "Table B",
        "Coriolis",
        "nodal diameter",
        "not validated",
        "mesh convergence",
    ] {
        assert!(part.contains(word), "the section lacks {word:?}");
    }
}
