//! F-1643 (ADR 1724): one contact case of the ladder with the bodies condensed or not, for its time, its peak memory (taken
//! from outside) and its answer.
//!
//! `contact_ladder_f1643 <J|F|T|B|P|G><thousand nodes: 1, 5, 20, 60> <off|on|auto> <folder>`; a case
//! file in place of the case is solved as it is, whatever the way says. Or two case
//! files with contacts, without preloads and stages, the second with another load: `contact_ladder_f1643 <a.toml> <way> <folder>
//! <b.toml>`. Both are solved in one process, the second with the condensed bodies of the first.

use rcfd_api::solid_case::{run_solid_case_any, watching, CaseRun, SolidCase, SolidOutcome, SolveLine};
use rcfd_fem::contact::condense::{take_work, Condense, KeptBodies};
use rcfd_fem::contact::{solve, watch};
use std::fmt::Write as _;
use std::path::Path;
use std::time::Instant;

#[path = "../tests/f1643/cases.rs"]
mod cases;

fn write_displacement(file: &Path, values: &[f64]) {
    let mut text = String::new();
    for u in values {
        writeln!(text, "{u:e}").unwrap();
    }
    std::fs::write(file, text).unwrap();
}

/// The case files `files` one after the other, with one handle for the condensed bodies.
fn files_in_turn(files: [&str; 2], way: Condense, dir: &Path) {
    let kept = KeptBodies::default();
    for (k, file) in files.into_iter().enumerate() {
        let begun = Instant::now();
        let file = Path::new(file);
        let text = std::fs::read_to_string(file).unwrap();
        let setup = SolidCase::parse_toml_in(&text, file.parent().unwrap());
        let setup = setup.unwrap().build().unwrap();
        let bodies = setup.bodies.as_ref().expect("contacts");
        assert!(bodies.preloads.is_empty(), "one plain solve");
        let pairs: Vec<_> = bodies.contacts.iter().map(|(_, p)| p.clone()).collect();
        let mut options = bodies.options.clone().condense(way);
        options.kept_bodies = kept.clone();
        let since = move || begun.elapsed().as_secs_f64();
        let line = move |i: &watch::Iteration| {
            let (a, n) = (i.augmentation, i.iteration);
            println!(
                "{:9.2} update {a}, iteration {n}: {:.3e}, {} changed",
                since(),
                i.residual,
                i.changes.len()
            );
        };
        let note = move |t: &str| println!("{:9.2} {t}", since());
        let work = || solve(&setup.model, &[], &[], &pairs, &options);
        let r = watch::watching(line, || watch::noting(note, work)).unwrap();
        println!(
            "load {}: {:.2} s, forces {:?}, {:?}",
            k + 1,
            since(),
            r.forces,
            r.condensation
        );
        println!("{:?}", take_work());
        write_displacement(
            &dir.join(format!("displacement{}.txt", k + 1)),
            r.result.displacement_values(),
        );
    }
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if let [first, way, folder, second] = &args[..] {
        let way = match way.as_str() {
            "on" => Condense::On,
            "auto" => Condense::Auto,
            _ => Condense::Off,
        };
        std::fs::create_dir_all(folder).unwrap();
        return files_in_turn([first, second], way, Path::new(folder));
    }
    let [name, condense, folder] = &args[..] else {
        panic!("a case, a way and a folder");
    };
    let dir = Path::new(folder);
    std::fs::create_dir_all(dir).unwrap();
    let file = dir.join("case.toml");
    let text = if name.ends_with(".toml") {
        std::fs::read_to_string(name).unwrap()
    } else {
        let way = format!("condense = \"{condense}\"");
        cases::case(&name[..1], cases::cells(&name[1..]), &way)
    };
    std::fs::write(&file, text).unwrap();
    let begun = Instant::now();
    let say = move |l: &SolveLine| println!("{:9.2} {}", begun.elapsed().as_secs_f64(), l.text);
    let run = match watching(say, || run_solid_case_any(&file, None)) {
        Ok(CaseRun::Solid(r)) => r,
        Ok(CaseRun::Part2(r)) => return println!("{:#}\n{:?}", r.report, take_work()),
        Ok(_) => panic!("not a plain run"),
        Err(d) => {
            d.iter().for_each(|d| println!("{}: {}", d.path, d.message));
            println!("{:?}", take_work());
            std::process::exit(1);
        }
    };
    println!(
        "{name} {condense}: {:.2} s, {} nodes",
        begun.elapsed().as_secs_f64(),
        run.setup.model.mesh().nodes().len()
    );
    println!("{:?}", take_work());
    println!("{}", run.report["contact_condensation"]);
    let SolidOutcome::Static { result, .. } = &run.outcome else {
        panic!("not static")
    };
    write_displacement(&dir.join("displacement.txt"), result.displacement_values());
}
