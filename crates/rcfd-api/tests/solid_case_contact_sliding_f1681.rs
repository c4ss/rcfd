//! F-1681 (ADR 1765 amendment 2): with `sliding = "small"` a contact without friction has one answer, whatever the way to it.
//! Two blocks on each other, slid along the joint, with straight outlines or with outlines moved outwards by up to a part of
//! a cell, differently in each block. U1: an even pressure stays even; U2: one load step, ten, and a pin at the other end;
//! U3: a slightly larger load; U4: with `"finite"` the report names the points that slid off; U5: a long way is told;
//! U6: with `"small"` too the points beside the other surface are told; U7: a checkpoint of the form before goes on.

use rcfd_api::cancel::{self, Token};
use rcfd_api::solid_case::{run_solid_case_any, watching, with_checkpoint, CaseRun, Checkpoint, SolidRun, SolveLine};
use rcfd_fem::builders::tet_box;
use std::cell::Cell;
use std::fmt::Write as _;
use std::path::{Path, PathBuf};

/// The blocks along x, y and z, m, and the cells of the lower and of the upper one.
const SIZE: [f64; 3] = [0.018, 0.012, 0.012];
const CELLS: [[usize; 3]; 2] = [[8, 5, 4], [7, 5, 4]];
const SAME_CELLS: [[usize; 3]; 2] = [[6, 4, 4], [6, 4, 4]];

/// The limits over the largest pressure: two ways to one state and the even pressure; another pin and a load larger by 1 %.
const SAME: f64 = 1e-3;
const NEAR: f64 = 0.03;

struct Checks(Vec<String>);

impl Checks {
    fn holds(&mut self, name: &str, ok: bool, detail: &str) {
        println!("{name}: {detail} {}", if ok { "met" } else { "MISSED" });
        if !ok {
            self.0.push(format!("{name}: {detail}"));
        }
    }
    fn at_most(&mut self, name: &str, value: f64, limit: f64) {
        self.holds(name, value <= limit, &format!("{value:.3e} (limit <= {limit:e})"));
    }
    fn finish(self) {
        assert!(self.0.is_empty(), "missed: {:?}", self.0);
    }
}

/// A pair of blocks.
#[derive(Clone, Copy)]
struct Pair {
    cells: [[usize; 3]; 2],
    /// By how much of a cell the outlines go outwards at most, and the pattern.
    jag: f64,
    pattern: usize,
    /// How far the upper block is slid along x, m, and whether its pin is at the end x = 0 or at the other.
    slid: f64,
    far_pin: bool,
    /// The pressure on the upper face, Pa, and the part of the length that it covers from x = 0.
    pressure: f64,
    part: f64,
    poisson: f64,
}

/// An eccentric load on blocks whose meshes do not match.
const UNEVEN: Pair = Pair {
    cells: CELLS,
    jag: 0.0,
    pattern: 0,
    slid: 0.0,
    far_pin: false,
    pressure: 8e7,
    part: 0.5,
    poisson: 0.33,
};
/// An even one on two equal blocks.
const EVEN: Pair = Pair {
    cells: SAME_CELLS,
    pressure: 5e7,
    part: 1.0,
    poisson: 0.0,
    ..UNEVEN
};

fn scratch(name: &str) -> PathBuf {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join("f1681s").join(name);
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

/// Block `k` of `pair` as Gmsh 2.2 text, of linear tetrahedra.
fn block(pair: &Pair, k: usize) -> String {
    let cells = pair.cells[k];
    let mesh = tet_box([0.0, 0.0, [-SIZE[2], 0.0][k]], SIZE, cells).unwrap();
    let place = |n: usize| {
        let mut x = mesh.nodes()[n];
        let at: [usize; 2] = std::array::from_fn(|a| (x[a] / SIZE[a] * cells[a] as f64).round() as usize);
        for a in 0..2 {
            let outwards = match at[a] {
                0 => -1.0,
                c if c == cells[a] => 1.0,
                _ => continue,
            };
            let share = (7 * at[1 - a] + 5 * at[a] + 3 * a + 4 * k + 9 * pair.pattern) % 11;
            x[a] += outwards * pair.jag * share as f64 / 10.0 * SIZE[a] / cells[a] as f64;
        }
        x
    };
    let mut rows: Vec<(usize, usize, Vec<usize>)> = Vec::new();
    for (tag, name) in [(1, "zmin"), (2, "zmax")] {
        for &f in mesh.surface_set(name).unwrap() {
            let nodes = mesh.face_nodes(f).to_vec();
            let middle = nodes.iter().map(|&n| mesh.nodes()[n][0]).sum::<f64>() / nodes.len() as f64;
            let loaded = tag == 2 && k == 1 && middle < pair.part * SIZE[0];
            rows.push((2, if loaded { 3 } else { tag }, nodes));
        }
    }
    let names: Vec<_> = [(1, "zmin"), (2, "zmax"), (3, "load")]
        .into_iter()
        .filter(|(tag, _)| rows.iter().any(|r| r.1 == *tag))
        .collect();
    let mut s = String::from("$MeshFormat\n2.2 0 8\n$EndMeshFormat\n$PhysicalNames\n");
    writeln!(s, "{}", names.len() + 1).unwrap();
    for (tag, name) in names {
        writeln!(s, "2 {tag} \"{name}\"").unwrap();
    }
    rows.extend((0..mesh.n_elements()).map(|e| (4, 7, mesh.element_nodes(e).to_vec())));
    writeln!(s, "3 7 \"solid\"\n$EndPhysicalNames\n$Nodes\n{}", mesh.nodes().len()).unwrap();
    for n in 0..mesh.nodes().len() {
        let [x, y, z] = place(n);
        writeln!(s, "{} {x:?} {y:?} {z:?}", n + 1).unwrap();
    }
    writeln!(s, "$EndNodes\n$Elements\n{}", rows.len()).unwrap();
    for (e, (kind, tag, nodes)) in rows.iter().enumerate() {
        let ids: Vec<String> = nodes.iter().map(|n| (n + 1).to_string()).collect();
        writeln!(s, "{} {kind} 2 {tag} {tag} {}", e + 1, ids.join(" ")).unwrap();
    }
    s + "$EndElements\n"
}

/// The case file; `solver` are the rows of `[contact_solver]`.
fn case(pair: &Pair, solver: &str) -> String {
    let mut s = String::from("[output]\nvtu = \"pair.vtu\"\nreport = \"pair.json\"\n\n");
    for name in ["lower", "upper"] {
        write!(s, "[bodies.{name}]\nfile = \"{name}.msh\"\nquadratic = false\n\n").unwrap();
    }
    let beyond = pair.jag * SIZE[0] / 5.0 + 1e-4;
    let pin = match pair.far_pin {
        true => [SIZE[0] - 1e-4, SIZE[0] + beyond],
        false => [-beyond, 1e-4],
    };
    for (name, x, y) in [("pin", pin, [-0.01, 0.03]), ("side", [-0.01, 0.03], [-0.01, 1e-4])] {
        let z = [SIZE[2] - 1e-4, SIZE[2] + 1e-4];
        write!(
            s,
            "[node_sets.{name}]\nbox_min = [{:?}, {:?}, {:?}]\nbox_max = [{:?}, {:?}, {:?}]\n\n",
            x[0], y[0], z[0], x[1], y[1], z[1]
        )
        .unwrap();
    }
    write!(
        s,
        "[materials.metal]\nelement_set = \"all\"\nyoungs_modulus = 7.0e10\npoisson_ratio = {:?}\n\n\
         [constraints.foot]\nset = \"lower.zmin\"\ncomponents = [\"x\", \"y\", \"z\"]\n\n\
         [constraints.pin]\nset = \"pin\"\ncomponents = [\"x\"]\nvalue = {:?}\n\n\
         [constraints.side]\nset = \"side\"\ncomponents = [\"y\"]\n\n\
         [contacts.joint]\nsurfaces = [\"upper.zmin\", \"lower.zmax\"]\ninterference = 1.0e-7\n\n\
         [contact_solver]\n{solver}\n\n\
         [loads.press]\nkind = \"pressure\"\nset = \"upper.load\"\npressure = {:?}\n",
        pair.poisson, pair.slid, pair.pressure
    )
    .unwrap();
    s
}

fn run(name: &str, pair: &Pair, solver: &str) -> SolidRun {
    let dir = scratch(name);
    for (k, body) in ["lower", "upper"].iter().enumerate() {
        std::fs::write(dir.join(format!("{body}.msh")), block(pair, k)).unwrap();
    }
    let file = dir.join("case.toml");
    std::fs::write(&file, case(pair, solver)).unwrap();
    match run_solid_case_any(&file, None) {
        Ok(CaseRun::Solid(r)) => *r,
        Ok(_) => panic!("{name}: not a plain run"),
        Err(d) => panic!("{name}: {d:?}"),
    }
}

/// The numbers of a field of the file that a run wrote.
fn field(r: &SolidRun, name: &str) -> Vec<f64> {
    let vtu = |p: &&PathBuf| p.extension().is_some_and(|e| e == "vtu");
    let text = std::fs::read_to_string(r.written.iter().find(vtu).unwrap()).unwrap();
    let from = text.split_once(&format!("Name=\"{name}\"")).unwrap().1;
    let numbers = from.split_once('>').unwrap().1.split_once('<').unwrap().0;
    numbers.split_whitespace().map(|v| v.parse().unwrap()).collect()
}

fn largest(a: &[f64]) -> f64 {
    a.iter().fold(0.0, |m, x| m.max(x.abs()))
}

/// The largest difference of the contact pressures of two runs over the largest pressure, and the points closed in one only.
fn apart(a: &SolidRun, b: &SolidRun) -> (f64, usize) {
    let [p, q] = [a, b].map(|r| field(r, "contact_pressure"));
    let off: Vec<f64> = p.iter().zip(&q).map(|(x, y)| x - y).collect();
    let other = p.iter().zip(&q).filter(|(x, y)| (**x > 0.0) != (**y > 0.0)).count();
    (largest(&off) / largest(&q), other)
}

fn warned(r: &SolidRun) -> String {
    r.report["warnings"].to_string()
}

const SMALL: &str = "sliding = \"small\"\n";
const SMALL_TEN: &str = "sliding = \"small\"\nsteps = 10\n";

/// Outlines that match, that miss each other by a little and by up to a cell, at three places of the upper block.
fn pairs() -> Vec<(String, Pair)> {
    let mut out = Vec::new();
    for (jag, pattern) in [(0.0, 0), (0.03, 0), (0.03, 1), (0.3, 2), (1.0, 3)] {
        for slid in [0.0, -3.5e-5, -1e-4] {
            let name = format!("jag {jag} pattern {pattern} slid {slid:e}");
            out.push((
                name,
                Pair {
                    jag,
                    pattern,
                    slid,
                    ..UNEVEN
                },
            ));
        }
    }
    out
}

#[test]
fn u1_an_even_pressure_stays_even() {
    let mut c = Checks(Vec::new());
    for slid in [0.0, 5e-5, 1e-4, 7e-4] {
        for (steps, solver) in [(1, SMALL), (10, SMALL_TEN)] {
            let r = run(&format!("u1-{slid:e}-{steps}"), &Pair { slid, ..EVEN }, solver);
            let nodes = (SAME_CELLS[1][0] + 1) * (SAME_CELLS[1][1] + 1);
            let closed: Vec<f64> = field(&r, "contact_pressure").into_iter().filter(|p| *p > 0.0).collect();
            let off = closed
                .iter()
                .map(|p| (p / EVEN.pressure - 1.0).abs())
                .fold(0.0, f64::max);
            let name = format!("U1 slid {slid:e}, {steps} steps");
            c.holds(
                &name,
                closed.len() == nodes,
                &format!("{} of {nodes} closed", closed.len()),
            );
            c.at_most(&name, off, SAME);
        }
    }
    c.finish();
}

#[test]
fn u2_one_answer_whatever_the_way() {
    let mut c = Checks(Vec::new());
    for (k, (name, pair)) in pairs().iter().enumerate() {
        let one = run(&format!("u2-{k}-one"), pair, SMALL);
        let (off, points) = apart(&run(&format!("u2-{k}-ten"), pair, SMALL_TEN), &one);
        c.holds(
            &format!("U2 {name}, ten steps"),
            points == 0,
            &format!("{points} points closed in one only"),
        );
        c.at_most(&format!("U2 {name}, ten steps"), off, SAME);
        let far = Pair { far_pin: true, ..*pair };
        let (off, _) = apart(&run(&format!("u2-{k}-far"), &far, SMALL), &one);
        c.at_most(&format!("U2 {name}, the other pin"), off, NEAR);
    }
    c.finish();
}

#[test]
fn u3_a_little_more_load_changes_little() {
    let mut c = Checks(Vec::new());
    for (k, (name, pair)) in pairs().iter().enumerate() {
        let one = run(&format!("u3-{k}-one"), pair, SMALL);
        let more = Pair {
            pressure: 1.01 * pair.pressure,
            ..*pair
        };
        let (off, _) = apart(&run(&format!("u3-{k}-more"), &more, SMALL), &one);
        c.at_most(&format!("U3 {name}"), off, NEAR);
    }
    c.finish();
}

#[test]
fn u4_the_report_names_points_that_slid_off() {
    let mut c = Checks(Vec::new());
    let mut differ = 0;
    for (k, (name, pair)) in pairs().iter().enumerate() {
        let one = run(&format!("u4-{k}-one"), pair, "");
        let ten = run(&format!("u4-{k}-ten"), pair, "steps = 10\n");
        let (off, _) = apart(&one, &ten);
        let told = [&one, &ten].iter().any(|r| warned(r).contains("sliding"));
        println!("U4 {name}: one step against ten {off:.1e}, told {told}");
        if off > NEAR {
            differ += 1;
            c.holds(&format!("U4 {name}"), told, "told in one of the two reports");
        }
    }
    c.holds("U4 cases with two answers", differ > 0, &format!("{differ}"));
    c.finish();
}

#[test]
fn u5_a_long_way_is_told() {
    let mut c = Checks(Vec::new());
    for (slid, long) in [(1e-4, false), (1.5e-3, true)] {
        let r = run(&format!("u5-{slid:e}"), &Pair { slid, ..EVEN }, SMALL);
        let length = r.report["contacts"]["joint"]["slid"]["length"]
            .as_f64()
            .unwrap_or(f64::NAN);
        c.at_most(&format!("U5 the way of {slid:e} m"), (length / slid - 1.0).abs(), 0.02);
        c.holds(
            "U5 the warning",
            warned(&r).contains("too far for") == long,
            &warned(&r),
        );
    }
    c.finish();
}

#[test]
fn u6_points_beside_the_other_surface_are_told() {
    let mut c = Checks(Vec::new());
    for (jag, beside) in [(0.0, false), (0.03, true)] {
        let r = run(
            &format!("u6-{jag}"),
            &Pair {
                jag,
                pattern: 1,
                ..UNEVEN
            },
            SMALL,
        );
        let said = warned(&r);
        c.holds(
            &format!("U6 mismatch {jag}"),
            said.contains("beside the other surface") == beside,
            &said,
        );
    }
    c.finish();
}

/// The checksum of a checkpoint.
fn fnv64(bytes: &[u8]) -> u64 {
    let step = |h: u64, b: &u8| (h ^ u64::from(*b)).wrapping_mul(0x0100_0000_01b3);
    bytes.iter().fold(0xcbf2_9ce4_8422_2325, step)
}

/// A checkpoint of one frictionless solve in the form before `sliding`: without what form 4 has at its end, which is the
/// number of solves, for each the held faces of its Newton solves and the step lengths of the one that was not at its end.
fn in_form_3(new: &[u8], newton_solves: usize) -> Vec<u8> {
    let body = &new[32..new.len() - 8];
    let end = &body[body.len() - (24 + newton_solves)..];
    let mut none = [1u64, newton_solves as u64].map(u64::to_le_bytes).concat();
    none.extend(vec![0; newton_solves + 8]);
    assert_eq!(end, none, "no faces held, no step lengths");
    let body = &body[..body.len() - end.len()];
    let size = (body.len() as u64).to_le_bytes();
    let sum = fnv64(body).to_le_bytes();
    [b"rcfd solid checkpoint 3\n".as_slice(), &size, body, &sum].concat()
}

#[test]
fn u7_a_checkpoint_of_the_form_before_goes_on() {
    let mut c = Checks(Vec::new());
    let whole = run("u7-whole", &UNEVEN, "steps = 4\n");
    let dir = scratch("u7");
    for (k, body) in ["lower", "upper"].iter().enumerate() {
        std::fs::write(dir.join(format!("{body}.msh")), block(&UNEVEN, k)).unwrap();
    }
    let file = dir.join("case.toml");
    std::fs::write(&file, case(&UNEVEN, "steps = 4\n")).unwrap();
    let state = dir.join("state");
    // stopped in the first solve of the third load step
    let per_step = &whole.report["contact_steps"];
    let solves: u64 = (0..2).map(|k| per_step[k]["solves"].as_u64().unwrap()).sum();
    let token = Token::new();
    let own = token.clone();
    let seen = Cell::new(0);
    let say = move |l: &SolveLine| {
        if l.value.get("iteration").is_some() && l.text.contains("load step 3 of 4") {
            seen.set(seen.get() + 1);
            if seen.get() == 2 {
                own.cancel();
            }
        }
    };
    let keep = Checkpoint {
        file: Some(state.clone()),
        every: Some(1),
        from: None,
    };
    let stopped = cancel::run(&token, || {
        watching(say, || with_checkpoint(&keep, || run_solid_case_any(&file, None)))
    });
    c.holds("U7 stopped", stopped.is_none(), "in the third load step");
    let old = in_form_3(&std::fs::read(&state).unwrap(), solves as usize);
    std::fs::write(&state, old).unwrap();
    let go_on = Checkpoint {
        from: Some(state),
        ..Checkpoint::default()
    };
    match with_checkpoint(&go_on, || run_solid_case_any(&file, None)) {
        Ok(Ok(CaseRun::Solid(r))) => {
            c.at_most("U7 the pressures of a run without a stop", apart(&r, &whole).0, 1e-10);
        }
        Ok(Ok(_)) => panic!("not a plain run"),
        Ok(Err(d)) | Err(d) => c.holds("U7 it goes on", false, &format!("{d:?}")),
    }
    std::fs::write(&file, case(&UNEVEN, "steps = 4\nsliding = \"small\"\n")).unwrap();
    let refused = match with_checkpoint(&go_on, || run_solid_case_any(&file, None)) {
        Ok(Ok(_)) => String::new(),
        Ok(Err(d)) | Err(d) => format!("{d:?}"),
    };
    c.holds("U7 refused with the option", refused.contains("sliding"), &refused);
    c.finish();
}
