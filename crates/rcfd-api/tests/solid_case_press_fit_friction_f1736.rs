//! F-1736 (ADR 1792, amendment 1): `drawn_distance = "ignore"` with friction and with ten-node cells, on two thick rings with
//! a closed form. A push along the axis holds below `friction` times the pressing force and does not above it.

mod ring_fit;

use rcfd_api::solid_case::{run_solid_case_any, CaseRun, SolidRun};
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
    /// Both its ends stay.
    Held,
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
    quadratic: bool,
    irregular: bool,
    way: Way,
}

impl Rings {
    fn text(&self, dir: &Path) -> String {
        let l = self.level;
        let ring = |side, round| {
            let cells = Cells::new([2 * l, round, 2 * l], ElementKind::Tet4).irregular(self.irregular);
            ring_fit::ring(&FIT, side, [0.0, HEIGHT], &cells)
        };
        let mesh = ring_fit::both(&ring(Side::Inner, 6 * l), &ring(Side::Outer, self.round));
        std::fs::write(dir.join("fit.msh"), ring_fit::msh(&mesh)).unwrap();
        let mut s = format!(
            "[mesh]\nsource = \"file\"\nfile = \"fit.msh\"\nquadratic = {}\n\n[contacts.fit]\nsurfaces = [\"inner_fit\", \
             \"outer_fit\"]\ninterference = {:?}\n",
            self.quadratic, FIT.interference
        );
        if self.ignore {
            s += "drawn_distance = \"ignore\"\n";
        }
        let stages = match self.way {
            Way::Held => "",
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
        let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join("f1736b").join(name);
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

/// Runs three pairs of meshes: cells that match, without and with the key, and cells that do not, with it.
fn each(
    test: &str,
    (level, irregular): (usize, bool),
    way: impl Fn() -> Way,
    mut look: impl FnMut(&str, Result<Box<SolidRun>, String>),
) {
    for (round, ignore) in [(6 * level, false), (6 * level, true), (5 * level, true)] {
        let rings = Rings {
            level,
            round,
            ignore,
            quadratic: false,
            irregular,
            way: way(),
        };
        let name = format!(
            "{test} {} against {round} {} cells, key {ignore}",
            6 * level,
            if irregular { "irregular" } else { "regular" }
        );
        look(
            &name,
            rings.run(&format!("{test}_{level}_{irregular}_{round}_{ignore}")),
        );
    }
}

/// The force along the axis on the inner ring: by friction, and by the pressure on faces that lean.
fn along(said: &Value) -> [f64; 2] {
    ["friction_force", "force"].map(|k| -number(&said[k][2]))
}

/// `friction` times the closed form over the quarter of the round surface, N.
fn bears() -> f64 {
    MU * FIT.pressure(0.0) * std::f64::consts::FRAC_PI_2 * FIT.radii[1] * HEIGHT
}

#[test]
fn f1_a_push_below_the_friction_holds() {
    let mut c = Checks(Vec::new());
    let push = 0.9 * bears();
    each(
        "F1",
        (2, false),
        || Way::Push(push),
        |name, r| {
            let Ok(r) = r else {
                return c.holds(name, false, &format!("{:?}", r.err()));
            };
            let said = &r.report["contacts"]["fit"];
            println!("{name}: {said}");
            let force: f64 = along(said).iter().sum();
            c.at_most(
                &format!("{name}: force against the push"),
                (force / push - 1.0).abs(),
                1e-6,
            );
            c.at_most(&format!("{name}: largest slip, m"), number(&said["largest_slip"]), 1e-5);
            let share = number(&said["friction_share"]);
            c.holds(&format!("{name}: friction share"), share < 1.0, &format!("{share:.4}"));
        },
    );
    c.finish();
}

#[test]
fn f2_a_push_above_the_friction_does_not_hold() {
    let mut c = Checks(Vec::new());
    each(
        "F2",
        (2, false),
        || Way::Push(1.1 * bears()),
        |name, r| match r {
            Ok(r) => c.holds(name, false, &format!("solved: {}", r.report["contacts"]["fit"])),
            Err(e) => c.holds(name, e.contains("friction"), &e),
        },
    );
    c.finish();
}

#[test]
fn f3_a_ring_that_slides_bears_the_friction() {
    let mut c = Checks(Vec::new());
    for cells in [(2, false), (2, true)] {
        each(
            "F3",
            cells,
            || Way::Move(5e-5),
            |name, r| {
                let Ok(r) = r else {
                    return c.holds(name, false, &format!("{:?}", r.err()));
                };
                let said = &r.report["contacts"]["fit"];
                let [friction, leaning] = along(said).map(|f| f / bears());
                let off = friction + leaning - 1.0;
                println!("{name}: off by {off:.3e}, of it by faces that lean {leaning:.3e}");
                // on irregular faces it is a record without a limit: flat faces lean along the axis there (F-1744)
                if !cells.1 {
                    c.at_most(&format!("{name}: force over the closed form"), off.abs(), 0.05);
                }
                let sliding = number(&said["sliding_share"]);
                c.at_most(&format!("{name}: sliding share"), (sliding - 1.0).abs(), 1e-2);
            },
        );
    }
    c.finish();
}

#[test]
fn q1_ten_node_cells() {
    let mut c = Checks(Vec::new());
    let mut before = f64::INFINITY;
    for (level, limit) in [(1, 0.1), (2, 0.03)] {
        let rings = Rings {
            level,
            round: 5 * level,
            ignore: true,
            quadratic: true,
            irregular: true,
            way: Way::Held,
        };
        let r = rings.run(&format!("q1_{level}")).unwrap();
        let said = &r.report["contacts"]["fit"];
        println!("Q1 {said}");
        let off = number(&said["mean_pressure"]) / FIT.pressure(0.0) - 1.0;
        c.at_most(
            &format!("Q1 {} against {} cells, off by {off:.3e}", 6 * level, 5 * level),
            off.abs(),
            limit,
        );
        c.holds(
            "Q1 it comes nearer",
            off.abs() < before,
            &format!("{off:.3e} after {before:.3e}"),
        );
        before = off.abs();
    }
    c.finish();
}
