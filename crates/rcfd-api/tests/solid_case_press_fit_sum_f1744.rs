//! F-1744 (ADR 1800, amendment 3), N4: what the bore widens and what the ring narrows add up to the interference at every height
//! of a press fit, its edges included. Both rings are held at their low end only.

mod ring_fit;

use rcfd_api::solid_case::{run_solid_case_any, CaseRun, SolidOutcome, SolidRun};
use rcfd_fem::ElementKind;
use ring_fit::{Cells, Side, FIT, HEIGHT};
use std::path::Path;

/// Cells along the axis.
const HIGH: usize = 4;

struct Case {
    name: &'static str,
    /// The cells round the quarter of the inner and the outer ring.
    round: [usize; 2],
    yields: bool,
    friction: f64,
    /// `sliding = "finite"`, which takes the normals of the single faces.
    faces: bool,
}

impl Case {
    fn interference(&self) -> f64 {
        if self.yields {
            2e-4
        } else {
            FIT.interference
        }
    }

    fn text(&self) -> String {
        let (sliding, distance) = match self.faces {
            true => ("finite", ""),
            false => ("small", "drawn_distance = \"ignore\"\n"),
        };
        let mut s = format!(
            "[mesh]\nsource = \"file\"\nfile = \"fit.msh\"\nquadratic = false\n\n[contacts.fit]\nsurfaces = [\"inner_fit\", \
             \"outer_fit\"]\ninterference = {:?}\n{distance}",
            self.interference()
        );
        if self.friction > 0.0 {
            s += &format!("friction = {:?}\n", self.friction);
        }
        s += &format!("\n[contact_solver]\nsliding = \"{sliding}\"\nsteps = 5\n\n");
        for (ring, m) in [("inner", FIT.inner), ("outer", FIT.outer)] {
            s += &format!(
                "[materials.{ring}]\nelement_set = \"{ring}\"\nyoungs_modulus = {:?}\npoisson_ratio = {:?}\n",
                m.youngs_modulus, m.poisson_ratio
            );
            if self.yields && ring == "outer" {
                s += "yield_strength = 2e8\n";
            }
            s += "\n";
        }
        if self.yields {
            s += "[yielding.materials.outer]\nhardening = \"1 GPa\"\nhardening_rule = \"kinematic\"\n\n";
        }
        for (i, (set, k)) in ring_fit::held().into_iter().enumerate() {
            if !set.ends_with(".high") {
                let (set, k) = (set.replace('.', "_"), ["x", "y", "z"][k]);
                s += &format!("[constraints.c{i}]\nset = \"{set}\"\ncomponents = [\"{k}\"]\n\n");
            }
        }
        s
    }

    fn run(&self) -> Box<SolidRun> {
        let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join("f1744n4").join(self.name);
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let ring = |side, round| {
            let cells = Cells::new([4, round, HIGH], ElementKind::Tet4).irregular(true);
            ring_fit::ring(&FIT, side, [0.0, HEIGHT], &cells)
        };
        let mesh = ring_fit::both(&ring(Side::Inner, self.round[0]), &ring(Side::Outer, self.round[1]));
        std::fs::write(dir.join("fit.msh"), ring_fit::msh(&mesh)).unwrap();
        let file = dir.join("case.toml");
        std::fs::write(&file, self.text()).unwrap();
        match run_solid_case_any(&file, None) {
            Ok(CaseRun::Solid(r)) => r,
            Ok(_) => panic!("{}: not a plain run", self.name),
            Err(d) => panic!("{}: {d:?}", self.name),
        }
    }
}

/// The mean radial displacement of the fit of `ring` at each row of nodes along the axis.
fn moved(r: &SolidRun, ring: &str) -> Vec<f64> {
    let SolidOutcome::Static { result, .. } = &r.outcome else {
        panic!("not static")
    };
    let mesh = r.setup.model.mesh();
    let mut rows = vec![(0.0, 0.0); HIGH + 1];
    for n in mesh.surface_set_nodes(&format!("{ring}_fit")).unwrap() {
        let x = mesh.nodes()[n];
        let row = &mut rows[(x[2] / HEIGHT * HIGH as f64).round() as usize];
        row.0 += ring_fit::radial(&x, &result.displacement(n));
        row.1 += 1.0;
    }
    rows.iter().map(|(sum, n)| sum / n).collect()
}

#[test]
fn n4_both_sides_add_up_to_the_interference_at_every_height() {
    let case = |name, round, yields, friction, faces| Case {
        name,
        round,
        yields,
        friction,
        faces,
    };
    let cases = [
        case("alike", [12, 12], false, 0.0, false),
        case("alike_faces", [12, 12], false, 0.0, true),
        case("unlike", [12, 10], false, 0.0, false),
        case("unlike_friction", [12, 10], false, 0.2, false),
        case("unlike_yields", [12, 10], true, 0.0, false),
        case("unlike_yields_friction", [12, 10], true, 0.2, false),
    ];
    let mut missed = Vec::new();
    for c in cases {
        let r = c.run();
        let (inner, outer) = (moved(&r, "inner"), moved(&r, "outer"));
        if c.yields {
            let share = &r.report["yielding"]["materials"]["outer"]["yielded_share"];
            println!("N4 {}: yielded share {share}", c.name);
            assert!(share.as_f64().unwrap() > 0.01, "N4 {}: it does not yield", c.name);
        }
        for (k, (i, o)) in inner.iter().zip(&outer).enumerate() {
            let off = ((o - i) / c.interference() - 1.0).abs();
            println!(
                "N4 {}, height {k} of {HIGH}: bore {o:.4e}, ring {i:.4e}, sum off by {off:.2e} (limit <= 2e-2)",
                c.name
            );
            if off.is_nan() || off > 0.02 {
                missed.push(format!("{} at {k}: {off:.2e}", c.name));
            }
        }
    }
    assert!(missed.is_empty(), "missed: {missed:?}");
}
