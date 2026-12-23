// ADR 1383: the record of this file, the primary ADR of its tests.
//! F-1314 (ADR 1383), row P2: a k-omega SST run that the runner stops after 12 steps and continues (`continue_from`, what the MCP
//! tool `start_run` submits) ends with the last residual line and the restart file of a run of 24 steps. The solver binary is
//! `rcfd` beside `rcfd-runner`.

use rcfd_runner::client::Client;
use rcfd_runner::records::{LaunchSettings, RunSettings, RunState};
use rcfd_runner::store::RunTags;
use serde_json::json;
use std::path::Path;
use std::time::Duration;

const RUNNER: &str = env!("CARGO_BIN_EXE_rcfd-runner");

const CASE: &str = r#"[mesh]
generator = "annulus_3d_sector_cylindrical_interface"
nx = 24
ny = 6
nx_right = 20
ny_right = 6
sector_angle = 60.0
nz = 3
nz_right = 3
r_in = 1.0
r_interface = 1.5
r_out = 2.0
lz = 0.5
[physics]
nu = 2e-4
[initial]
velocity = [0.0, 0.0, 1.0]
[turbulence]
model = "k_omega_sst"
k_initial = 0.01
omega_initial = 10.0
[boundaries.inner]
velocity = "fixed"
[boundaries.outer]
velocity = "fixed"
[boundaries.zmin]
velocity = "fixed"
velocity_value = [0.0, 0.0, 1.0]
turbulence_length = 0.05
[boundaries.zmax]
velocity = "zero_gradient"
pressure = "fixed"
[sources.frame]
type = "rotating_frame"
rotation_axis = [0.0, 0.0, 1.0]
angular_velocity = 0.5
centrifugal = true
[solver]
algorithm = "simplec"
convection = "upwind"
max_iterations = 400
"#;

#[test]
fn p2_the_runner_continues_a_turbulent_run() {
    let rcfd = Path::new(RUNNER).with_file_name(format!("rcfd{}", std::env::consts::EXE_SUFFIX));
    assert!(rcfd.is_file(), "{} missing (cargo build -p rcfd-cli)", rcfd.display());
    let dir = std::env::temp_dir().join(format!("rcfd_f1314_runner_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(dir.join("cases")).unwrap();
    std::fs::create_dir_all(dir.join(".rcfd")).unwrap();
    std::fs::write(dir.join("cases/sector.toml"), CASE).unwrap();
    let config = json!({"max_runs": 1, "cpu_threads": 2, "mem_budget_mb": 100_000, "poll_ms": 100});
    std::fs::write(dir.join(".rcfd/runner-config.json"), config.to_string()).unwrap();
    let client = Client::new(&dir, RUNNER);
    let run = |n: u64, from: Option<&String>| -> String {
        let settings = RunSettings {
            mem_mb: Some(10),
            ..RunSettings::default()
        };
        let launch = LaunchSettings {
            continue_from: from.cloned(),
            max_steps: Some(n),
        };
        let case = dir.join("cases/sector.toml");
        let id = client
            .submit_with(&case, &settings, &launch, &RunTags::default())
            .unwrap();
        client.ensure_runner().unwrap();
        let st = client.wait(&id, Duration::from_secs(300)).unwrap();
        assert_eq!(st.state, RunState::Finished, "{id}");
        id
    };
    let half = run(12, None);
    let [two, one] = [run(12, Some(&half)), run(24, None)];
    let folder = |id: &str| dir.join("runs").join(id);
    let last = |id: &str| {
        let t = std::fs::read_to_string(folder(id).join("residuals.jsonl")).unwrap();
        t.lines().last().unwrap().to_string()
    };
    println!("P2: {}\nP2: {}", last(&two), last(&one));
    assert_eq!(last(&two), last(&one));
    let file = |id: &str| std::fs::read(folder(id).join("output/restart.rcfd")).unwrap();
    assert!(file(&two) == file(&one), "P2: the restart files differ");
    let _ = client.shutdown(Duration::from_secs(10));
    std::thread::sleep(Duration::from_millis(200));
    let _ = std::fs::remove_dir_all(&dir);
}
