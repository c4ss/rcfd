//! F-1687 (ADR 1771), check K: the field store of a project run, which the windows and the probes of Studio read, has the
//! number of the material and of the body of each cell, and the eleven fields of before with their bits.

use rcfd_api::solid_case::{cell_labels, run, SolidCase, SolidRun};
use rcfd_tsstore::Reader;
use rcfd_workspace::solid_run::{cell_fields, store_fields, write_outputs, FIELDS};
use std::path::Path;

/// Two bars side by side, pulled along x; the second is a body and a material of its own if `two`.
fn case(two: bool) -> String {
    let mut s = String::new();
    let sizes = "lengths = [1.0, 0.2, 0.2]\ndivisions = [3, 1, 1]\n\n";
    let bodies: &[&str] = if two { &["one.", "two."] } else { &[""] };
    for (k, body) in bodies.iter().enumerate() {
        if two {
            s += &format!(
                "[bodies.{}]\norigin = [0.0, {k}.0, 0.0]\n{sizes}",
                body.trim_end_matches('.')
            );
        } else {
            s += &format!("[mesh]\n{sizes}");
        }
        let e = [2.0e11, 7.0e10][k];
        s += &format!("[materials.m{k}]\nelement_set = \"{body}all\"\nyoungs_modulus = {e:?}\npoisson_ratio = 0.0\ndensity = 7850.0\n\n");
        for c in ["x", "y", "z"] {
            s += &format!("[constraints.{c}{k}]\nset = \"{body}{c}min\"\ncomponents = [\"{c}\"]\n\n");
        }
        s += &format!("[loads.p{k}]\nkind = \"traction\"\nset = \"{body}xmax\"\ntraction = [1.0e6, 0.0, 0.0]\n\n");
    }
    s + "[output]\nvtu = \"r.vtu\"\nreport = \"r.json\"\n"
}

fn solved(tag: &str, two: bool) -> (SolidRun, std::path::PathBuf) {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join("f1687").join(tag);
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let text = case(two);
    let setup = SolidCase::parse_toml_in(&text, &dir).and_then(|c| c.build());
    let r = run(setup.unwrap_or_else(|d| panic!("{d:?}\n{text}"))).unwrap_or_else(|d| panic!("{d:?}"));
    store_fields(&r, &dir.join("fields")).unwrap();
    (r, dir)
}

#[test]
fn k_the_store_has_the_numbers_of_the_cells() {
    let (mut r, dir) = solved("two", true);
    let mut store = Reader::open(&dir.join("fields")).unwrap();
    let names: Vec<String> = store.fields(0).unwrap().into_iter().map(|f| f.name).collect();
    println!("{names:?}");
    assert_eq!(names[..FIELDS.len()], FIELDS);
    assert_eq!(names[FIELDS.len()..], ["material", "body"]);
    for (name, want) in FIELDS.iter().zip(cell_fields(&r).unwrap().unwrap()) {
        let bits = |v: &[f64]| v.iter().map(|x| x.to_bits()).collect::<Vec<_>>();
        assert_eq!(bits(&store.read_field(0, name).unwrap()), bits(&want), "{name}");
    }
    let labels = cell_labels(&r.setup);
    for l in &labels {
        assert_eq!(l.values, [1, 1, 1, 2, 2, 2], "{}", l.name);
        assert_eq!(store.read_field(0, &l.name).unwrap(), [1.0, 1.0, 1.0, 2.0, 2.0, 2.0]);
    }
    assert_eq!(labels[1].names, [("one".to_string(), 1), ("two".to_string(), 2)]);
    // the file of the project run has the names too
    write_outputs(&mut r, &dir).unwrap();
    let vtu = std::fs::read_to_string(dir.join("r.vtu")).unwrap();
    for name in ["material:m0", "material:m1", "body:one", "body:two"] {
        assert!(vtu.contains(&format!("Name=\"{name}\"")), "{name}");
    }
}

#[test]
fn k_one_material_stores_what_it_did() {
    let (_, dir) = solved("one", false);
    let mut store = Reader::open(&dir.join("fields")).unwrap();
    let names: Vec<String> = store.fields(0).unwrap().into_iter().map(|f| f.name).collect();
    assert_eq!(names, FIELDS);
}
