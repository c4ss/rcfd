//! F-1680 (ADR 1764), check D: a memory that cannot be counted gives its reason in the reply of a check, never silence. Check I:
//! the refusal under a memory limit names the measured range and a limit that is enough.

use rcfd_api::solid_case::cost::{checked, say, Cost};
use rcfd_api::solid_case::SolidCase;
use rcfd_fem::Constraint;
use std::path::Path;

#[test]
fn d_a_count_that_fails_says_why() {
    let text = "[mesh]\nelement = \"hex8\"\nlengths = [1.0, 0.1, 0.1]\ndivisions = [4, 1, 1]\n\n\
                [materials.metal]\nyoungs_modulus = 2.0e11\npoisson_ratio = 0.3\n\n\
                [constraints.root]\nset = \"xmin\"\ncomponents = [\"x\", \"y\", \"z\"]\n\n\
                [loads.pull]\nkind = \"traction\"\nset = \"xmax\"\ntraction = [1.0e6, 0.0, 0.0]\n";
    let case = SolidCase::parse_toml_in(text, Path::new(".")).unwrap();
    let mut setup = case.build().unwrap();
    assert!(
        checked(&Cost::counted(&setup)).is_none(),
        "a small case without a joint"
    );
    // the same nodes held at another place: the equations contradict each other
    let other = Constraint::displacement("xmin", 0, 1e-3);
    setup.model.add_constraint(other).unwrap();
    let cost = Cost::counted(&setup);
    let Err(why) = cost.clone() else { panic!("a count") };
    println!("D {why}");
    assert!(why.contains("prescribed twice"), "{why}");
    let reply = checked(&cost).unwrap();
    assert!(
        reply["memory_bytes"].is_null() && reply["why_not"] == why.as_str(),
        "{reply}"
    );
    let line = say(&reply);
    assert!(line.contains("not known") && line.contains(&why), "{line}");
}

/// Asked of the library: `rcfd solid` watches its own memory too, and a small case can pass a limit so low while it counts.
#[test]
fn i_the_refusal_names_a_limit_that_is_enough() {
    let body = |name: &str, y: f64, divisions: &str| {
        format!(
            "[bodies.{name}]\nelement = \"tet10\"\norigin = [0.0, {y:?}, 0.0]\nlengths = [0.4, 0.05, 0.1]\ndivisions = \
             {divisions}\n\n[constraints.{name}]\nset = \"{name}.xmin\"\ncomponents = [\"x\", \"y\", \"z\"]\n\n"
        )
    };
    let text = body("low", 0.0, "[8, 4, 5]")
        + &body("up", 0.05, "[7, 4, 4]")
        + "[materials.metal]\nyoungs_modulus = 2.0e11\npoisson_ratio = 0.3\n\n\
           [contacts.c]\nsurfaces = [\"low.ymax\", \"up.ymin\"]\ninterference = 1.0e-6\n\n\
           [contact_solver]\ncondense = \"on\"\n\n";
    let setup = SolidCase::parse_toml_in(&text, Path::new(".")).and_then(|c| c.build());
    let cost = Cost::counted(&setup.unwrap()).unwrap();
    let [least, most] = cost.memory_range().unwrap();
    let said = cost.refusal(least - 1).unwrap();
    println!("I {least} to {most}: {said}");
    assert!(
        said.contains("does not start") && said.contains("measured runs of this kind"),
        "{said}"
    );
    let (_, after) = said.split_once("a memory limit of ").unwrap();
    let limit: f64 = after.split(" GB or more").next().unwrap().parse().unwrap();
    assert!(
        (1e9 * limit) as u64 >= least && 1e9 * limit < least as f64 + 1.1e8,
        "{limit}"
    );
    assert_eq!(cost.refusal((1e9 * limit) as u64), None);
}
