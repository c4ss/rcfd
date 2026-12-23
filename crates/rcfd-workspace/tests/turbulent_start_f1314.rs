// ADR 1383: the record of this file, the primary ADR of its tests.
//! F-1314 (ADR 1383), row P4: a condition of the design loop on the runner starts cold when the restart file of the run before it
//! holds the state of a turbulence model, as it did before such files existed.

use rcfd_api::case::Case;
use rcfd_api::sim::Simulation;
use rcfd_workspace::design::{start_from, StartFrom};
use rcfd_workspace::templates::LID_DRIVEN_CAVITY;
use std::path::Path;

#[test]
fn p4_a_turbulent_restart_file_is_no_warm_start() {
    let d = std::env::temp_dir().join(format!("rcfd_f1314_start_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    let model = "\n[turbulence]\nmodel = \"k_omega_sst\"\nk_initial = 0.01\nomega_initial = 10.0\n";
    let lid = "[boundaries.lid]\nturbulence_length = 0.07";
    let turbulent = LID_DRIVEN_CAVITY.replace("[boundaries.lid]", lid) + model;
    for (text, cold) in [(LID_DRIVEN_CAVITY.to_string(), false), (turbulent, true)] {
        let case = Case::parse_toml_with(&text, Path::new("."), None).unwrap_or_else(|e| panic!("{e:?}"));
        let mut sim = Simulation::new(&case).unwrap_or_else(|e| panic!("{e:?}"));
        sim.step();
        let file = d.join("restart.rcfd");
        sim.save_restart(&file).unwrap();
        match start_from(&file, &case) {
            StartFrom::Continue { iteration } => assert!(!cold && iteration == 1, "{iteration}"),
            StartFrom::Cold(note) => {
                let note = note.unwrap_or_default();
                assert!(cold && note.contains("k_omega_sst"), "{note}");
            }
        }
    }
    std::fs::remove_dir_all(&d).unwrap();
}
