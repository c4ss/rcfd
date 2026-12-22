//! F-1271 (ADR 1313, amendment 1): the case key `solver.wall_loads.stress`. It is `Simulation::set_wall_stress`, bit for bit, reaches
//! the wall of `[cosim]`, and is refused at the key where no load reads it.

use rcfd_api::case::Case;
use rcfd_api::cosim_case::fluid_from_case;
use rcfd_api::sim::Simulation;
use rcfd_fv::sixdof::WallStress;

const KEY: &str = "wall_loads.stress = \"wall_velocity\"\n";

fn text(key: &str, cosim: bool) -> String {
    let (inner, table) = if cosim {
        (
            "velocity = \"fixed\"",
            "[cosim]\npatch = \"cylinder\"\nfixed_patches = [\"farfield\"]\n",
        )
    } else {
        (
            "velocity = \"moving_wall\"\nwall_rotation_rate = 1.0\nwall_velocity_projection = \"tangential\"",
            "[reports.torque]\ntype = \"moment\"\npatch = \"cylinder\"\ndirection = [0.0, 0.0, 1.0]\n",
        )
    };
    format!(
        "[mesh]\ngenerator = \"cylinder_ogrid\"\nnx = 24\nny = 6\nr_in = 1.0\nr_out = 2.0\ndepth = 0.1\n[physics]\nnu = 1.0\n[boundaries.cylinder]\n{inner}\n[boundaries.farfield]\nvelocity = \"fixed\"\n[solver]\nalgorithm = \"pimple\"\nconvection = \"central\"\ndt = 0.02\nend_time = 1.0\n{key}{table}"
    )
}

#[test]
fn the_key_is_the_setter() {
    let run = |key: &str, set: bool| {
        let mut s = Simulation::new(&Case::parse_toml(&text(key, false)).unwrap()).unwrap();
        if set {
            s.set_wall_stress(WallStress::WallVelocity).unwrap();
        }
        s.run(3);
        let settings = s.pimple_solver().unwrap().settings.wall_stress;
        assert_eq!(settings, s.wall_stress());
        let torque = s.report_values().remove(0).1.unwrap().value;
        (s.wall_stress(), torque.to_bits())
    };
    let (key, set, base) = (run(KEY, false), run("", true), run("", false));
    assert_eq!(key, set);
    assert_eq!(base.0, WallStress::OwnerCell);
    assert_ne!(key.1, base.1);
}

#[test]
fn the_key_reaches_the_wall_of_a_coupling() {
    for (key, want) in [("", WallStress::OwnerCell), (KEY, WallStress::WallVelocity)] {
        let fluid = fluid_from_case(&Case::parse_toml(&text(key, true)).unwrap()).unwrap_or_else(|e| panic!("{e:?}"));
        assert_eq!(fluid.wall_stress, want);
    }
}

#[test]
fn the_key_is_refused_where_no_load_reads_it() {
    for (table, what) in [
        ("[multiphase]\nenabled = true\n", "multiphase"),
        ("algorithm = \"compressible\"\n", "compressible"),
        ("[fluid]\ndensity = \"ideal_gas\"\n", "variable-density"),
    ] {
        let at = |key: &str| {
            let text = format!("[mesh]\ngenerator = \"box_2d\"\n[solver]\n{key}{table}");
            let found = Case::parse_toml(&text).map_or_else(|e| e, |c| c.semantic_errors());
            found.into_iter().find(|d| d.path == "solver.wall_loads.stress")
        };
        let refused = at(KEY);
        assert!(
            refused.as_ref().is_some_and(|d| d.message.contains(what)),
            "{what}: {refused:?}"
        );
        assert!(at("").is_none());
    }
    assert!(Case::parse_toml(&format!("[solver]\n{}", KEY.replace("wall_velocity", "points"))).is_err());
}
