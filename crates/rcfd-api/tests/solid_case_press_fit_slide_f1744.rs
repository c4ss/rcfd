//! F-1744 (ADR 1800): friction on a round surface of irregular flat faces, on two thick rings with a closed form. The normals of
//! the surface come from its nodes, not from single faces, so that a ring neither rides up on faces that lean nor holds by
//! them.

mod ring_fit;

use rcfd_api::solid_case::{run_solid_case_any, CaseRun, SolidRun};
use rcfd_fem::contact::{ContactOptions, ContactPair, ContactSet, Target};
use rcfd_fem::ElementKind;
use ring_fit::{Cells, Side, FIT, HEIGHT};
use serde_json::Value;
use std::path::{Path, PathBuf};

const MU: f64 = 0.2;

struct Checks(Vec<String>);

impl Checks {
    fn holds(&mut self, name: &str, ok: bool, detail: &str) {
        println!("{name}: {detail} {}", if ok { "met" } else { "MISSED" });
        if !ok {
            self.0.push(format!("{name}: {detail}"));
        }
    }
    fn at_most(&mut self, name: &str, value: f64, limit: f64) {
        self.holds(name, value <= limit, &format!("{value:.3e} (limit <= {limit:.0e})"));
    }
    fn finish(self) {
        assert!(self.0.is_empty(), "missed: {:#?}", self.0);
    }
}

/// What acts on the inner ring along the axis.
enum Way {
    /// A force on its lower end, N, with the ends free.
    Push(f64),
    /// Both ends moved, m.
    Move(f64),
}

/// The cells of the inner ring are 6 `level` round the quarter, those of the outer one `round`.
struct Rings {
    level: usize,
    round: usize,
    ignore: bool,
    way: Way,
}

impl Rings {
    fn text(&self, dir: &Path) -> String {
        let l = self.level;
        let ring = |side, round| {
            let cells = Cells::new([2 * l, round, 2 * l], ElementKind::Tet4).irregular(true);
            ring_fit::ring(&FIT, side, [0.0, HEIGHT], &cells)
        };
        let mesh = ring_fit::both(&ring(Side::Inner, 6 * l), &ring(Side::Outer, self.round));
        std::fs::write(dir.join("fit.msh"), ring_fit::msh(&mesh)).unwrap();
        let mut s = format!(
            "[mesh]\nsource = \"file\"\nfile = \"fit.msh\"\nquadratic = false\n\n[contacts.fit]\nsurfaces = [\"inner_fit\", \
             \"outer_fit\"]\ninterference = {:?}\n",
            FIT.interference
        );
        if self.ignore {
            s += "drawn_distance = \"ignore\"\n";
        }
        let stages = match self.way {
            Way::Push(_) => "stages = [[], [\"push\"]]\nsteps = 10\n",
            Way::Move(_) => "stages = [[], [\"low\", \"high\"]]\nsteps = 10\n",
        };
        if !stages.is_empty() {
            s += &format!("friction = {MU:?}\n");
        }
        s += &format!("\n[contact_solver]\nsliding = \"small\"\n{stages}\n");
        for (ring, m) in [("inner", FIT.inner), ("outer", FIT.outer)] {
            s += &format!(
                "[materials.{ring}]\nelement_set = \"{ring}\"\nyoungs_modulus = {:?}\npoisson_ratio = {:?}\n\n",
                m.youngs_modulus, m.poisson_ratio
            );
        }
        for (i, (set, k)) in ring_fit::held().into_iter().enumerate() {
            let (set, k) = (set.replace('.', "_"), ["x", "y", "z"][k]);
            let (name, value) = match (&self.way, set.as_str()) {
                (Way::Push(_), "inner_low" | "inner_high") => continue,
                (Way::Move(d), "inner_low") => ("low".to_string(), format!("value = {d:?}\n")),
                (Way::Move(d), "inner_high") => ("high".to_string(), format!("value = {d:?}\n")),
                _ => (format!("c{i}"), String::new()),
            };
            s += &format!("[constraints.{name}]\nset = \"{set}\"\ncomponents = [\"{k}\"]\n{value}\n");
        }
        if let Way::Push(force) = self.way {
            s += &format!(
                "[loads.push]\nkind = \"surface_force\"\nset = \"inner_low\"\nforce = [0.0, 0.0, {force:?}]\n"
            );
        }
        s
    }

    fn run(&self, name: &str) -> Result<Box<SolidRun>, String> {
        let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join("f1744").join(name);
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let file: PathBuf = dir.join("case.toml");
        std::fs::write(&file, self.text(&dir)).unwrap();
        match run_solid_case_any(&file, None) {
            Ok(CaseRun::Solid(r)) => Ok(r),
            Ok(_) => panic!("{name}: not a plain run"),
            Err(d) => Err(format!("{d:?}")),
        }
    }
}

fn number(v: &Value) -> f64 {
    v.as_f64().unwrap_or(f64::NAN)
}

/// The force along the axis on the inner ring: by friction, and by the pressure on faces that lean.
fn along(said: &Value) -> [f64; 2] {
    ["friction_force", "force"].map(|k| -number(&said[k][2]))
}

/// `friction` times the closed form over the quarter of the round surface, N.
fn bears() -> f64 {
    MU * FIT.pressure(0.0) * std::f64::consts::FRAC_PI_2 * FIT.radii[1] * HEIGHT
}

/// The cells round the quarter of both rings; those that do not match leave out the drawn distance.
const PAIRS: [[usize; 2]; 4] = [[12, 12], [12, 10], [24, 24], [24, 20]];

fn rings([inner, round]: [usize; 2], way: Way) -> Rings {
    Rings {
        level: inner / 6,
        round,
        ignore: inner != round,
        way,
    }
}

#[test]
fn n1_the_normals_do_not_lean() {
    let mut c = Checks(Vec::new());
    let mut before = [f64::INFINITY; 2];
    for (level, limit) in [(2, 1e-3), (4, 1e-4), (8, 1e-5)] {
        for (k, round) in [6 * level, 5 * level].into_iter().enumerate() {
            let ring = |side, round| {
                let cells = Cells::new([1, round, 2 * level], ElementKind::Tet4).irregular(true);
                ring_fit::ring(&FIT, side, [0.0, HEIGHT], &cells)
            };
            let model = ring_fit::model(&FIT, &ring(Side::Inner, 6 * level), &ring(Side::Outer, round), 0.0);
            let mut pair = ContactPair::new("inner.fit", Target::Surface("outer.fit".into()), 1e12);
            pair.ignore_drawn = true;
            let options = ContactOptions::new(1, 1e-8).small_sliding(true);
            let set = ContactSet::new(&model, &[pair], &options).unwrap();
            let nodes = set.evaluate(&vec![0.0; model.dof_map().n_equations()]).unwrap();
            let area: f64 = nodes.iter().map(|p| p.area).sum();
            let lean = nodes.iter().map(|p| p.area * p.normal[2].powi(2)).sum::<f64>();
            let lean = (lean / area).sqrt();
            let name = format!("N1 {} against {round}", 6 * level);
            c.at_most(&format!("{name}: lean along the axis"), lean, limit);
            c.holds(
                &format!("{name}: less with smaller cells"),
                lean < 0.25 * before[k],
                &format!("{lean:.2e} after {:.2e}", before[k]),
            );
            before[k] = lean;
        }
    }
    c.finish();
}

#[test]
fn n2_a_ring_that_slides_bears_the_friction() {
    let mut c = Checks(Vec::new());
    for pair in PAIRS {
        for way in [5e-6, 5e-5] {
            let name = format!("N2 {pair:?} moved by {way:.0e}");
            let r = match rings(pair, Way::Move(way)).run(&format!("move_{}_{way:e}", pair[1])) {
                Ok(r) => r,
                Err(e) => {
                    c.holds(&name, false, &e);
                    continue;
                }
            };
            let said = &r.report["contacts"]["fit"];
            let [friction, leaning] = along(said).map(|f| f / bears());
            let limit = if pair[0] == 12 { 0.05 } else { 0.02 };
            c.at_most(
                &format!("{name}: force over the closed form"),
                (friction + leaning - 1.0).abs(),
                limit,
            );
            c.at_most(&format!("{name}: of it by faces that lean"), leaning.abs(), 0.005);
        }
    }
    c.finish();
}

#[test]
fn n3_a_push_holds_below_the_friction_and_not_above() {
    let mut c = Checks(Vec::new());
    for pair in PAIRS {
        let below = rings(pair, Way::Push(0.9 * bears())).run(&format!("below_{}", pair[1]));
        c.holds(
            &format!("N3 {pair:?}, 0.9"),
            below.is_ok(),
            &format!("{:?}", below.err()),
        );
        match rings(pair, Way::Push(1.1 * bears())).run(&format!("above_{}", pair[1])) {
            Ok(r) => c.holds(
                &format!("N3 {pair:?}, 1.1"),
                false,
                &format!("solved: {}", r.report["contacts"]["fit"]),
            ),
            Err(e) => c.holds(&format!("N3 {pair:?}, 1.1"), e.contains("friction"), &e),
        }
    }
    c.finish();
}
