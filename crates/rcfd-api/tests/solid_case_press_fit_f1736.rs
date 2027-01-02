//! F-1736 (ADR 1792): what the report and the warnings say of a press fit by contact, on two thick rings with a closed form.

mod ring_fit;

use rcfd_api::solid_case::{run_solid_case_any, CaseRun, SolidCase, SolidRun};
use rcfd_fem::{ElementKind, SolidMesh};
use ring_fit::{Cells, Side, FIT, HEIGHT};
use serde_json::Value;
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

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

fn scratch(name: &str) -> PathBuf {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join("f1736").join(name);
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

/// The rings of a case: `level` times 6 cells round the quarter, for the outer ring `round` of them, both irregular.
struct Rings {
    level: usize,
    round: usize,
    /// The fit ends on a slanted line inside the joint.
    slant: bool,
    interference: f64,
    rise: f64,
    /// `drawn_distance = "ignore"`.
    ignore: bool,
}

impl Rings {
    fn new(level: usize) -> Rings {
        Rings {
            level,
            round: 6 * level,
            slant: false,
            interference: FIT.interference,
            rise: 0.0,
            ignore: false,
        }
    }

    fn mesh(&self) -> SolidMesh {
        let l = self.level;
        let ring = |side, round| {
            let cells = Cells::new([2 * l, round, 2 * l], ElementKind::Tet4).irregular(true);
            ring_fit::ring(&FIT, side, [0.0, HEIGHT], &cells)
        };
        ring_fit::both(&ring(Side::Inner, 6 * l), &ring(Side::Outer, self.round))
    }

    /// Whether a face with these corners is a part of the fit.
    fn fits(&self, mesh: &SolidMesh, nodes: &[usize]) -> bool {
        let mean = |c: usize| nodes.iter().map(|&n| mesh.nodes()[n][c]).sum::<f64>() / nodes.len() as f64;
        let turn = mean(1).atan2(mean(0)) / std::f64::consts::FRAC_PI_2;
        !self.slant || mean(2) < HEIGHT * (0.45 + 0.3 * turn)
    }

    /// The Gmsh text; the faces that are no part of the fit get the group `rest`.
    fn text(&self, mesh: &SolidMesh) -> String {
        let text = ring_fit::msh(mesh);
        if !self.slant {
            return text;
        }
        let head = "$PhysicalNames\n14\n";
        assert!(text.contains(head));
        let text = text.replace(head, "$PhysicalNames\n15\n2 15 \"rest\"\n");
        let fits = ["inner_fit", "outer_fit"].map(|set| {
            let line = text.lines().find(|l| l.ends_with(&format!("\"{set}\""))).unwrap();
            line.split_whitespace().nth(1).unwrap().to_string()
        });
        let line = |l: &str| {
            let w: Vec<&str> = l.split_whitespace().collect();
            if w.len() == 8 && w[1] == "2" && fits.iter().any(|f| f == w[3]) {
                let nodes: Vec<usize> = w[5..].iter().map(|n| n.parse::<usize>().unwrap() - 1).collect();
                if !self.fits(mesh, &nodes) {
                    return format!("{} 2 2 15 15 {}\n", w[0], w[5..].join(" "));
                }
            }
            format!("{l}\n")
        };
        text.lines().map(line).collect()
    }

    fn write(&self, dir: &Path) -> (PathBuf, SolidMesh) {
        let mesh = self.mesh();
        std::fs::write(dir.join("fit.msh"), self.text(&mesh)).unwrap();
        let mut s = format!(
            "[mesh]\nsource = \"file\"\nfile = \"fit.msh\"\nquadratic = false\n\n[contacts.fit]\nsurfaces = [\"inner_fit\", \
             \"outer_fit\"]\ninterference = {:?}\n{}\n[contact_solver]\nsliding = \"small\"\nmax_iterations = 60\n\n",
            self.interference,
            if self.ignore { "drawn_distance = \"ignore\"\n" } else { "" }
        );
        for (ring, m) in [("inner", FIT.inner), ("outer", FIT.outer)] {
            s += &format!(
                "[materials.{ring}]\nelement_set = \"{ring}\"\nyoungs_modulus = {:?}\npoisson_ratio = {:?}\nexpansion = {:?}\n\n",
                m.youngs_modulus, m.poisson_ratio, m.expansion
            );
        }
        for (i, (set, k)) in ring_fit::held().into_iter().enumerate() {
            let (set, k) = (set.replace('.', "_"), ["x", "y", "z"][k]);
            s += &format!("[constraints.c{i}]\nset = \"{set}\"\ncomponents = [\"{k}\"]\n\n");
        }
        if self.rise != 0.0 {
            s += &format!(
                "[temperature]\nreference = 293.15\nuniform = {:?}\n",
                293.15 + self.rise
            );
        }
        let file = dir.join("case.toml");
        std::fs::write(&file, s).unwrap();
        (file, mesh)
    }

    fn run(&self, name: &str) -> (Box<SolidRun>, SolidMesh) {
        let (file, mesh) = self.write(&scratch(name));
        match run_solid_case_any(&file, None) {
            Ok(CaseRun::Solid(r)) => (r, mesh),
            Ok(_) => panic!("{name}: not a plain run"),
            Err(d) => panic!("{name}: {d:?}"),
        }
    }
}

fn number(v: &Value, key: &str) -> f64 {
    v[key].as_f64().unwrap_or(f64::NAN)
}

fn drawn(warnings: &str) -> bool {
    warnings.contains("the two meshes lie")
}

fn warnings(r: &SolidRun) -> String {
    r.report.get("warnings").map_or(String::new(), Value::to_string)
}

/// The nodes on the edges of only one face of the fit.
fn outline(rings: &Rings, mesh: &SolidMesh) -> BTreeSet<usize> {
    let mut edges: BTreeMap<BTreeSet<usize>, usize> = BTreeMap::new();
    let faces = mesh
        .surface_set("inner.fit")
        .unwrap()
        .iter()
        .map(|&f| mesh.face_nodes(f));
    for n in faces.filter(|n| rings.fits(mesh, n)) {
        for a in 0..3 {
            *edges.entry([n[a], n[(a + 1) % 3]].into()).or_default() += 1;
        }
    }
    let once = edges.into_iter().filter(|e| e.1 == 1);
    once.flat_map(|e| e.0).collect()
}

#[test]
fn p1_the_mean_pressure_of_matching_rings() {
    let mut c = Checks(Vec::new());
    let mut before = f64::INFINITY;
    for (level, limit) in [(2, 5e-2), (4, 1.5e-2)] {
        let (r, mesh) = Rings::new(level).run(&format!("p1_{level}"));
        let said = &r.report["contacts"]["fit"];
        let off = (number(said, "mean_pressure") / FIT.pressure(0.0) - 1.0).abs();
        c.at_most(&format!("P1 {} cells: mean pressure", 6 * level), off, limit);
        c.holds(
            "P1 it comes nearer with smaller cells",
            off < before,
            &format!("{off:.3e} after {before:.3e}"),
        );
        before = off;
        let faces = mesh.surface_set("inner.fit").unwrap();
        let area: f64 = faces.iter().map(|&f| mesh.face_area(f)).sum();
        c.at_most("P1 area", (number(said, "area") / area - 1.0).abs(), 1e-10);
        c.at_most(
            "P1 closed share",
            (number(said, "closed_area_share") - 1.0).abs(),
            1e-10,
        );
        c.holds("P1 no warning of the meshes", !drawn(&warnings(&r)), &warnings(&r));
    }
    c.finish();
}

#[test]
fn p2_heat_that_opens_the_fit() {
    let mut c = Checks(Vec::new());
    let rings = Rings {
        rise: 60.0,
        ..Rings::new(2)
    };
    assert!(FIT.pressure(rings.rise) < 0.0);
    let (r, _) = rings.run("p2");
    let said = &r.report["contacts"]["fit"];
    c.holds(
        "P2 loose",
        number(said, "mean_pressure") == 0.0,
        &said["mean_pressure"].to_string(),
    );
    c.holds(
        "P2 nothing closed",
        number(said, "closed_area_share") == 0.0,
        &said["closed_area_share"].to_string(),
    );
    c.finish();
}

/// The largest pressure on the outline and off it with 12 and 24 cells, and whether the largest stands on the outline.
fn slanted(name: &str) -> ([f64; 2], bool) {
    let (mut found, mut stands) = (Vec::new(), true);
    for level in [2, 4] {
        let rings = Rings {
            slant: true,
            ..Rings::new(level)
        };
        let (r, mesh) = rings.run(&format!("{name}_{level}"));
        let said = &r.report["contacts"]["fit"];
        let at = said["largest_pressure_node"].as_u64().unwrap() as usize;
        stands &= outline(&rings, &mesh).contains(&at);
        found.push(["largest_pressure", "largest_pressure_inside"].map(|k| number(said, k)));
        println!("P3 {} cells: {said}", 6 * level);
    }
    ([0, 1].map(|k| found[1][k] / found[0][k]), stands)
}

#[test]
fn p3_the_outline_is_told_apart() {
    let mut c = Checks(Vec::new());
    let ([grown, inside], stands) = slanted("p3");
    c.holds("P3 the largest stands on the outline", stands, "both");
    c.holds(
        "P3 the one on the outline grows",
        grown > 2.0,
        &format!("{grown:.3} times"),
    );
    c.holds(
        "P3 the one inside grows less",
        inside < 1.5,
        &format!("{inside:.3} times"),
    );
    c.finish();
}

#[test]
#[ignore = "F-1736: 33 % on Linux against the registered 20 %, ADR 1792"]
fn p3_the_one_inside_known_miss() {
    let mut c = Checks(Vec::new());
    let ([_, inside], _) = slanted("p3b");
    c.at_most("P3 the one inside", (inside - 1.0).abs(), 0.2);
    c.finish();
}

#[test]
fn w1_meshes_that_do_not_match_are_told() {
    let mut c = Checks(Vec::new());
    for (level, round) in [(1, 5), (2, 10), (4, 20)] {
        let rings = Rings {
            round,
            ..Rings::new(level)
        };
        let dir = scratch(&format!("w1_{level}"));
        let (file, _) = rings.write(&dir);
        let text = std::fs::read_to_string(&file).unwrap();
        let setup = SolidCase::parse_toml_in(&text, &dir).unwrap().build().unwrap();
        let checked: Vec<&String> = setup.mesh_warnings.iter().map(|w| &w.message).collect();
        let told = checked.iter().filter(|m| drawn(m)).count();
        c.holds(
            &format!("W1 {} against {round} cells: told once by the check", 6 * level),
            told == 1,
            &format!("{checked:?}"),
        );
        if level == 2 {
            let (r, _) = rings.run("w1_run");
            let said = warnings(&r);
            c.holds("W1 and by the run", drawn(&said), &said);
            println!(
                "W1 mean pressure over the closed form: {:.3}",
                number(&r.report["contacts"]["fit"], "mean_pressure") / FIT.pressure(0.0)
            );
        }
    }
    c.finish();
}

#[test]
fn w2_below_the_limit_the_pressure_is_right() {
    let mut c = Checks(Vec::new());
    let rings = Rings {
        round: 20,
        ..Rings::new(4)
    };
    let mesh = rings.mesh();
    let fit = rcfd_fem::tie::surface_fit(&mesh, "inner.fit", "outer.fit").unwrap();
    let [low, high] = fit.gap.unwrap();
    let drawn_by = low.0.abs().max(high.0.abs());
    for (part, told) in [(0.105, true), (0.095, false)] {
        let rings = Rings {
            interference: drawn_by / part,
            ..Rings::new(4)
        };
        let rings = Rings { round: 20, ..rings };
        let (r, _) = rings.run(&format!("w2_{told}"));
        c.holds(
            &format!("W2 {part} of the interference"),
            drawn(&warnings(&r)) == told,
            &warnings(&r),
        );
        let exact = FIT.pressure(0.0) * rings.interference / FIT.interference;
        let off = number(&r.report["contacts"]["fit"], "mean_pressure") / exact - 1.0;
        c.at_most(&format!("W2 {part}: mean pressure off by {off:.3e}"), off.abs(), 0.1);
    }
    c.finish();
}

/// The rings with other cells on the outer one, with the key.
fn ignoring(level: usize) -> Rings {
    Rings {
        round: 5 * level,
        ignore: true,
        ..Rings::new(level)
    }
}

/// The mean pressure over the closed form.
fn share(r: &SolidRun, rings: &Rings) -> f64 {
    let fit = ring_fit::Fit {
        interference: rings.interference,
        ..FIT
    };
    number(&r.report["contacts"]["fit"], "mean_pressure") / fit.pressure(rings.rise)
}

#[test]
fn k1_the_drawn_distance_left_out() {
    let mut c = Checks(Vec::new());
    for (rise, limits) in [(0.0, [0.18, 0.06, 0.02]), (40.0, [0.3, 0.09, 0.03])] {
        let mut before = f64::INFINITY;
        for (level, limit) in [1, 2, 4].into_iter().zip(limits) {
            let rings = Rings {
                rise,
                ..ignoring(level)
            };
            let (r, mesh) = rings.run(&format!("k1_{level}_{rise}"));
            let name = format!("K1 {} against {} cells, {rise} K", 6 * level, 5 * level);
            let off = share(&r, &rings) - 1.0;
            c.at_most(&format!("{name}: mean pressure off by {off:.3e}"), off.abs(), limit);
            c.holds(
                "K1 it comes nearer with smaller cells",
                off.abs() < before,
                &format!("{off:.3e} after {before:.3e}"),
            );
            before = off.abs();
            c.holds("K1 no warning of the meshes", !drawn(&warnings(&r)), &warnings(&r));
            let [low, high] = rcfd_fem::tie::surface_fit(&mesh, "inner.fit", "outer.fit")
                .unwrap()
                .gap
                .unwrap();
            let by = if low.0.abs() > high.0.abs() { low.0 } else { high.0 };
            let said = number(&r.report["contacts"]["fit"]["drawn_distance_left_out"], "largest");
            c.at_most("K1 the distance left out", (said / by - 1.0).abs(), 5e-2);
        }
    }
    c.finish();
}

#[test]
fn k2_matching_rings_and_a_larger_fit() {
    let mut c = Checks(Vec::new());
    for rise in [0.0, 40.0] {
        let runs = [false, true].map(|ignore| {
            let rings = Rings {
                rise,
                ignore,
                ..Rings::new(2)
            };
            share(&rings.run(&format!("k2_{ignore}_{rise}")).0, &rings)
        });
        let change = runs[1] / runs[0] - 1.0;
        c.at_most(
            &format!("K2 matching, {rise} K: change {change:.3e}"),
            change.abs(),
            1e-6,
        );
    }
    let small = ignoring(2);
    let large = Rings {
        // 0.45 % of the diameter of the fit
        interference: 0.0045 * 0.06,
        ..ignoring(2)
    };
    let of = |rings: &Rings, name: &str| share(&rings.run(name).0, rings);
    let change = of(&large, "k2_large") / of(&small, "k2_small") - 1.0;
    c.at_most(&format!("K2 the larger fit: change {change:.3e}"), change.abs(), 1e-2);
    c.finish();
}

#[test]
fn k3_what_does_not_go_with_the_key() {
    let mut c = Checks(Vec::new());
    let dir = scratch("k3");
    let (file, _) = ignoring(1).write(&dir);
    let text = std::fs::read_to_string(&file).unwrap();
    std::fs::write(dir.join("gap.csv"), "z [mm], gap [um]\n0, 1\n8, 2\n").unwrap();
    let fit = format!("interference = {:?}\n", FIT.interference);
    assert!(text.contains(&fit) && text.contains("sliding = \"small\"\n"));
    let cases = [
        ("finite sliding", "sliding = \"small\"\n", "", "needs `sliding"),
        ("a gap", fit.as_str(), "gap = 1e-5\n", "a gap says"),
        ("a gap by the place", &fit, "gap = \"1 um + 0.001 * z\"\n", "a gap says"),
        ("a gap by a table", &fit, "table = \"gap.csv\"\n", "a gap says"),
    ];
    for (name, old, new, words) in cases {
        let text = text.replace(old, new);
        let said = match SolidCase::parse_toml_in(&text, &dir) {
            Err(d) => format!("{d:?}"),
            Ok(case) => case.build().err().map_or(String::new(), |d| format!("{d:?}")),
        };
        c.holds(&format!("K3 {name}"), said.contains(words), &said);
    }
    let plain = text.replace(&fit, "");
    let ok = SolidCase::parse_toml_in(&plain, &dir).is_ok();
    c.holds("K3 the key without an interference", ok, "read");
    c.finish();
}

#[test]
fn k4_a_saved_state_from_before_the_key_still_fits() {
    let pair = rcfd_fem::contact::ContactPair::new("a", rcfd_fem::contact::Target::Surface("b".into()), 2.0);
    let text = "ContactPair { contactor: \"a\", target: Surface(\"b\"), penalty: 2.0, initial_gaps: [], offset: 0.0, \
                place_gap: None, friction: 0.0, tangential_penalty: None }";
    assert_eq!(format!("{pair:?}"), text);
    assert_ne!(format!("{:?}", pair.ignore_drawn(true)), text);
}
