//! F-1271 (ADR 1313, amendment 2): the case key `solver.wall_loads.stress`. It is `Simulation::set_wall_stress`, bit for bit (KS), reaches
//! the wall of `[cosim]` (KC), stays out of the hash and the written text at its default (KH), and is refused at the key where
//! the setter is refused (KV).

use rcfd_api::case::Case;
use rcfd_api::cosim_case::fluid_from_case;
use rcfd_api::postproc::wall_arrays;
use rcfd_api::sim::Simulation;
use rcfd_fv::sixdof::WallStress;

const KEY: &str = "wall_loads.stress = \"wall_velocity\"\n";
const SPIN: &str = "velocity = \"moving_wall\"\nwall_rotation_rate = 1.0\nwall_velocity_projection = \"tangential\"";
const REST: &str = "velocity = \"fixed\"";
const REPORTS: &str = "[reports.torque]\ntype = \"moment\"\npatch = \"cylinder\"\ndirection = [0.0, 0.0, 1.0]\n[reports.drag]\ntype = \"force\"\npatch = \"cylinder\"\ndirection = [0.6, 0.8, 0.0]\n";
const SECOND: &str = "[reports.second]\ntype = \"force\"\npatch = \"cylinder\"\ncomponent = \"total_second_order\"\ndirection = [0.6, 0.8, 0.0]\n";
const START: &str = "[initial]\nvelocity_expression_x = \"1 [1/s] * y\"\nvelocity_expression_y = \"0.3 [1/s] * x\"\n";
const BODY: &str = "[dynamic_mesh]\nenabled = true\nmotion = \"six_dof\"\nmoving_patches = [\"cylinder\"]\ndeformation = \"rigid\"\nrest_patches = [\"farfield\"]\n[dynamic_mesh.six_dof]\nmass = 1.0\ninertia = [1.0, 1.0, 1.0]\ntranslation_locked = [true, true, true]\nrotation = \"free\"\nangular_velocity = [0.0, 0.0, 1.0]\n";
const COSIM: &str = "[cosim]\npatch = \"cylinder\"\nfixed_patches = [\"farfield\"]\n";

/// A coarse ring `1 <= r <= 2`: the inner wall `inner`, the lines `solver` of `[solver]`, the tables `tables`.
fn text(inner: &str, solver: &str, tables: &str) -> String {
    format!(
        "[mesh]\ngenerator = \"cylinder_ogrid\"\nnx = 24\nny = 6\nr_in = 1.0\nr_out = 2.0\ndepth = 0.1\n[physics]\nnu = 1.0\n[boundaries.cylinder]\n{inner}\n[boundaries.farfield]\nvelocity = \"fixed\"\n[solver]\nconvection = \"central\"\n{solver}{tables}"
    )
}

const PIMPLE: &str = "algorithm = \"pimple\"\ndt = 0.005\nend_time = 1.0\n";

/// The bits of the velocity, the reports, the wall shear and y+, and the body after 5 steps, and the choice the run holds.
fn bits(text: &str, set: bool) -> (WallStress, Vec<u64>, Vec<u64>) {
    let mut s = Simulation::new(&Case::parse_toml(text).unwrap_or_else(|e| panic!("{e:?}"))).unwrap();
    if set {
        s.set_wall_stress(WallStress::WallVelocity).unwrap();
    }
    s.run(5);
    assert!(s.failure().is_none(), "{:?}", s.failure());
    if let Some(p) = s.pimple_solver() {
        assert_eq!(p.settings.wall_stress, s.wall_stress());
    }
    let mut loads: Vec<f64> = s.report_values().into_iter().map(|(_, r)| r.unwrap().value).collect();
    let (tau, y_plus) = wall_arrays(&s, "cylinder").unwrap();
    loads.extend(tau.iter().flatten().copied().chain(y_plus));
    if let Some(b) = s.dynamic_body() {
        loads.extend(b.state.w);
    }
    let of = |v: &mut dyn Iterator<Item = f64>| v.map(f64::to_bits).collect();
    let flow = of(&mut s.velocity().values.iter().flatten().copied());
    (s.wall_stress(), of(&mut loads.into_iter()), flow)
}

/// KS: steady, transient, and with a body that follows its load.
#[test]
fn the_key_is_the_setter() {
    let steady = "algorithm = \"simplec\"\n";
    for (what, inner, solver, tables, follows) in [
        ("steady", SPIN, steady, format!("{START}{REPORTS}{SECOND}"), false),
        ("transient", SPIN, PIMPLE, format!("{START}{REPORTS}{SECOND}"), false),
        ("body", REST, PIMPLE, format!("{REPORTS}{BODY}"), true),
    ] {
        let run = |key: &str, set: bool| bits(&text(inner, &format!("{solver}{key}"), &tables), set);
        let (key, set, base) = (run(KEY, false), run("", true), run("", false));
        assert_eq!(key.0, WallStress::WallVelocity, "{what}");
        assert_eq!(base.0, WallStress::OwnerCell, "{what}");
        assert!(key == set, "{what}: the key and the setter differ");
        assert!(key.1 != base.1, "{what}: the key acts on the loads");
        assert_eq!(
            key.2 != base.2,
            follows,
            "{what}: the flow changes only with a body that follows its load"
        );
    }
}

/// KH: without the key, and with it stated at its default, the hash and the written text are the same; not at the other value.
#[test]
fn the_default_stays_out_of_the_hash_and_the_text() {
    let of = |key: &str| {
        let c = Case::parse_toml(&text(SPIN, &format!("{PIMPLE}{key}"), REPORTS)).unwrap();
        (c.tree.content_hash(), c.to_toml())
    };
    let without = of("");
    assert!(!without.1.contains("wall_loads"));
    assert!(of(&KEY.replace("wall_velocity", "owner_cell")) == without);
    let with = of(KEY);
    assert!(with.0 != without.0 && with.1.contains("wall_velocity"));
    // and the written text of the key is read back as the same case
    let again = Case::parse_toml(&with.1).unwrap();
    assert_eq!(again.tree.content_hash(), with.0);
}

#[test]
fn the_key_reaches_the_wall_of_a_coupling() {
    for (key, want) in [("", WallStress::OwnerCell), (KEY, WallStress::WallVelocity)] {
        let fluid = fluid_from_case(&Case::parse_toml(&text(REST, &format!("{PIMPLE}{key}"), COSIM)).unwrap())
            .unwrap_or_else(|e| panic!("{e:?}"));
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
