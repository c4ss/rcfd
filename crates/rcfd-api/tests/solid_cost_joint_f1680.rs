//! F-1680 (ADR 1764), check D: a memory that cannot be counted gives its reason in the reply of a check, never silence.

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
    let Err(why) = cost.clone() else {
        panic!("a count")
    };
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
