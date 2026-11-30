//! F-1016 (ADR 0920): the case-file key `campbell = "split"` of `[rotating]`, which on a cyclic case with `coriolis = true`
//! selects `RotatingSector::split_campbell` over every index `0 ..= N/2`. Checks C1a, C1b, C1c (the table of the run against
//! the library call of ADR 0481 C1 on the disc sector DS of ADR 0411), the negative controls N1 and N2, X1 (refusals at
//! their keys) and B1 (a cyclic case without the key refused as before). B2 is
//! `solid_case_split_campbell_default_bits_f1016.rs`. Every value is printed.

use rcfd_api::solid_case::{run_solid_case_any, CaseRun, Part2Analysis, Part2Outcome, SolidCase};
use rcfd_fem::builders::hex_box;
use rcfd_fem::gyro::SectorSplitCampbell;
use rcfd_fem::hex20::upgrade_to_hex20_mapped;
use rcfd_fem::modal::ModalOptions;
use rcfd_fem::rotating::{HarmonicWhirlSpeedModes, RotatingOptions, RotatingSector};
use rcfd_fem::{Constraint, Material, SolidMesh, SolidModel};
use std::f64::consts::PI;
use std::path::{Path, PathBuf};

struct Checks {
    failed: Vec<String>,
}

impl Checks {
    fn new() -> Checks {
        Checks { failed: Vec::new() }
    }
    fn holds(&mut self, id: &str, ok: bool, what: &str) {
        println!("{id}: {what}: {}", if ok { "holds" } else { "FAILS" });
        if !ok {
            self.failed.push(format!("{id}: {what}"));
        }
    }
    fn expected(&mut self, id: &str, ok: bool, what: &str) {
        println!("{id}: {what}: {}", if ok { "as expected" } else { "NOT AS EXPECTED" });
        if !ok {
            self.failed.push(format!("{id}: {what}"));
        }
    }
    fn finish(self) {
        assert!(self.failed.is_empty(), "failed: {:?}", self.failed);
    }
}

const N: usize = 6;

fn out_dir(tag: &str) -> PathBuf {
    let d = Path::new(env!("CARGO_TARGET_TMPDIR")).join("f1016").join(tag);
    std::fs::create_dir_all(&d).unwrap();
    d
}

// ------------------------------------------------------------------------------------------------------------ the library side (D6)

/// `ds_mesh` of `rcfd-fem/tests/sa_gyro_sector.rs` (ADR 0481, DS of ADR 0411).
fn ds_mesh() -> SolidMesh {
    let a = 2.0 * PI / N as f64;
    let b = hex_box([0.25, 0.0, -0.1], [0.75, a, 0.2], [2, 1, 1]).unwrap();
    upgrade_to_hex20_mapped(&b, |p| [p[0] * p[1].cos(), p[0] * p[1].sin(), p[2]])
        .unwrap()
        .0
}

/// `ds(iso())` of `sa_gyro_sector.rs`.
fn ds() -> SolidModel {
    let mut m = SolidModel::new(ds_mesh());
    m.add_material("all", Material::isotropic_elastic(2.0e11, 0.3, 7850.0, 0.0).unwrap())
        .unwrap();
    for c in 0..3 {
        m.add_constraint(Constraint::displacement("xmin", c, 0.0)).unwrap();
    }
    m.add_constraint(Constraint::cyclic("ymin", "ymax", [0.0, 0.0, 1.0], [0.0; 3], N))
        .unwrap();
    m
}

/// The options the case file of [`ds_text`] gives (ADR 0920, arithmetic of "What was read").
fn options(coriolis: bool) -> RotatingOptions {
    RotatingOptions::new(4)
        .modal(ModalOptions::new(4).tolerance(1e-9))
        .coriolis(coriolis)
}

/// ADR 0481's `omega_ref`: the lowest rest whirl frequency over `k = 0 .. 3`.
fn omega_ref(rs: &RotatingSector) -> f64 {
    (0..=N / 2)
        .map(|k| match rs.whirl_modes(k, 0.0).unwrap() {
            HarmonicWhirlSpeedModes::Modes { modes, .. } => modes.modes[0].omega,
            _ => panic!("defective set-up: loss of stiffness at rest, k = {k}"),
        })
        .fold(f64::INFINITY, f64::min)
}

// ------------------------------------------------------------------------------------------------------------ the case file

/// DS as a solid case file: `rotating` holds the lines of `[rotating]` after `axis`, `cyclic` whether `[cyclic]` is given.
fn ds_text(rotating: &str, cyclic: bool) -> String {
    let cyclic = if cyclic {
        "[cyclic]\nlow = \"ymin\"\nhigh = \"ymax\"\naxis = [0.0, 0.0, 1.0]\nsectors = 6\n\n"
    } else {
        ""
    };
    format!(
        r#"title = "disc sector of ADR 0411 (F-1016)"

[mesh]
element = "hex8"
origin = [0.25, 0.0, -0.1]
lengths = [0.75, 1.0471975511965976, 0.2]
divisions = [2, 1, 1]

[mesh_map]
kind = "polar"
hex20 = true

[materials.steel]
youngs_modulus = 2.0e11
poisson_ratio = 0.3
density = 7850.0

[constraints.clamp]
set = "xmin"
components = ["x", "y", "z"]

{cyclic}[rotating]
{rotating}
"#
    )
}

fn speeds_toml(speeds: &[f64]) -> String {
    let s: Vec<String> = speeds.iter().map(|w| format!("{w:?}")).collect();
    format!("[{}]", s.join(", "))
}

/// The table of D5 made from the library's families.
fn csv_of(t: &SectorSplitCampbell) -> String {
    let mut s = String::new();
    for (k, f) in t.harmonics.iter().zip(&t.families) {
        for (j, line) in f.to_csv().lines().enumerate() {
            if j == 0 {
                s.push_str("harmonic,");
            } else {
                s.push_str(&format!("{k},"));
            }
            s.push_str(line);
            s.push('\n');
        }
    }
    s
}

fn same(a: &SectorSplitCampbell, b: &SectorSplitCampbell) -> bool {
    a == b && format!("{a:?}") == format!("{b:?}")
}

// ------------------------------------------------------------------------------------------------------------ C1, N1, N2

#[test]
fn c1_n1_n2_case_selects_sector_split_campbell() {
    let mut ch = Checks::new();
    let model = ds();
    let rs = RotatingSector::new(&model, &options(true)).unwrap();
    let w_ref = omega_ref(&rs);
    let speeds: Vec<f64> = [0.0, 0.2, 0.4, 0.6, 0.8].iter().map(|f| f * w_ref).collect();
    println!("record omega_ref = {w_ref:?} rad/s; speeds {speeds:?}");
    let lib = rs.split_campbell(&[0, 1, 2, 3], &speeds).unwrap();

    let rotating = format!(
        "axis = [0.0, 0.0, 1.0]\nspeeds = {}\nmodes = 4\ntolerance = 1e-9\ncoriolis = true\ncampbell = \"split\"\ntable = \"split_campbell.csv\"",
        speeds_toml(&speeds)
    );
    let dir = out_dir("c1");
    let file = dir.join("ds_split.toml");
    std::fs::write(&file, ds_text(&rotating, true)).unwrap();
    let case = SolidCase::load(&file).expect("C1: the case parses");
    let setup = case.build().expect("C1: the case builds");
    let selected = matches!(&setup.time_random, Some(Part2Analysis::Coriolis { sector: true, .. }));
    let run = run_solid_case_any(&file, Some(&dir)).expect("C1: the case runs");
    let CaseRun::Part2(run) = &run else {
        panic!("C1a: not a run of ADR 0872")
    };
    let Part2Outcome::SectorCoriolis { campbell } = &run.outcome else {
        panic!("C1a: the outcome is not the sector's split Campbell table")
    };
    ch.holds(
        "C1a",
        selected && run.report["analysis"] == "rotating_sector_split" && run.report["sectors"] == 6,
        &format!(
            "sector selected {selected}, report analysis {}, sectors {}",
            run.report["analysis"], run.report["sectors"]
        ),
    );
    ch.holds(
        "C1b",
        same(campbell, &lib)
            && campbell.harmonics == [0, 1, 2, 3]
            && campbell.multiplicities == [1, 2, 2, 1]
            && campbell.coriolis,
        &format!(
            "the run's table equal by bits to the library's (harmonics {:?}, multiplicities {:?}, coriolis {})",
            campbell.harmonics, campbell.multiplicities, campbell.coriolis
        ),
    );
    let written = std::fs::read(dir.join("split_campbell.csv")).unwrap_or_default();
    let want = csv_of(&lib);
    ch.holds(
        "C1c",
        written == want.as_bytes(),
        &format!(
            "the CSV written ({} bytes) equal to the library's families ({} bytes)",
            written.len(),
            want.len()
        ),
    );

    let n1 = rs.split_campbell(&[0, 1, 2], &speeds).unwrap();
    ch.expected("N1", !same(campbell, &n1), "the table over [0, 1, 2] differs");
    let off = RotatingSector::new(&model, &options(false)).unwrap();
    let n2 = off.split_campbell(&[0, 1, 2, 3], &speeds).unwrap();
    ch.expected(
        "N2",
        !same(campbell, &n2),
        "the table without the Coriolis matrix differs",
    );
    println!("record unstable {:?}", campbell.unstable());
    ch.finish();
}

// ------------------------------------------------------------------------------------------------------------ X1

fn refused_at(text: &str) -> Vec<String> {
    match SolidCase::parse_toml_in(text, &out_dir("x1")) {
        Ok(_) => Vec::new(),
        Err(e) => {
            for d in &e {
                println!("    {} | {:?} | {}", d.path, d.line, d.message);
            }
            e.into_iter().map(|d| d.path).collect()
        }
    }
}

#[test]
fn x1_campbell_refusals() {
    let mut ch = Checks::new();
    let base = "axis = [0.0, 0.0, 1.0]\nspeeds = [0.0, 100.0]\nmodes = 4\ntolerance = 1e-9";
    let cases: [(&str, String, bool, &str); 6] = [
        ("unknown string", format!("{base}\ncoriolis = true\ncampbell = \"splt\""), true, "rotating.campbell"),
        ("a number", format!("{base}\ncoriolis = true\ncampbell = 1"), true, "rotating.campbell"),
        ("a boolean", format!("{base}\ncoriolis = true\ncampbell = true"), true, "rotating.campbell"),
        ("split without coriolis", format!("{base}\ncampbell = \"split\""), true, "rotating.campbell"),
        ("split without [cyclic]", format!("{base}\ncoriolis = true\ncampbell = \"split\""), false, "rotating.campbell"),
        (
            "split about another axis",
            "axis = [1.0, 0.0, 0.0]\nspeeds = [0.0, 100.0]\nmodes = 4\ntolerance = 1e-9\ncoriolis = true\ncampbell = \"split\""
                .to_string(),
            true,
            "rotating.axis",
        ),
    ];
    for (what, rotating, cyclic, key) in cases {
        println!("X1 {what}:");
        let paths = refused_at(&ds_text(&rotating, cyclic));
        ch.holds(
            "X1",
            paths.iter().any(|p| p == key),
            &format!("{what}: refused at {key} (paths {paths:?})"),
        );
    }
    println!("X1 the case of C1:");
    let good = format!("{base}\ncoriolis = true\ncampbell = \"split\"");
    let paths = refused_at(&ds_text(&good, true));
    ch.holds("X1", paths.is_empty(), "the case of C1 parses");
    ch.finish();
}

// ------------------------------------------------------------------------------------------------------------ B1

#[test]
fn b1_cyclic_rotating_without_the_key() {
    let mut ch = Checks::new();
    let text = ds_text(
        "axis = [0.0, 0.0, 1.0]\nspeeds = [0.0, 100.0]\nmodes = 4\ntolerance = 1e-9\ncoriolis = true",
        true,
    );
    let want = "requires [cyclic_modal] (the cyclic constraint is the model of the modes by harmonic index)";
    let ok = match SolidCase::parse_toml_in(&text, &out_dir("b1")) {
        Ok(_) => false,
        Err(e) => {
            for d in &e {
                println!("    {} | {:?} | {}", d.path, d.line, d.message);
            }
            e.iter().any(|d| d.path == "cyclic" && d.message == want)
        }
    };
    ch.holds("B1", ok, "refused at cyclic with the message of 1eb376be");
    ch.finish();
}
