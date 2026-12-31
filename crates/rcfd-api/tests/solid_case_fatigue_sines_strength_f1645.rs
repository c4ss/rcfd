//! F-1645 (ADR 1726), check J: `fatigue.equivalent = "sines"` with strengths over temperature (F-1640), on a block with a uniform
//! stress and a uniform temperature. Every value is printed.

use rcfd_api::solid_case::{run_solid_case_any, CaseRun};
use std::path::Path;

const TEXT: &str = r#"
[mesh]
element = "hex8"
lengths = [1.0, 1.0, 1.0]
divisions = [2, 2, 2]

[materials.metal]
youngs_modulus = 2.0e11
poisson_ratio = 0.3
density = 7.8e3

[constraints.x]
set = "xmin"
components = ["x"]

[constraints.y]
set = "ymin"
components = ["y"]

[constraints.z]
set = "zmin"
components = ["z"]

[loads.along]
kind = "traction"
set = "xmax"
traction = [1.0e8, 0.0, 0.0]

[loads.across]
kind = "traction"
set = "ymax"
traction = [0.0, -6.0e7, 0.0]

[fatigue]
frequency = 10.0
fatigue_exponent = -0.09
design_life = 1.0e6
fields = true
equivalent = "sines"

[fatigue.states]
loaded = ["along", "across", "temperature"]
rest = ["temperature"]

[temperature]
reference = 300.0
uniform = 400.0

[temperature.materials.metal]
temperatures = [300.0, 500.0]
fatigue_strength = [9.0e8, 5.0e8]
ultimate_strength = [6.0e8, 4.0e8]

[output]
vtu = "result.vtu"
report = "result.json"
"#;

#[test]
fn j_with_strengths_over_temperature() {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join("f1645-strength");
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(dir.join("out")).unwrap();
    let case = dir.join("case.toml");
    std::fs::write(&case, TEXT).unwrap();
    let CaseRun::Part2(run) = run_solid_case_any(&case, Some(&dir.join("out"))).unwrap() else {
        panic!("not a run of [fatigue]");
    };
    let r = &run.report;
    println!("J {r:#}");
    // by hand, MPa: half of (100, -60, 0) is (50, -30, 0), amplitude and signed mean 70, sum 20; at 400 K 700 and 500
    let s = 700.0 * 2e6_f64.powf(-0.09);
    let safety = s / (70.0 + s * 20.0 / 500.0);
    let (life, least) = (&r["largest_damage"], &r["smallest_safety_factor"]);
    for (got, want) in [
        (&life["amplitude"], 70e6),
        (&life["mean"], 20e6),
        (&life["safety_factor"], safety),
        (&least["safety_factor"], safety),
        (&life["mean_sum_of_normal_stresses"], 20e6),
        (&least["mean_sum_of_normal_stresses"], 20e6),
        (&life["mean_signed_von_mises"], 70e6),
        (&least["mean_signed_von_mises"], 70e6),
    ] {
        let got = got.as_f64().unwrap();
        let d = ((got - want) / want).abs();
        println!("{got}, by hand {want}: {d:e} (limit 1e-8)");
        assert!(d <= 1e-8);
    }
    assert_eq!(r["mean_measure"], "sum of the normal stresses");
    assert_eq!(least["temperature"], 400.0);
}
