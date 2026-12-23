//! F-1293 (ADR 1357 amendment 1, W3): `rcfd run` says at its start that a sliding sector with `sector_as_annulus = true` is not the
//! full annulus when k-omega SST keeps the default diffusivity on the seams (`SV304`), and does not with `pair`.

use serde_json::Value;
use std::process::Command;

/// The right set-up; the run that must warn leaves [`PAIR`] out (ADR 1357 amendment 2).
const CASE: &str = r#"[mesh]
generator = "annulus_3d_sector_cylindrical_interface"
sector_angle = 60.0
nx = 24
nx_right = 20
ny = 8
ny_right = 8
nz = 1
nz_right = 1
r_in = 1.0
r_interface = 1.5
r_out = 2.0
lz = 0.1
[mesh.sliding]
angular_velocity = 1.0
sector_as_annulus = true
[physics]
nu = 0.01
[turbulence]
model = "k_omega_sst"
k_initial = 0.01
omega_initial = 5.0
[turbulence.periodic_seam]
diffusivity = "pair"
[boundaries.inner]
velocity = "fixed"
[boundaries.outer]
velocity = "fixed"
[boundaries.zmin]
velocity = "symmetry"
[boundaries.zmax]
velocity = "symmetry"
[solver]
algorithm = "pimple"
periodic_partner = "implicit"
convection = "central"
dt = 0.005
end_time = 0.01
"#;

/// The two lines of [`CASE`] without which the sector is not the annulus.
const PAIR: &str = "[turbulence.periodic_seam]\ndiffusivity = \"pair\"\n";

/// The events of the run as `event` or `event:rule`, and what it prints beside them.
fn run(name: &str, text: &str) -> (Vec<String>, String) {
    let d = std::env::temp_dir().join(format!("rcfd_f1293_{}_{name}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    let (case, out) = (d.join("case.toml"), d.join("out"));
    std::fs::write(&case, text).unwrap();
    let o = Command::new(env!("CARGO_BIN_EXE_rcfd"))
        .arg("run")
        .arg(&case)
        .args(["--status-json", "--status-every", "1", "--out"])
        .arg(&out)
        .output()
        .unwrap();
    let said = String::from_utf8_lossy(&o.stderr).to_string();
    assert_eq!(o.status.code(), Some(0), "W3 {name}: {said}");
    let kinds = String::from_utf8_lossy(&o.stdout)
        .lines()
        .filter_map(|l| serde_json::from_str::<Value>(l).ok())
        .map(|e| {
            let rule = e["rule"].as_str().map_or(String::new(), |r| format!(":{r}"));
            format!("{}{rule}", e["event"].as_str().unwrap_or(""))
        })
        .collect();
    let _ = std::fs::remove_dir_all(&d);
    (kinds, said)
}

#[test]
fn w3_the_run_warns_at_its_start() {
    assert_eq!(CASE.matches(PAIR).count(), 1);
    let (events, said) = run("default", &CASE.replace(PAIR, ""));
    println!("W3: {events:?}\n{said}");
    let at = |k: &str| events.iter().position(|e| e == k);
    let (warning, first) = (at("warning:SV304"), at("iteration"));
    assert!(
        warning.is_some() && first.is_some() && warning < first,
        "W3: {events:?}"
    );
    let line = said.lines().find(|l| l.contains("SV304")).expect("W3: no line");
    assert!(line.contains("turbulence.periodic_seam.diffusivity"), "W3: {line}");
    let (events, said) = run("pair", CASE);
    assert!(
        !events.iter().any(|e| e.contains("SV304")) && !said.contains("SV304"),
        "W3 with pair: {events:?} {said}"
    );
}
