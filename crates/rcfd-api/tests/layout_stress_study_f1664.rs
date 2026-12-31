//! F-1664 (ADR 1746, amendment 7): the study of a stress limit, steps P1 to P3. A layout, the static run on a mesh of its
//! smooth surface, and `[growth]` on that surface. It prints numbers for the rules of the study and holds nothing.

use rcfd_api::solid_case::{run_solid_case_any, CaseRun, SolidOutcome};
use rcfd_fem::builders::upgrade_to_tet10;
use rcfd_fem::convert::from_tet_mesh;
use rcfd_fem::layout::{Grid, Keep, Layout, LoadCase, Options, Problem};
use rcfd_io::named_surface;
use rcfd_io::native_mesh::{write_file, NativeMesh};
use rcfd_mesh::surface::TriSurface;
use rcfd_mesh::surface_remesh::{remesh, SizeField};
use rcfd_mesh::surface_volume::VolumeOptions;
use rcfd_mesh::tetmesh::tetrahedralize;
use rcfd_post::solid_output::solid_fields;
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::time::Instant;

const MM: f64 = 1.0e-3;

/// A line that is there also if the test reaches its time limit: the test harness holds back what `println!` writes.
macro_rules! say {
    ($($t:tt)*) => {{
        use std::io::Write;
        let _ = writeln!(std::io::stderr(), $($t)*);
    }};
}

const STEEL: &str = "[materials.steel]\nyoungs_modulus = \"200 GPa\"\npoisson_ratio = 0.3\n";
const LAYOUT: &str = "[layout]\nvolume_share = 0.4\nsmallest_wall = \"4 mm\"\nrounds = 60\n";

fn scratch(name: &str) -> PathBuf {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join("f1664-study").join(name);
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

fn run(dir: &Path, name: &str, text: &str) -> CaseRun {
    let file = dir.join(format!("{name}.toml"));
    std::fs::write(&file, text).unwrap();
    run_solid_case_any(&file, None).unwrap_or_else(|d| panic!("{name}: {d:?}\n{text}"))
}

/// The static case on a mesh of the part; the layout and this one name the sets alike.
fn on_mesh(mesh: &str, held: &str, force: &str, vtu: &str) -> String {
    format!(
        "[mesh]\nsource = \"file\"\nfile = \"{mesh}\"\n\n{STEEL}\n[constraints.hold]\nset = \"{held}\"\ncomponents = [\"x\", \"y\", \
         \"z\"]\n\n[loads.end]\nkind = \"surface_force\"\nset = \"load\"\nforce = {force}\n\n[output]\nvtu = \"{vtu}.vtu\"\nreport = \
         \"{vtu}.json\"\n"
    )
}

/// `J`, the largest von Mises stress away from the hold and the load, and the stress that 0.1 % of the nodes exceed.
fn judge(dir: &Path, name: &str, text: &str, held: &str) -> (f64, f64, f64) {
    let clock = Instant::now();
    let CaseRun::Solid(r) = run(dir, name, text) else {
        panic!("{name}: not a static run");
    };
    let SolidOutcome::Static { result, .. } = &r.outcome else {
        panic!("{name}: not a static run");
    };
    let model = &r.setup.model;
    let mesh = model.mesh();
    let f = rcfd_fem::loads::nodal_load_vector(model, &[]).unwrap();
    let j: f64 = f.iter().zip(result.displacement_values()).map(|(f, u)| f * u).sum();
    let fields = solid_fields(model, result).unwrap();
    let ends: Vec<[f64; 3]> = [held, "load"]
        .iter()
        .flat_map(|s| mesh.node_set(s).unwrap())
        .map(|&n| mesh.nodes()[n])
        .collect();
    let near = |p: &[f64; 3]| {
        let far = |q: &[f64; 3]| (0..3).map(|a| (p[a] - q[a]).powi(2)).sum::<f64>() > (3.0 * MM).powi(2);
        !ends.iter().all(far)
    };
    let mut stress: Vec<(f64, usize)> = (0..mesh.nodes().len())
        .filter(|&n| fields.von_mises[n].is_finite() && !near(&mesh.nodes()[n]))
        .map(|n| (fields.von_mises[n], n))
        .collect();
    stress.sort_by(|a, b| b.0.total_cmp(&a.0));
    let (peak, at) = stress[0];
    let most = stress[stress.len() / 1000].0;
    say!(
        "P {name}: J {j:.4e} J, peak {:.2} MPa at {:.2?} mm, 0.1 % above {:.2} MPa, {} nodes, {:.0} s",
        peak / 1e6,
        mesh.nodes()[at].map(|x| x / MM),
        most / 1e6,
        mesh.nodes().len(),
        clock.elapsed().as_secs_f64()
    );
    (j, peak, most)
}

/// A mesh of Tet10 of the surface file, with edges of `edge` cells.
fn mesh_of(dir: &Path, edge: f64, name: &str) {
    let read = named_surface::read_file(dir.join("part.stl")).unwrap().unwrap();
    mesh_surface(dir, &read.surface, &read.patch_names(), edge, name);
}

fn mesh_surface(dir: &Path, surface: &TriSurface, names: &BTreeMap<u32, String>, edge: f64, name: &str) {
    // as `build_mesh` does it
    let opt = VolumeOptions::new(SizeField::Uniform(edge * MM));
    let (surface, _) = remesh(surface, &opt.size, &opt.remesh).unwrap();
    let tets = tetrahedralize(&surface, &opt.tet).unwrap();
    let solid = upgrade_to_tet10(&from_tet_mesh(&tets, names).unwrap()).unwrap().0;
    let file = NativeMesh {
        solid: Some(solid),
        ..NativeMesh::default()
    };
    write_file(dir.join(name), &file).unwrap();
}

/// P1 and P2 of one case.
fn study(name: &str, block: &str, held: &str, force: &str) {
    let dir = scratch(name);
    let text = format!("{block}\n{STEEL}\n{LAYOUT}\n[output]\nsurface = \"part.stl\"\n");
    let clock = Instant::now();
    let CaseRun::Layout(r) = run(&dir, "layout", &text) else {
        panic!("not a layout");
    };
    let l = &r.report["layout"];
    say!(
        "P {name}: layout J {:.4e} J, volume {:.4e} m^3, surface {} triangles, {:.0} s",
        l["weighted_compliance"].as_f64().unwrap(),
        l["volume"].as_f64().unwrap(),
        l["surface"]["triangles"],
        clock.elapsed().as_secs_f64()
    );
    say!("P {name}: {}", r.report["warnings"]);

    mesh_of(&dir, 1.0, "coarse.rcfdmesh");
    mesh_of(&dir, 0.7, "fine.rcfdmesh");
    let coarse = judge(
        &dir,
        "p1-coarse",
        &on_mesh("coarse.rcfdmesh", held, force, "p1-coarse"),
        held,
    );
    let fine = judge(&dir, "p1-fine", &on_mesh("fine.rcfdmesh", held, force, "p1-fine"), held);
    say!(
        "P {name}: P1 noise {:.3} of the peak, {:.3} of the 0.1 % stress",
        (coarse.1 / fine.1 - 1.0).abs(),
        (coarse.2 / fine.2 - 1.0).abs()
    );

    let clock = Instant::now();
    let growth = format!(
        "{}\n[growth]\nsurface = \"free\"\nkeep_volume = true\nrounds = 15\nstay = [\"{held}\", \"load\"]\n",
        on_mesh("coarse.rcfdmesh", held, force, "growth")
    );
    let file = dir.join("p2.toml");
    std::fs::write(&file, &growth).unwrap();
    match run_solid_case_any(&file, None) {
        Ok(CaseRun::Growth(g)) => {
            let g = &g.report["growth"];
            say!(
                "P {name}: P2 ended {} after {:.0} s, volume {}, move {}",
                g["ended"],
                clock.elapsed().as_secs_f64(),
                g["volume"],
                g["largest_move"]
            );
            let after = judge(
                &dir,
                "p2-grown",
                &on_mesh("growth.rcfdmesh", held, force, "p2-grown"),
                held,
            );
            say!(
                "P {name}: P2 peak over that of P1 {:.3}, 0.1 % stress {:.3}, J {:.3}",
                after.1 / coarse.1,
                after.2 / coarse.2,
                after.0 / coarse.0
            );
        }
        Ok(_) => panic!("not a growing surface"),
        Err(d) => say!("P {name}: P2 refused: {d:?}"),
    }
}

#[test]
#[ignore = "a study of ADR 1746 amendment 7, run by hand"]
fn p1_p2_an_l_shaped_bracket() {
    let block = r#"
[mesh]
lengths = ["48 mm", "48 mm", "8 mm"]
divisions = [48, 48, 8]

[node_sets.hold]
box_min = [-0.0001, 0.0479, -0.0001]
box_max = [0.0201, 0.0481, 0.0081]

[node_sets.load]
box_min = [0.0479, 0.0119, -0.0001]
box_max = [0.0481, 0.0161, 0.0081]

[constraints.hold]
set = "hold"
components = ["x", "y", "z"]

[layout.forces.end]
set = "load"
force = [0.0, "-1 kN", 0.0]

[layout.empty.corner]
by = "box"
box_min = [0.020, 0.020, -1.0]
box_max = [1.0, 1.0, 1.0]
"#;
    study("bracket", block, "hold", "[0.0, \"-1 kN\", 0.0]");
}

#[test]
#[ignore = "a study of ADR 1746 amendment 7, run by hand"]
fn p1_p2_a_bracket_on_a_bolt() {
    let block = r#"
[mesh]
lengths = ["48 mm", "24 mm", "8 mm"]
divisions = [48, 24, 8]

[node_sets.hold]
by = "radius_band"
origin = [0.010, 0.012, 0.0]
axis = [0, 0, 1]
r_min = "4 mm"
r_max = "5.2 mm"

[node_sets.load]
box_min = [0.0479, 0.0099, -0.0001]
box_max = [0.0481, 0.0141, 0.0081]

[constraints.hold]
set = "hold"
components = ["x", "y", "z"]

[layout.forces.end]
set = "load"
force = [0.0, "-1 kN", 0.0]

[layout.empty.bolt]
by = "cylinder"
origin = [0.010, 0.012, 0.0]
axis = [0, 0, 1]
radius = "4.5 mm"
"#;
    study("bolt", block, "hold", "[0.0, \"-1 kN\", 0.0]");
}

/// A part of P1 for the library, places in mm.
struct Part {
    n: [usize; 3],
    empty: fn([f64; 3]) -> bool,
    held: fn([f64; 3]) -> bool,
    loaded: fn([f64; 3]) -> bool,
}

/// P3: the part with the stress in its aim, with the weights 0, 0.3 and 1.
fn with_stress(name: &str, part: &Part) {
    let dir = scratch(&format!("{name}-p3"));
    let grid = Grid {
        n: part.n,
        cell: [MM; 3],
        origin: [0.0; 3],
    };
    let rule = |p: [f64; 3]| match (part.empty)(p.map(|x| x / MM)) {
        true => Keep::Empty,
        false => Keep::Design,
    };
    let nodes = |has: fn([f64; 3]) -> bool| -> Vec<usize> {
        (0..grid.nodes())
            .filter(|&n| has(grid.node_place(n).map(|x| x / MM)))
            .collect()
    };
    let sets = [
        ("hold".to_string(), nodes(part.held)),
        ("load".to_string(), nodes(part.loaded)),
    ];
    let mut held = vec![false; 3 * grid.nodes()];
    sets[0].1.iter().for_each(|&n| held[3 * n..3 * n + 3].fill(true));
    // as the case file spreads it: over the area of the nodes of the patch
    let mut force = vec![0.0; 3 * grid.nodes()];
    let share = |n: usize| {
        let at = grid.node_place(n);
        let ends = |a: usize| {
            sets[1].1.iter().any(|&m| grid.node_place(m)[a] < at[a] - 0.1 * MM) as u8
                + sets[1].1.iter().any(|&m| grid.node_place(m)[a] > at[a] + 0.1 * MM) as u8
        };
        0.25 * f64::from(ends(1)) * f64::from(ends(2))
    };
    let whole: f64 = sets[1].1.iter().map(|&n| share(n)).sum();
    sets[1]
        .1
        .iter()
        .for_each(|&n| force[3 * n + 1] = -1000.0 * share(n) / whole);
    let problem = Problem {
        grid,
        keep: (0..grid.cells()).map(|c| rule(grid.centre(c))).collect(),
        held,
        cases: vec![LoadCase { weight: 1.0, force }],
        youngs_modulus: 200.0e9,
        poisson_ratio: 0.3,
        volume_share: 0.4,
        smallest_wall: 4.0 * MM,
    };
    let options = Options {
        rounds: 60,
        ..Options::default()
    };
    let mut first: Option<[(f64, f64, f64); 2]> = None;
    for weight in [0.0, 0.3, 1.0] {
        let clock = Instant::now();
        let mut layout = Layout::new(problem.clone(), options).unwrap();
        if weight > 0.0 {
            layout = layout.with_stress(weight).unwrap();
        }
        let mut state = layout.start();
        for _ in 0..60 {
            layout.round(&mut state).unwrap();
        }
        let end = layout.finish(&state).unwrap();
        let s = layout.surface(&end.densities, &sets, Some(&rule)).unwrap();
        say!(
            "P {name} w {weight}: layout J {:.4e} J, share {:.4}, half {:.3}, change {:.1e}, carried {:?}, volume {:.4e} m^3, {:.0} s",
            end.part[0],
            end.volume_share,
            end.half_density,
            state.history[59].change,
            end.connected,
            s.volume,
            clock.elapsed().as_secs_f64()
        );
        let names: BTreeMap<u32, String> = (0u32..).zip(s.regions.iter().cloned()).collect();
        let runs = [(1.0, "coarse"), (0.7, "fine")].map(|(edge, which)| {
            let mesh = format!("w{weight}-{which}");
            mesh_surface(&dir, &s.surface, &names, edge, &format!("{mesh}.rcfdmesh"));
            let text = on_mesh(&format!("{mesh}.rcfdmesh"), "hold", "[0.0, \"-1 kN\", 0.0]", &mesh);
            judge(&dir, &format!("{name} w {weight} {which}"), &text, "hold")
        });
        let base = *first.get_or_insert(runs);
        for (which, (run, base)) in ["coarse", "fine"].into_iter().zip(runs.iter().zip(&base)) {
            say!(
                "P {name} w {weight} {which}: over w 0: peak {:.3}, 0.1 % stress {:.3}, J {:.3}",
                run.1 / base.1,
                run.2 / base.2,
                run.0 / base.0
            );
        }
    }
}

#[test]
#[ignore = "a study of ADR 1746 amendment 7, run by hand"]
fn p3_an_l_shaped_bracket() {
    let part = Part {
        n: [48, 48, 8],
        empty: |p| p[0] >= 20.0 && p[1] >= 20.0,
        held: |p| p[1] > 47.9 && p[0] < 20.1,
        loaded: |p| p[0] > 47.9 && p[1] > 11.9 && p[1] < 16.1,
    };
    with_stress("bracket", &part);
}

#[test]
#[ignore = "a study of ADR 1746 amendment 7, run by hand"]
fn p3_a_bracket_on_a_bolt() {
    let part = Part {
        n: [48, 24, 8],
        empty: |p| (p[0] - 10.0).hypot(p[1] - 12.0) <= 4.5,
        held: |p| (4.0..=5.2).contains(&(p[0] - 10.0).hypot(p[1] - 12.0)),
        loaded: |p| p[0] > 47.9 && p[1] > 9.9 && p[1] < 14.1,
    };
    with_stress("bolt", &part);
}
