//! F-1632 (ADR 1713, amendment 2): the estimate of a case with contacts, a preload or ties counts the supernodal factor that
//! its solve makes. N1: kind, number and mark; N2: ties are exact; N3: contacts and preloads within a factor of 2.

use rcfd_api::solid_case::cost::{Cost, Factorisation, Kind, Time};
use rcfd_api::solid_case::{run, SolidCase, SolidOutcome, SolidRun, SolidSetup};
use rcfd_fem::assemble::stiffness;
use rcfd_fem::constraint::{prescribed_equations, reduce};
use rcfd_fem::contact::{ContactPair, ContactSet};
use rcfd_fem::model::SolidModel;
use rcfd_fem::mpc::{transformation, uses_transformation};
use rcfd_fem::nonlinear::Contribution;
use rcfd_fem::solve::DirectFactor;
use rcfd_linalg::sparse_chol::SupernodalLdlt;
use rcfd_linalg::CsrMatrix;
use std::collections::BTreeMap;
use std::path::Path;

/// Boxes along x, of the lengths and divisions given, each held at its sides `ymin` and `zmin`, the ends of the row held in x.
fn row(boxes: &[(&str, f64, [usize; 3])], tail: &str) -> String {
    let mut s =
        String::from("[materials.steel]\nelement_set = \"all\"\nyoungs_modulus = 2.0e11\npoisson_ratio = 0.3\n\n");
    let mut at = 0.0;
    let mut held = Vec::new();
    for (name, length, divisions) in boxes {
        s += &format!(
            "[bodies.{name}]\norigin = [{at:?}, 0.0, 0.0]\nlengths = [{length:?}, 0.04, 0.04]\ndivisions = {divisions:?}\n\n"
        );
        at += length;
        held.extend([(format!("{name}.ymin"), "y"), (format!("{name}.zmin"), "z")]);
    }
    held.push((format!("{}.xmin", boxes[0].0), "x"));
    held.push((format!("{}.xmax", boxes[boxes.len() - 1].0), "x"));
    for (i, (set, k)) in held.iter().enumerate() {
        s += &format!("[constraints.c{i}]\nset = \"{set}\"\ncomponents = [\"{k}\"]\n\n");
    }
    s + tail
}

fn setup(text: &str) -> SolidSetup {
    let built = SolidCase::parse_toml_in(text, Path::new(".")).and_then(|c| c.build());
    built.unwrap_or_else(|d| panic!("{d:#?}\n{text}"))
}

/// The one factorisation of the estimate, and whether it is marked as approximate.
fn estimate(s: &SolidSetup) -> (Factorisation, bool) {
    let c = Cost::of(s).unwrap();
    assert_eq!(c.factorisations.len(), 1, "{c:?}");
    assert!(!c.iterative);
    // a contact and a preload have a direct solve of their own
    let w = c.warning(Some(0)).unwrap();
    assert!(!w.contains("cg"), "{w}");
    (c.factorisations[0].clone(), c.approximate)
}

/// The run of the case, whose report names the supernodal factor.
fn made_with_supernodal(s: SolidSetup) -> Box<SolidRun> {
    let r = Box::new(run(s).unwrap_or_else(|d| panic!("{d:#?}")));
    let SolidOutcome::Static { report, .. } = &r.outcome else {
        panic!("not static")
    };
    assert_eq!(report.factor, Some(DirectFactor::SupernodalNestedDissection));
    r
}

/// Two blocks whose faces match, with `line` in their contact.
fn matching(line: &str) -> SolidSetup {
    let boxes = [("a", 0.06, [6, 4, 4]), ("b", 0.05, [5, 4, 4])];
    let contact = format!("[contacts.fit]\nsurfaces = [\"a.xmax\", \"b.xmin\"]\n{line}\n");
    setup(&row(&boxes, &contact))
}

/// The factor of the stiffness of `model` with `more` added to it.
fn factor(model: &SolidModel, more: &[(usize, usize, f64)]) -> SupernodalLdlt {
    let mut k = stiffness(model).unwrap();
    if !more.is_empty() {
        let mut rows = vec![BTreeMap::new(); k.n];
        for (i, row) in rows.iter_mut().enumerate() {
            let of = k.row_ptr[i]..k.row_ptr[i + 1];
            row.extend(k.col[of.clone()].iter().copied().zip(k.val[of].iter().copied()));
        }
        for &(i, j, v) in more {
            *rows[i].entry(j).or_insert(0.0) += v;
        }
        let mut row_ptr = vec![0];
        for row in &rows {
            row_ptr.push(row_ptr[row_ptr.len() - 1] + row.len());
        }
        k = CsrMatrix {
            n: k.n,
            ncols: k.ncols,
            row_ptr,
            col: rows.iter().flat_map(|r| r.keys().copied()).collect(),
            val: rows.iter().flat_map(|r| r.values().copied()).collect(),
        };
    }
    let a = if uses_transformation(model) {
        let t = transformation(model, &[]).unwrap();
        t.reduce(&k, &vec![0.0; t.n_unknowns()]).unwrap().0
    } else {
        let fixed = prescribed_equations(model, &[]).unwrap();
        reduce(&k, &vec![0.0; k.n], &fixed).unwrap().matrix
    };
    SupernodalLdlt::factor(&a).unwrap()
}

fn within_two(name: &str, f: &Factorisation, made: &SupernodalLdlt) {
    let ratio = f.entries as f64 / made.factor_entries() as f64;
    println!(
        "N3 {name}: {} entries over {}: {ratio:.3}",
        f.entries,
        made.factor_entries()
    );
    assert!((0.5..=2.0).contains(&ratio), "{name}: {ratio}");
}

#[test]
fn n_two_blocks_in_contact() {
    let s = matching("interference = 1.0e-5");
    let (f, approximate) = estimate(&s);
    assert_eq!((f.kind, f.times, approximate), (Kind::Supernodal, None, true));
    // P5 (amendment 3): the usual number of solves of one load step, in the entries, in the words and in the range
    assert_eq!(f.usual, Some([10, 40]));
    let c = Cost::of(&s).unwrap();
    assert_eq!(
        c.to_json(None)["factorisations"][0]["usual_times"],
        serde_json::json!([10, 40])
    );
    assert_eq!(c.usual_seconds(3.0), Some([15.0, 240.0]));
    let Time::Unknown(Some(_), why) = c.time() else {
        panic!("the number of iterations is not known")
    };
    assert!(why.contains("not known before, as a rule 10 to 40 times, "), "{why}");
    let bodies = s.bodies.as_ref().unwrap();
    let pairs: Vec<ContactPair> = bodies.contacts.iter().map(|c| c.1.clone()).collect();
    let set = ContactSet::new(&s.model, &pairs, &bodies.options).unwrap();
    let rows = set.convex_tangent(&vec![0.0; s.model.dof_map().n_equations()]).unwrap();
    assert!(!rows.is_empty(), "the contact is closed at the start");
    within_two("contact", &f, &factor(&s.model, &rows));
    made_with_supernodal(s);
}

/// P6 and P7 (amendment 5): the contact joins the bodies in the pattern, closed at the start or not yet.
#[test]
fn p_the_pattern_has_the_contact() {
    let s = matching("interference = 1.0e-5");
    let bodies = s.bodies.as_ref().unwrap();
    let pairs: Vec<ContactPair> = bodies.contacts.iter().map(|c| c.1.clone()).collect();
    let set = ContactSet::new(&s.model, &pairs, &bodies.options).unwrap();
    let n = s.model.dof_map().n_equations();
    let mut rows = Vec::new();
    set.add(&vec![0.0; n], 1.0, &mut vec![0.0; n], &mut rows).unwrap();
    let (made, apart) = (factor(&s.model, &rows), factor(&s.model, &[]));
    let numbers = |f: &SupernodalLdlt| {
        let bytes = (f.storage_bytes() + f.peak_front_bytes()) as u64;
        (f.n(), f.factor_entries(), bytes)
    };
    let of = |s: &SolidSetup| {
        let (f, _) = estimate(s);
        (f.unknowns, f.entries, f.bytes)
    };
    let (closed, open) = (of(&s), of(&matching("gap = 1.0e-3")));
    println!(
        "P6 estimate {closed:?}, made {:?}, apart {:?}; P7 {open:?}",
        numbers(&made),
        numbers(&apart)
    );
    assert_ne!(numbers(&made), numbers(&apart));
    assert_eq!(closed, numbers(&made), "P6");
    assert_eq!(open, closed, "P7");
}

#[test]
fn n_a_bar_with_a_preload() {
    let tail = "[preloads.pull]\nelement_set = \"bar.all\"\nforce = 2.0e4\norigin = [0.05, 0.0, 0.0]\nnormal = [1.0, 0.0, 0.0]\n";
    let s = setup(&row(&[("bar", 0.1, [10, 4, 4])], tail));
    let (f, approximate) = estimate(&s);
    assert_eq!((f.kind, f.times, approximate), (Kind::Supernodal, Some(2), true));
    let before = s.model.mesh().nodes().len();
    let r = made_with_supernodal(s);
    // the model in service has the nodes of the section twice
    assert!(r.setup.model.mesh().nodes().len() > before);
    within_two("preload", &f, &factor(&r.setup.model, &[]));
}

#[test]
fn n_two_tied_blocks_are_exact() {
    let boxes = [("a", 0.06, [6, 4, 4]), ("b", 0.05, [5, 3, 3])];
    let s = setup(&row(&boxes, "[ties.weld]\nsurfaces = [\"a.xmax\", \"b.xmin\"]\n"));
    let (f, approximate) = {
        let c = Cost::of(&s).unwrap();
        assert_eq!(c.factorisations.len(), 1);
        (c.factorisations[0].clone(), c.approximate)
    };
    assert_eq!((f.kind, f.times, approximate), (Kind::Supernodal, Some(1), false));
    let made = factor(&s.model, &[]);
    println!("N2 ties: {f:?}");
    assert_eq!((f.unknowns, f.entries), (made.n(), made.factor_entries()));
    assert_eq!(f.bytes, (made.storage_bytes() + made.peak_front_bytes()) as u64);
    made_with_supernodal(s);
}
