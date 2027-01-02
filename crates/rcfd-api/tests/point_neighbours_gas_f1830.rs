//! F-1830, ADR 1886: `solver.linear_upwind_gradient` and `solver.velocity_correction` for a gas of variable density from a case
//! file. G2 the turbulence model takes the gradient, G3 a gas of almost one temperature against constant density, G4 the key left
//! out, G7 what is served and refused and SV320, G8 a flow with the limiter and both keys settles, G9 the heat through a wall, F3
//! the refusals of `face_flux`. Every case text is a `format!` template, so `rules_w19c` E2 does not evaluate it.

#[path = "../../rcfd-fv/tests/tetrahedra_box/mod.rs"]
mod tetrahedra_box;

use rcfd_api::case::{Case, Diagnostic};
use rcfd_api::rules::dynamic_setup_diagnostics;
use rcfd_api::sim::Simulation;
use rcfd_core::vec3::Vec3;
use rcfd_mesh::mesh::{BoundarySpec, Mesh, PatchKind};
use std::collections::BTreeSet;
use std::path::PathBuf;

/// The box of tetrahedra on disk, removed at the end of the test.
struct Folder(PathBuf);

impl Folder {
    fn new(name: &str) -> Self {
        Self::of(name, &tetrahedra_box::tetrahedra(6))
    }

    fn of(name: &str, mesh: &Mesh) -> Self {
        let dir = std::env::temp_dir().join(format!("rcfd_f1830_{name}_{}", std::process::id()));
        rcfd_io::openfoam::write_dir(mesh, &dir).unwrap();
        Folder(dir)
    }
}

impl Drop for Folder {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

const WIDE: &str = "linear_upwind_gradient = \"point_neighbours\"\n";
const FLUX: &str = "velocity_correction = \"face_flux\"\n";
const BOUNDS: &str = "linear_upwind_limiter = \"barth_jespersen\"\n";
const NU: f64 = 0.02;
const RHO: f64 = 1.2;

/// Flow of speed 1 through a unit box past two walls, `ymin` at `hot` K, the gas enters at 300 K. `gas`: lines of `[fluid]`,
/// empty for constant density.
struct Flow<'a> {
    gas: &'a str,
    hot: f64,
    solver: String,
    tables: &'a str,
}

impl Flow<'_> {
    fn text(&self, f: &Folder) -> String {
        let warm = |t: f64| match self.gas {
            "" => String::new(),
            _ => format!("temperature = \"fixed\"\ntemperature_value = {t:?}\n"),
        };
        let fluid = match self.gas {
            "" => String::new(),
            lines => format!(
                "[energy]\nenabled = true\n[fluid]\ndensity = \"ideal_gas\"\nviscosity = {:?}\ngas_constant = 287.0\n\
                 reference_pressure = {:?}\n{lines}\n",
                NU * RHO,
                287.0 * 300.0 * RHO
            ),
        };
        let inlet = if self.tables.contains("[turbulence]") {
            "turbulence_intensity = 0.05\nturbulence_length = 0.1\n"
        } else {
            ""
        };
        // the absolute pressure at the start and at the outlet of a compressible gas
        let level = if self.gas.contains("compressible") {
            287.0 * 300.0 * RHO
        } else {
            0.0
        };
        let start = match self.gas {
            "" => String::new(),
            _ => format!("temperature = 300.0\npressure = {level:?}\n"),
        };
        format!(
            "[mesh]\nsource = \"file\"\nfile = {:?}\n[physics]\nnu = {NU:?}\nrho = {RHO:?}\n\
             [initial]\nvelocity = [1.0, 0.0, 0.0]\n{start}{fluid}\
             [boundaries.xmin]\nvelocity = \"fixed\"\nvelocity_value = [1.0, 0.0, 0.0]\n{inlet}{}\
             [boundaries.xmax]\nvelocity = \"zero_gradient\"\npressure = \"fixed\"\npressure_value = {level:?}\n\
             [boundaries.ymin]\nvelocity = \"fixed\"\n{}[boundaries.zmin]\nvelocity = \"fixed\"\n{}\
             [boundaries.ymax]\nvelocity = \"symmetry\"\n[boundaries.zmax]\nvelocity = \"symmetry\"\n\
             [solver]\nalpha_u = 0.8\n{}{}\n",
            f.0.to_string_lossy(),
            warm(300.0),
            warm(self.hot),
            warm(300.0),
            self.solver,
            self.tables
        )
    }
}

fn steady(extra: &str, iterations: usize) -> String {
    format!(
        "algorithm = \"simplec\"\nconvection = \"linear_upwind\"\nmax_iterations = {iterations}\ntolerance_u = 1e-8\n\
         tolerance_p = 1e-8\n{extra}"
    )
}

fn build(text: &str) -> Result<Simulation, Vec<Diagnostic>> {
    Simulation::new(&Case::parse_toml(text)?)
}

fn run(text: &str) -> Simulation {
    let mut s = build(text).unwrap_or_else(|e| panic!("{e:?}\n{text}"));
    let mut end = [f64::NAN; 2];
    while !s.is_done() {
        let step = s.step();
        end = [step.res_u, step.res_p];
    }
    println!("{} iterations, residuals {:.1e} {:.1e}", s.iteration(), end[0], end[1]);
    assert!(s.failure().is_none(), "{:?}", s.failure());
    s
}

fn velocity(s: &Simulation) -> Vec<f64> {
    ["ux", "uy", "uz"].iter().flat_map(|n| s.field(n).unwrap()).collect()
}

/// The largest difference against the largest value.
fn apart(a: &[f64], b: &[f64]) -> f64 {
    let size = b.iter().fold(0.0f64, |m, v| m.max(v.abs()));
    a.iter().zip(b).fold(0.0f64, |m, (x, y)| m.max((x - y).abs())) / size
}

/// G2: momentum, energy and density with upwind, so that only k and omega can take the gradient. Two iterations: omega runs away
/// here from the third on (F-1617).
#[test]
fn g2_k_and_omega_take_the_gradient() {
    let f = Folder::new("g2");
    let case = |key: &str| {
        let solver = steady(key, 2).replace("convection = \"linear_upwind\"", "convection = \"upwind\"");
        let flow = Flow {
            gas: "mode = \"low_mach\"\ndensity_scheme = \"upwind\"",
            hot: 310.0,
            solver,
            tables: "[turbulence]\nmodel = \"k_omega_sst\"\nconvection = \"linear_upwind\"\n",
        };
        run(&flow.text(&f))
    };
    let (a, b) = (case(WIDE), case(""));
    for name in ["k", "omega"] {
        let d = apart(&a.field(name).unwrap(), &b.field(name).unwrap());
        println!("G2 {name}: {d:.2e}");
        assert!(d > 1e-7, "{name}: {d:e}");
    }
}

/// G3.
#[test]
fn g3_a_gas_of_one_temperature_is_the_fluid_of_constant_density() {
    let f = Folder::new("g3");
    let case = |gas: &str, key: &str| {
        let flow = Flow {
            gas,
            hot: 300.01,
            solver: steady(key, 1500),
            tables: "",
        };
        let s = run(&flow.text(&f));
        assert!(s.iteration() < 1500, "not settled");
        velocity(&s)
    };
    let (gas, constant) = (case("mode = \"low_mach\"", WIDE), case("", WIDE));
    let key = apart(&constant, &case("", ""));
    let d = apart(&gas, &constant);
    println!("G3: gas against constant density {d:.2e}; the key changes constant density by {key:.2e}");
    assert!(d < 1e-3 && d < 0.1 * key, "{d:e} {key:e}");
}

/// G4: the key left out and its default are one.
#[test]
fn g4_the_default_changes_no_bit() {
    let f = Folder::new("g4");
    let case = |keys: &str| {
        let flow = Flow {
            gas: "mode = \"compressible\"",
            hot: 310.0,
            solver: steady(keys, 10),
            tables: "",
        };
        let s = run(&flow.text(&f));
        assert!(s.geom.point_fit.is_none());
        ["ux", "p", "T"].map(|n| s.field(n).unwrap().into_iter().map(f64::to_bits).collect::<Vec<_>>())
    };
    let said = "linear_upwind_gradient = \"face_neighbours\"\nvelocity_correction = \"gradient\"\n";
    assert_eq!(case(""), case(said));
}

/// G7 and F3: refused at the key, or served.
#[test]
fn g7_f3_what_is_served_and_what_is_refused() {
    let f = Folder::new("g7");
    let errors = |gas: &str, solver: String, tables: &str| {
        let text = Flow {
            gas,
            hot: 310.0,
            solver,
            tables,
        }
        .text(&f);
        let Err(all) = build(&text) else { return Vec::new() };
        all.into_iter().map(|d| (d.path, d.message)).collect::<Vec<_>>()
    };
    let in_time = |keys: &str| {
        format!("algorithm = \"pimple\"\nconvection = \"linear_upwind\"\ndt = 0.01\nend_time = 0.02\n{keys}")
    };
    for gas in ["mode = \"compressible\"", "mode = \"low_mach\""] {
        for solver in [
            steady(WIDE, 2),
            steady(&format!("{WIDE}{FLUX}{BOUNDS}"), 2),
            in_time(WIDE),
            steady(WIDE, 2).replace("\"linear_upwind\"", "\"upwind\""),
        ] {
            let found = errors(gas, solver, "");
            assert!(found.is_empty(), "{gas}: {found:?}");
        }
    }
    let at = |found: Vec<(String, String)>, key: &str, words: &str| {
        let hit = found.iter().find(|(path, _)| path == key);
        assert!(hit.is_some_and(|(_, m)| m.contains(words)), "{key}: {found:?}");
    };
    // no scheme of the case is linear_upwind
    let nothing = steady(WIDE, 2).replace("\"linear_upwind\"", "\"upwind\"");
    let found = errors("density_scheme = \"upwind\"", nothing, "");
    at(found, "solver.linear_upwind_gradient", "changes nothing without");
    let gas = "mode = \"low_mach\"";
    at(
        errors(gas, in_time(FLUX), ""),
        "solver.velocity_correction",
        "in a run in time is not supported",
    );
    let found = {
        let text = Flow {
            gas,
            hot: 310.0,
            solver: steady(FLUX, 2),
            tables: "",
        }
        .text(&f)
        .replace("[physics]\n", "[physics]\ngravity = [0.0, -9.81, 0.0]\n");
        let all = build(&text).map(|_| ()).expect_err("gravity");
        all.into_iter().map(|d| (d.path, d.message)).collect()
    };
    at(found, "solver.velocity_correction", "with physics.gravity");
}

/// G7: the warning.
#[test]
fn g7_the_warning_names_the_key_for_a_gas() {
    let f = Folder::new("sv320");
    let found = |keys: &str| {
        let flow = Flow {
            gas: "mode = \"compressible\"",
            hot: 310.0,
            solver: steady(keys, 2),
            tables: "",
        };
        let d = dynamic_setup_diagnostics(&build(&flow.text(&f)).unwrap());
        d.into_iter().any(|d| d.id == "SV320")
    };
    assert!(found(""));
    assert!(!found(WIDE));
}

/// G8.
#[test]
fn g8_a_gas_flow_with_the_limiter_and_both_keys_settles() {
    let f = Folder::new("g8");
    let flow = Flow {
        gas: "mode = \"compressible\"",
        hot: 330.0,
        solver: steady(&format!("{WIDE}{FLUX}{BOUNDS}"), 2000).replace("1e-8", "1e-6"),
        tables: "",
    };
    assert!(
        run(&flow.text(&f)).iteration() < 2000,
        "G8: the residuals stay above 1e-6"
    );
}

/// A box 4 by 0.5 by `depth` of `n` bricks a side, or the same with every brick cut into six tetrahedra and the inner points shifted.
fn slab(n: [usize; 3], depth: f64, cut: bool) -> Mesh {
    let size = [4.0, 0.5, depth];
    let id = |p: [usize; 3]| p[0] + (n[0] + 1) * (p[1] + (n[1] + 1) * p[2]);
    let of = |q: usize| {
        [
            q % (n[0] + 1),
            q / (n[0] + 1) % (n[1] + 1),
            q / ((n[0] + 1) * (n[1] + 1)),
        ]
    };
    let points: Vec<Vec3> = (0..(n[0] + 1) * (n[1] + 1) * (n[2] + 1))
        .map(|q| {
            let at = of(q);
            let inner = cut && (0..3).all(|d| at[d] > 0 && at[d] < n[d]);
            [0, 1, 2].map(|d| {
                let shift = if inner {
                    0.12 * ((7 * q + 13 * d) as f64).sin()
                } else {
                    0.0
                };
                size[d] / n[d] as f64 * (at[d] as f64 + shift)
            })
        })
        .collect();
    let mut cells: Vec<Vec<Vec<usize>>> = Vec::new();
    for q in 0..n[0] * n[1] * n[2] {
        let at = [q % n[0], q / n[0] % n[1], q / (n[0] * n[1])];
        if cut {
            for order in [[0, 1, 2], [0, 2, 1], [1, 0, 2], [1, 2, 0], [2, 0, 1], [2, 1, 0]] {
                let (mut p, mut v) = (at, vec![id(at)]);
                for d in order {
                    p[d] += 1;
                    v.push(id(p));
                }
                let side = |out: usize| (0..4).filter(|&i| i != out).map(|i| v[i]).collect();
                cells.push((0..4).map(side).collect());
            }
        } else {
            let corner = |k: usize| id([at[0] + (k & 1), at[1] + (k >> 1 & 1), at[2] + (k >> 2)]);
            let quads = [
                [0, 2, 6, 4],
                [1, 3, 7, 5],
                [0, 1, 5, 4],
                [2, 3, 7, 6],
                [0, 1, 3, 2],
                [4, 5, 7, 6],
            ];
            cells.push(quads.iter().map(|f| f.map(corner).to_vec()).collect());
        }
    }
    let names = ["xmin", "xmax", "ymin", "ymax", "zmin", "zmax"];
    let on = |side: usize, p: usize| of(p)[side / 2] == if side % 2 == 0 { 0 } else { n[side / 2] };
    let sides: Vec<BoundarySpec> = (0..6)
        .map(|side| {
            let faces: BTreeSet<Vec<usize>> = (cells.iter().flatten())
                .filter(|f| f.iter().all(|&p| on(side, p)))
                .cloned()
                .collect();
            BoundarySpec {
                name: names[side].into(),
                kind: PatchKind::Wall,
                faces: faces.into_iter().collect(),
            }
        })
        .collect();
    Mesh::from_cell_faces(points, &cells, &sides).unwrap()
}

/// G9: turbulent gas along a wall half as warm again, Reynolds number 50000 with the hydraulic diameter.
#[test]
fn g9_the_heat_through_a_wall_comes_nearer_to_that_of_fine_bricks() {
    let heat = |name: &str, n: [usize; 3], depth: f64, cut: bool, keys: &str| {
        let f = Folder::of(name, &slab(n, depth, cut));
        let sides: String = ["ymax", "zmin", "zmax"]
            .iter()
            .map(|s| format!("[boundaries.{s}]\nvelocity = \"symmetry\"\n"))
            .collect();
        let text = format!(
            "[mesh]\nsource = \"file\"\nfile = {:?}\n[energy]\nenabled = true\n\
             [fluid]\ndensity = \"ideal_gas\"\nmode = \"low_mach\"\ngas_constant = 1.0\nviscosity = 6e-5\nreference_pressure = 3.0\n\
             [initial]\nvelocity = [1.0, 0.0, 0.0]\ntemperature = 2.0\n[turbulence]\nmodel = \"k_omega_sst\"\nrelax = 0.6\n\
             [boundaries.xmin]\nvelocity = \"fixed\"\nvelocity_value = [1.0, 0.0, 0.0]\ntemperature = \"fixed\"\n\
             temperature_value = 2.0\nturbulence_spec = \"intensity_viscosity_ratio\"\nturbulence_intensity = 0.05\n\
             turbulence_viscosity_ratio = 10.0\n[boundaries.xmax]\nvelocity = \"zero_gradient\"\npressure = \"fixed\"\n\
             [boundaries.ymin]\nvelocity = \"fixed\"\ntemperature = \"fixed\"\ntemperature_value = 3.0\n{sides}\
             [solver]\nalpha_u = 0.8\n{}[reports.heat]\ntype = \"heat_flow\"\npatch = \"ymin\"\n",
            f.0.to_string_lossy(),
            steady(keys, 1500).replace("1e-8", "1e-7"),
        );
        let s = run(&text);
        assert!(s.iteration() < 1500, "{name}: not settled");
        let (_, value) = s.report_values().into_iter().find(|(n, _)| n == "heat").unwrap();
        let heat = value.unwrap().value / depth;
        println!("G9 {name}: {heat:.5}");
        heat
    };
    let fine = heat("g9_fine", [128, 16, 1], 0.03125, false, "");
    let old = heat("g9_old", [32, 4, 2], 0.25, true, "");
    let new = heat("g9_new", [32, 4, 2], 0.25, true, &format!("{WIDE}{FLUX}"));
    let off = [old, new].map(|q| (q / fine - 1.0).abs());
    println!("G9: off by {:.3} with the old keys, {:.3} with the new", off[0], off[1]);
    assert!(off[1] <= 0.5 * off[0], "{off:?}");
}
