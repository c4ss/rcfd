//! F-1663 (ADR 1745, amendment 5), S8: `output.surface` of a case with `[layout]`. The file against the library, its regions,
//! the report, 1 and 4 threads, a bore that is round, no change without the key, and the refusals.

use rcfd_api::solid_case::{run_solid_case_any, CaseRun, LayoutRun, SolidCase};
use rcfd_io::named_surface;
use rcfd_mesh::shape_report::check_closed;
use std::path::{Path, PathBuf};

fn scratch(name: &str) -> PathBuf {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join("f1663-surface").join(name);
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

/// A bracket of 24 x 12 x 12 cells of 1 mm, held at one end, with a force at the other and a hole across.
const CASE: &str = r#"
[mesh]
lengths = ["24 mm", "12 mm", "12 mm"]
divisions = [24, 12, 12]

[node_sets.seat]
box_min = [0.0239, 0.0039, 0.0039]
box_max = [0.0241, 0.0081, 0.0081]

[materials.steel]
youngs_modulus = "200 GPa"
poisson_ratio = 0.3

[constraints.wall]
set = "xmin"
components = ["x", "y", "z"]

[layout]
volume_share = 0.5
smallest_wall = "3 mm"
rounds = 12

[layout.forces.bearing]
set = "seat"
force = [0.0, 0.0, "1 kN"]

[layout.empty.bore]
by = "cylinder"
origin = [0.012, 0.0, 0.006]
axis = [0, 1, 0]
radius = 0.0025
"#;
const KEY: &str = "[output]\nsurface = \"part.stl\"\n";

fn run(dir: &Path, text: &str) -> Box<LayoutRun> {
    let file = dir.join("case.toml");
    std::fs::write(&file, text).unwrap();
    match run_solid_case_any(&file, None) {
        Ok(CaseRun::Layout(r)) => r,
        Ok(_) => panic!("not a layout"),
        Err(d) => panic!("{d:?}\n{text}"),
    }
}

#[test]
fn s8_the_file_the_regions_and_the_report() {
    let dir = scratch("s8");
    let r = run(&dir, &format!("{CASE}\n{KEY}"));
    let bytes = std::fs::read(dir.join("part.stl")).unwrap();
    assert!(r.written.contains(&dir.join("part.stl")));
    let read = named_surface::read_file(dir.join("part.stl")).unwrap().unwrap();
    check_closed(&read.surface, &read.patches).unwrap();
    let mut names = read.patches.clone();
    names.sort();
    println!("S8 regions {names:?}, {} triangles", read.surface.n_tris());
    assert_eq!(names, ["fixed", "free", "seat", "xmin"]);

    // all digits are in the file: the same triangles as from the library, region by region
    let own = r.setup.layout.as_ref().unwrap().surface(&r.outcome).unwrap();
    assert_eq!(read.surface.n_tris(), own.surface.n_tris());
    let mut theirs = own.surface.tris.iter().zip(&own.surface.tags).collect::<Vec<_>>();
    theirs.sort_by_key(|(_, &tag)| tag);
    for (i, (t, &tag)) in theirs.into_iter().enumerate() {
        assert_eq!(
            read.surface.tri_points(i),
            t.map(|v| own.surface.points[v]),
            "triangle {i}"
        );
        assert_eq!(read.patches[read.surface.tags[i] as usize], own.regions[tag as usize]);
    }

    // the bore is round: the triangles of `fixed` inside the block are its wall
    let fixed = own.regions.iter().position(|r| r == "fixed").unwrap() as u32;
    let mut wall: Vec<usize> = (own.surface.tris.iter().zip(&own.surface.tags))
        .filter(|(_, &tag)| tag == fixed)
        .flat_map(|(t, _)| *t)
        .collect();
    wall.sort_unstable();
    wall.dedup();
    let near: Vec<f64> = wall
        .iter()
        .map(|&v| own.surface.points[v])
        .filter(|p| p[1] > 1e-6 && p[1] < 0.011_999)
        .map(|p| ((p[0] - 0.012).powi(2) + (p[2] - 0.006).powi(2)).sqrt())
        .filter(|r| *r < 0.004)
        .collect();
    let off = near.iter().map(|r| (r - 0.0025).abs()).fold(0.0, f64::max) / 1e-3;
    println!("S8 {} points of the bore, off by at most {off:.2e} cells", near.len());
    assert!(near.len() > 20 && off <= 0.02);

    let s = &r.report["layout"]["surface"];
    println!("S8 {s}");
    assert_eq!(s["file"], "part.stl");
    assert_eq!(s["triangles"], own.surface.n_tris());
    let part = r.report["layout"]["volume"].as_f64().unwrap();
    assert!((s["volume"].as_f64().unwrap() / part - 1.0).abs() <= 0.01);
    assert!(s["areas"]["seat"].as_f64().unwrap() > 0.0);
    assert!(s["shape"]["least_thickness"]["value"].as_f64().unwrap() > 0.0);
    assert!(r.report["outputs"]["surface"].as_str().unwrap().ends_with("part.stl"));

    // 1 and 4 threads
    for threads in [1, 4] {
        let pool = rayon::ThreadPoolBuilder::new().num_threads(threads).build().unwrap();
        let dir = scratch(&format!("threads{threads}"));
        pool.install(|| run(&dir, &format!("{CASE}\n{KEY}")));
        assert!(
            std::fs::read(dir.join("part.stl")).unwrap() == bytes,
            "{threads} threads"
        );
    }
    println!("S8 equal bits with 1 and 4 threads");
}

#[test]
fn s8_without_the_key_nothing_is_added() {
    let dir = scratch("bare");
    let r = run(&dir, CASE);
    let with = run(&scratch("key"), &format!("{CASE}\n{KEY}"));
    assert!(r.outcome == with.outcome);
    assert!(r.report["layout"].get("surface").is_none());
    assert!(r.report["outputs"].get("surface").is_none());
    let mut layout = with.report["layout"].clone();
    layout.as_object_mut().unwrap().remove("surface");
    assert_eq!(r.report["layout"], layout);
    let mut files: Vec<_> = std::fs::read_dir(&dir)
        .unwrap()
        .map(|f| f.unwrap().file_name())
        .collect();
    files.sort();
    println!("S8 without the key: {files:?}");
    assert_eq!(files, ["case.toml", "layout.state", "report.json", "result.vtu"]);
}

#[test]
fn x1_the_refusals_at_the_key() {
    let plain = "[layout]";
    let (before, _) = CASE.split_once(plain).unwrap();
    let load = "[loads.end]\nkind = \"nodal_force\"\nset = \"seat\"\nforce = [0.0, 0.0, 1.0]\n";
    for (text, part) in [
        (format!("{CASE}\n{}", KEY.replace("part.stl", "part.obj")), "as .stl"),
        (format!("{before}{load}\n{KEY}"), "applies to [layout]"),
    ] {
        let found = SolidCase::parse_toml_in(&text, Path::new(".")).and_then(|c| c.build().map(|_| ()));
        let errs = found.expect_err(part);
        let hit = errs
            .iter()
            .any(|e| e.path == "output.surface" && e.message.contains(part));
        assert!(hit, "{part}: {errs:?}");
    }
    println!("X1 2 refusals");
}
