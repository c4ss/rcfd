//! F-1643 (ADR 1724): one contact case of the ladder with the bodies condensed or not, for its time, its peak memory (taken
//! from outside) and its answer.
//!
//! `contact_ladder_f1643 <J|F|T|B|P|G><thousand nodes: 1, 5, 20, 60> <off|on|auto> <folder>`

use rcfd_api::solid_case::{run_solid_case_any, watching, CaseRun, SolidOutcome, SolveLine};
use rcfd_fem::contact::condense::take_work;
use std::fmt::Write as _;
use std::path::Path;
use std::time::Instant;

#[path = "../tests/f1643/cases.rs"]
mod cases;

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let [name, condense, folder] = &args[..] else {
        panic!("a case, a way and a folder");
    };
    let dir = Path::new(folder);
    std::fs::create_dir_all(dir).unwrap();
    let file = dir.join("case.toml");
    std::fs::write(
        &file,
        cases::case(
            &name[..1],
            cases::cells(&name[1..]),
            &format!("condense = \"{condense}\""),
        ),
    )
    .unwrap();
    let begun = Instant::now();
    let say = move |l: &SolveLine| println!("{:9.2} {}", begun.elapsed().as_secs_f64(), l.text);
    let run = match watching(say, || run_solid_case_any(&file, None)) {
        Ok(CaseRun::Solid(r)) => r,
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
    let SolidOutcome::Static { result, .. } = &run.outcome else {
        panic!("not static")
    };
    let mut text = String::new();
    for u in result.displacement_values() {
        writeln!(text, "{u:e}").unwrap();
    }
    std::fs::write(dir.join("displacement.txt"), text).unwrap();
}
