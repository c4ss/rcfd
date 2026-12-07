//! F-1147 (ADR 1048): the mesh preview, refine x2, the case facts and the feature catalogue read a case with the planar
//! sliding pair (`[mesh.sliding]` on `box_2d`, ADR 1035) as the run does. Checks PV1, PV2, NC1 (the preview and the cell
//! count against the run's mesh), RF1, RF2 (refine x2 doubles the slider and the stator), FC1, FC2 (the case facts),
//! CA1, CAN (the catalogue names the generators the run accepts) and NG1 (cases without the pair keep the old rule). The
//! limits are those registered in ADR 1048 before this code ran; each test prints every measured number and then
//! asserts the registered checks it carries. "The run's mesh" is `Simulation::new`'s.

use rcfd_api::case::Case;
use rcfd_api::facts::{self, FactsError, InText};
use rcfd_api::mesh_preview::{cell_estimate, estimate};
use rcfd_api::refine::count_refinement;
use rcfd_api::service::{Service, ServiceConfig};
use rcfd_api::sim::{self, Simulation};
use rcfd_core::settings::Kind;
use rcfd_mesh::{Mesh, PatchKind};
use serde_json::{json, Value};
use std::collections::BTreeSet;
use std::path::PathBuf;
use std::sync::Arc;

/// ADR 1035's planar text (its test's `BASE`), `@MESH@` and `@SLIDING@` replaced.
const BASE: &str = r#"[mesh]
generator = "box_2d"
@MESH@
lx = 1.0
ly = 1.0
periodic_x = true
@SLIDING@
[physics]
nu = 0.1

[boundaries.ymin]
velocity = "fixed"

[boundaries.ymax]
velocity = "fixed"

[solver]
algorithm = "piso"
convection = "central"
non_orthogonal_correctors = 6
momentum_rel_tol = 1e-13
pressure_rel_tol = 1e-13
pressure_abs_tol = 1e-16
momentum_max_iter = 5000
pressure_max_iter = 5000
dt = 0.00493
end_time = 10.0
"#;

fn text(mesh: &str, sliding: &str) -> String {
    BASE.replace("@MESH@", mesh).replace("@SLIDING@", sliding)
}

fn planar(v: f64, stator_nx: Option<u64>) -> String {
    let s = stator_nx.map_or(String::new(), |n| format!("stator_nx = {n}\n"));
    format!("\n[mesh.sliding]\n\n[mesh.sliding.planar]\nslide_velocity = {v}\n{s}")
}

/// One planar set-up of ADR 1048: name, text, (nx, ny, stator columns), the run's cells, the refinement's edits,
/// (h_min, h_max) or None.
struct Setup {
    name: &'static str,
    text: String,
    nx: u64,
    ny: u64,
    cells: u64,
    edits: Vec<(&'static str, u64, u64)>,
    h: Option<(f64, f64)>,
}

fn setups() -> Vec<Setup> {
    vec![
        Setup {
            name: "PA",
            text: text("nx = 20\nny = 16", &planar(1.0, Some(16))),
            nx: 20,
            ny: 16,
            cells: 288,
            edits: vec![
                ("mesh.nx", 20, 40),
                ("mesh.ny", 16, 32),
                ("mesh.sliding.planar.stator_nx", 16, 32),
            ],
            h: Some((0.05, 0.0625)),
        },
        Setup {
            name: "PB",
            text: text("nx = 10\nny = 4", &planar(0.5, Some(7))),
            nx: 10,
            ny: 4,
            cells: 34,
            edits: vec![
                ("mesh.nx", 10, 20),
                ("mesh.ny", 4, 8),
                ("mesh.sliding.planar.stator_nx", 7, 14),
            ],
            h: Some((0.1, 1.0 / 7.0)),
        },
        Setup {
            name: "PC0",
            text: text("nx = 8\nny = 6", "\n[mesh.sliding]\n"),
            nx: 8,
            ny: 6,
            cells: 48,
            edits: vec![("mesh.nx", 8, 16), ("mesh.ny", 6, 12)],
            h: None,
        },
        Setup {
            name: "PD",
            text: text("nx = 12\nny = 4", &planar(1.0, Some(0))),
            nx: 12,
            ny: 4,
            cells: 48,
            edits: vec![("mesh.nx", 12, 24), ("mesh.ny", 4, 8)],
            h: Some((1.0 / 12.0, 1.0 / 12.0)),
        },
    ]
}

fn case(t: &str) -> Case {
    Case::parse_toml(t).unwrap_or_else(|e| panic!("{e:?}\n{t}"))
}

fn run_mesh(c: &Case) -> Mesh {
    (*Simulation::new(c).unwrap_or_else(|e| panic!("{e:?}")).geom.mesh).clone()
}

fn rotor(m: &Mesh) -> usize {
    m.cell_zone("rotor").map_or(0, |z| z.ids.len())
}

fn bounds(m: &Mesh) -> [[f64; 3]; 2] {
    let (mut lo, mut hi) = ([f64::INFINITY; 3], [f64::NEG_INFINITY; 3]);
    for p in m.points() {
        for k in 0..3 {
            lo[k] = lo[k].min(p[k]);
            hi[k] = hi[k].max(p[k]);
        }
    }
    [lo, hi]
}

type Fails = Vec<(&'static str, String)>;

fn check(fails: &mut Fails, id: &'static str, ok: bool, what: String) {
    println!("{id}: {what} -> {}", if ok { "met" } else { "MISSED" });
    if !ok {
        fails.push((id, what));
    }
}

fn require(fails: &Fails) {
    assert!(fails.is_empty(), "missed: {fails:#?}");
}

fn service() -> Arc<Service> {
    let s = Service::new(ServiceConfig::default());
    s.enable_ui();
    s
}

fn call(s: &Arc<Service>, method: &str, p: Value) -> Value {
    let r = s
        .handle_request(&json!({"jsonrpc": "2.0", "id": 1, "method": method, "params": p}))
        .unwrap();
    assert!(r.get("error").is_none(), "{method} {p}: {r}");
    r["result"].clone()
}

fn session(s: &Arc<Service>, toml: &str) -> String {
    call(s, "session.create", json!({"toml": toml}))["session"]
        .as_str()
        .unwrap()
        .to_string()
}

fn tmp(tag: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!("rcfd-f1147-{tag}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    d
}

/// The differences of a `mesh.preview` reply from `mesh` (empty when they agree), as ADR 0732's comparison.
fn preview_differs(reply: &Value, mesh: &Mesh) -> Vec<String> {
    let mut out = Vec::new();
    let hash = format!("{:016x}", mesh.content_hash());
    if reply["mesh_hash"] != json!(hash) {
        out.push(format!("hash {} against {hash}", reply["mesh_hash"]));
    }
    let counts = json!([mesh.n_cells(), mesh.n_faces(), mesh.n_points()]);
    let got = json!([reply["cells"], reply["faces"], reply["points"]]);
    if got != counts {
        out.push(format!("counts {got} against {counts}"));
    }
    let want: Vec<Value> = mesh
        .patches()
        .iter()
        .map(|p| json!({"name": p.name, "kind": format!("{:?}", p.kind), "faces": p.size}))
        .collect();
    if reply["patches"] != json!(want) {
        out.push(format!("patches {} against {}", reply["patches"], json!(want)));
    }
    match rcfd_io::tsstore::Reader::open(&PathBuf::from(reply["path"].as_str().unwrap_or(""))) {
        Ok(mut r) => match r.mesh() {
            Ok(m) if m.content_hash() == mesh.content_hash() => {}
            Ok(m) => out.push(format!("stored hash {:016x}", m.content_hash())),
            Err(e) => out.push(format!("stored mesh: {e}")),
        },
        Err(e) => out.push(format!("store: {e}")),
    }
    out
}

/// PV1, PV2, NC1.
#[test]
fn pv_mesh_preview_is_the_run_mesh() {
    let mut fails = Fails::new();
    let s = service();
    let out = tmp("pv");
    for su in setups() {
        let c = case(&su.text);
        let m = run_mesh(&c);
        let id = session(&s, &su.text);
        let reply = call(
            &s,
            "mesh.preview",
            json!({"session": id, "dir": out.display().to_string()}),
        );
        let d = preview_differs(&reply, &m);
        check(
            &mut fails,
            "PV1",
            d.is_empty(),
            format!(
                "{}: preview {} cells {} against the run's {} cells {:016x}; differences {d:?}",
                su.name,
                reply["cells"],
                reply["mesh_hash"],
                m.n_cells(),
                m.content_hash()
            ),
        );
        let (e, ce, n) = (estimate(&c), cell_estimate(&c), m.n_cells() as u64);
        let slider = (su.nx * su.ny / 2) as usize;
        check(
            &mut fails,
            "PV2",
            e == Some(n) && ce == Some(n) && n == su.cells && rotor(&m) == slider,
            format!(
                "{}: estimate {e:?}, cell_estimate {ce:?}, run cells {n} (registered {}), zone rotor {} (slider {slider})",
                su.name,
                su.cells,
                rotor(&m)
            ),
        );
        if su.name == "PA" || su.name == "PB" {
            let old = su.nx * su.ny;
            check(
                &mut fails,
                "NC1",
                old != n,
                format!("{}: the old rule nx ny = {old} against the run's {n}", su.name),
            );
        }
    }
    let _ = std::fs::remove_dir_all(&out);
    require(&fails);
}

/// RF1, RF2.
#[test]
fn rf_refine_doubles_both_blocks() {
    let mut fails = Fails::new();
    for su in setups() {
        let c = case(&su.text);
        let m = run_mesh(&c);
        let r = count_refinement(&c, 2, None).unwrap_or_else(|e| panic!("{}: {e:?}", su.name));
        let edits: Vec<(String, u64, u64)> = r.edits.iter().map(|e| (e.path.clone(), e.before, e.after)).collect();
        let want: Vec<(String, u64, u64)> = su.edits.iter().map(|(p, b, a)| (p.to_string(), *b, *a)).collect();
        let mut refined = c.clone();
        for e in &r.edits {
            refined.set(&e.path, json!(e.after)).unwrap();
        }
        let rm = run_mesh(&refined);
        let slider = (2 * su.nx * 2 * su.ny / 2) as usize;
        check(
            &mut fails,
            "RF1",
            r.cells == m.n_cells() as u64
                && edits == want
                && r.cells_after == rm.n_cells() as u64
                && r.cells_after == 4 * r.cells
                && rotor(&rm) == slider,
            format!(
                "{}: cells {} (run {}), edits {edits:?} (registered {want:?}), cells_after {} (refined run {}, 4 cells {}), refined zone rotor {} (registered {slider})",
                su.name,
                r.cells,
                m.n_cells(),
                r.cells_after,
                rm.n_cells(),
                4 * r.cells,
                rotor(&rm)
            ),
        );
    }
    // RF2: through the service, applied
    let s = service();
    let out = tmp("rf2");
    let pa = &setups()[0];
    let id = session(&s, &pa.text);
    let r = call(&s, "mesh.refine", json!({"session": id, "factor": 2, "apply": true}));
    let want_edits = json!([
        {"path": "mesh.nx", "before": 20, "after": 40},
        {"path": "mesh.ny", "before": 16, "after": 32},
        {"path": "mesh.sliding.planar.stator_nx", "before": 16, "after": 32}
    ]);
    let ns = call(
        &s,
        "settings.get",
        json!({"session": id, "path": "mesh.sliding.planar.stator_nx"}),
    )["value"]
        .clone();
    let p = call(
        &s,
        "mesh.preview",
        json!({"session": id, "dir": out.display().to_string()}),
    );
    let refined_text = text("nx = 40\nny = 32", &planar(1.0, Some(32)));
    let rm = run_mesh(&case(&refined_text));
    let d = preview_differs(&p, &rm);
    check(
        &mut fails,
        "RF2",
        r["cells"] == 288
            && r["cells_after"] == 1152
            && r["edits"] == want_edits
            && r["applied"] == true
            && ns == 32
            && p["cells"] == 1152
            && d.is_empty(),
        format!(
            "PA: reply cells {}, cells_after {}, edits {}, applied {}; stator_nx after {ns}; preview {} cells, differences from the refined text's run mesh {d:?}",
            r["cells"], r["cells_after"], r["edits"], r["applied"], p["cells"]
        ),
    );
    let _ = std::fs::remove_dir_all(&out);
    require(&fails);
}

/// FC1, FC2.
#[test]
fn fc_case_facts_count_the_run_mesh() {
    let mut fails = Fails::new();
    for su in setups() {
        let c = case(&su.text);
        let m = run_mesh(&c);
        let f = facts::case_facts(&c, InText::NotDefault, None).unwrap_or_else(|e| panic!("{}: {e:?}", su.name));
        let two_d = m.patches().iter().any(|p| p.kind == PatchKind::Empty && p.size > 0);
        let b = bounds(&m);
        let rel = |a: f64, w: f64| ((a - w) / w).abs();
        let (dh_min, dh_max) = su.h.map_or((0.0, 0.0), |(lo, hi)| (rel(f.h_min, lo), rel(f.h_max, hi)));
        check(
            &mut fails,
            "FC1",
            f.cells == m.n_cells() as u64
                && f.cells == su.cells
                && f.bounds == b
                && f.two_d == two_d
                && dh_min <= 1e-12
                && dh_max <= 1e-12,
            format!(
                "{}: cells {} (run {}), bounds {:?} (run {b:?}), two_d {} (run {two_d}), h_min {} h_max {} (registered {:?}, relative differences {dh_min:.3e} {dh_max:.3e})",
                su.name,
                f.cells,
                m.n_cells(),
                f.bounds,
                f.two_d,
                f.h_min,
                f.h_max,
                su.h
            ),
        );
    }
    let c = case(&setups()[0].text);
    let at = facts::case_facts(&c, InText::NotDefault, Some(288));
    let below = facts::case_facts(&c, InText::NotDefault, Some(287));
    check(
        &mut fails,
        "FC2",
        at.as_ref().is_ok_and(|f| f.cells == 288) && below == Err(FactsError::TooLarge { cells: 288, limit: 287 }),
        format!(
            "PA: at 288 {:?} cells; at 287 {:?}",
            at.as_ref().map(|f| f.cells),
            below.as_ref().map(|f| f.cells)
        ),
    );
    require(&fails);
}

/// The need of `sliding` at the base 57cceefd (CAN).
const BASE_NEED: &str = "an interface pair: the rotor and stator blocks of the generator annulus_3d_cylindrical_interface or annulus_3d_sector_cylindrical_interface (a mesh file is refused today)";

fn named(need: &str, generators: &[String]) -> BTreeSet<String> {
    let words: BTreeSet<&str> = need
        .split(|ch: char| !(ch.is_ascii_alphanumeric() || ch == '_'))
        .filter(|w| !w.is_empty())
        .collect();
    generators
        .iter()
        .filter(|g| words.contains(g.as_str()))
        .cloned()
        .collect()
}

/// CA1, CAN.
#[test]
#[ignore = "ADR 1048 amendment 1: a defective set-up (Case::parse_toml refuses [mesh.sliding] with the default simplec); never ran; replaced by cab_"]
fn ca_catalogue_names_the_generators_the_run_accepts() {
    let mut fails = Fails::new();
    let entry = rcfd_api::feature_catalogue::catalogue()
        .into_iter()
        .find(|e| e["name"] == "sliding")
        .expect("the entry sliding");
    let needs: Vec<String> = entry["mesh_needs"]
        .as_array()
        .unwrap()
        .iter()
        .filter_map(|n| n["need"].as_str().map(String::from))
        .collect();
    let need = needs.join(" ");
    let generators: Vec<String> = match &Case::new().tree().schema_at("mesh.generator").unwrap().kind {
        Kind::Enum { allowed, .. } => allowed.clone(),
        k => panic!("mesh.generator is {k:?}"),
    };
    let mut accepted = BTreeSet::new();
    for g in &generators {
        let c = case(&format!("[mesh]\ngenerator = \"{g}\"\n\n[mesh.sliding]\n"));
        let refused = c
            .semantic_errors()
            .iter()
            .any(|d| d.path == "mesh.generator" && d.message.contains("is not available with [mesh.sliding]"));
        if !refused {
            accepted.insert(g.clone());
        }
    }
    let want: BTreeSet<String> = [
        "annulus_3d_cylindrical_interface",
        "annulus_3d_sector_cylindrical_interface",
        "box_2d",
    ]
    .iter()
    .map(|s| s.to_string())
    .collect();
    let got = named(&need, &generators);
    let phrases = need.contains("periodic_x = true") && need.contains("[mesh.sliding.planar]");
    check(
        &mut fails,
        "CA1",
        got == accepted && accepted == want && phrases,
        format!(
            "{} values of mesh.generator; named by the need {got:?}; accepted by [mesh.sliding] {accepted:?}; both phrases {phrases}; need \"{need}\"",
            generators.len()
        ),
    );
    let base = named(BASE_NEED, &generators);
    check(
        &mut fails,
        "CAN",
        base != accepted,
        format!("the base's need names {base:?} against {accepted:?}"),
    );
    require(&fails);
}

/// NG1.
#[test]
#[ignore = "ADR 1048 amendment 1: a defective set-up (Case::parse_toml refuses [mesh.sliding] with the default simplec); never ran; replaced by ngb_"]
fn ng_cases_without_the_pair_keep_the_old_rule() {
    let mut fails = Fails::new();
    let annulus = |g: &str, extra: &str| {
        format!(
            "[mesh]\ngenerator = \"{g}\"\nnx = 8\nny = 4\nnz = 2\nr_in = 1.0\nr_out = 3.0\nr_interface = 2.0\n{extra}\n[mesh.sliding]\n"
        )
    };
    let set: Vec<(&str, String, u64, bool)> = vec![
        (
            "box_2d 8 x 4",
            "[mesh]\ngenerator = \"box_2d\"\nnx = 8\nny = 4\n".into(),
            32,
            true,
        ),
        (
            "box_2d 8 x 5 periodic_x",
            "[mesh]\ngenerator = \"box_2d\"\nnx = 8\nny = 5\nperiodic_x = true\n".into(),
            40,
            true,
        ),
        (
            "annulus_3d_cylindrical_interface with [mesh.sliding]",
            annulus("annulus_3d_cylindrical_interface", ""),
            128,
            false,
        ),
        (
            "annulus_3d_sector_cylindrical_interface with [mesh.sliding]",
            annulus("annulus_3d_sector_cylindrical_interface", "sector_angle = 30.0\n"),
            128,
            false,
        ),
    ];
    for (name, t, cells, full) in set {
        let c = case(&t);
        let built = sim::build_mesh(&c)
            .unwrap_or_else(|e| panic!("{name}: {e:?}"))
            .n_cells() as u64;
        let pl = sim::has_planar_sliding(&c);
        let ce = cell_estimate(&c);
        let mut ok = !pl && ce == Some(built) && built == cells;
        let mut what =
            format!("{name}: has_planar_sliding {pl}, cell_estimate {ce:?}, build_mesh {built} (registered {cells})");
        if full {
            let f = facts::case_facts(&c, InText::NotDefault, None).map(|f| f.cells);
            let r = count_refinement(&c, 2, None);
            let paths: Vec<String> = r
                .as_ref()
                .map(|r| r.edits.iter().map(|e| e.path.clone()).collect())
                .unwrap_or_default();
            let rc = r.as_ref().map(|r| r.cells).ok();
            ok &= f == Ok(built) && rc == Some(built) && paths == ["mesh.nx", "mesh.ny"];
            what += &format!(", facts cells {f:?}, refine cells {rc:?}, edits {paths:?}");
        }
        check(&mut fails, "NG1", ok, what);
    }
    require(&fails);
}

/// CA1, CAN, corrected by ADR 1048 amendment 1: the text holds piso and euler; the parse's refusal is read.
#[test]
fn cab_catalogue_names_the_generators_the_run_accepts() {
    let mut fails = Fails::new();
    let entry = rcfd_api::feature_catalogue::catalogue()
        .into_iter()
        .find(|e| e["name"] == "sliding")
        .expect("the entry sliding");
    let needs: Vec<String> = entry["mesh_needs"]
        .as_array()
        .unwrap()
        .iter()
        .filter_map(|n| n["need"].as_str().map(String::from))
        .collect();
    let need = needs.join(" ");
    let generators: Vec<String> = match &Case::new().tree().schema_at("mesh.generator").unwrap().kind {
        Kind::Enum { allowed, .. } => allowed.clone(),
        k => panic!("mesh.generator is {k:?}"),
    };
    let mut accepted = BTreeSet::new();
    for g in &generators {
        let t = format!("[mesh]\ngenerator = \"{g}\"\n\n[mesh.sliding]\n\n[solver]\nalgorithm = \"piso\"\ntime_scheme = \"euler\"\n");
        let diags = match Case::parse_toml(&t) {
            Ok(c) => c.semantic_errors(),
            Err(d) => d,
        };
        let refused = diags
            .iter()
            .any(|d| d.path == "mesh.generator" && d.message.contains("is not available with [mesh.sliding]"));
        if !refused {
            accepted.insert(g.clone());
        }
    }
    let want: BTreeSet<String> = [
        "annulus_3d_cylindrical_interface",
        "annulus_3d_sector_cylindrical_interface",
        "box_2d",
    ]
    .iter()
    .map(|s| s.to_string())
    .collect();
    let got = named(&need, &generators);
    let phrases = need.contains("periodic_x = true") && need.contains("[mesh.sliding.planar]");
    check(
        &mut fails,
        "CA1",
        got == accepted && accepted == want && phrases,
        format!(
            "{} values of mesh.generator; named by the need {got:?}; accepted by [mesh.sliding] {accepted:?}; both phrases {phrases}; need \"{need}\"",
            generators.len()
        ),
    );
    let base = named(BASE_NEED, &generators);
    check(
        &mut fails,
        "CAN",
        base != accepted,
        format!("the base's need names {base:?} against {accepted:?}"),
    );
    require(&fails);
}

/// NG1, corrected by ADR 1048 amendment 1: the annulus texts hold piso and euler.
#[test]
fn ngb_cases_without_the_pair_keep_the_old_rule() {
    let mut fails = Fails::new();
    let annulus = |g: &str, extra: &str| {
        format!(
            "[mesh]\ngenerator = \"{g}\"\nnx = 8\nny = 4\nnz = 2\nr_in = 1.0\nr_out = 3.0\nr_interface = 2.0\n{extra}\n[mesh.sliding]\n\n[solver]\nalgorithm = \"piso\"\ntime_scheme = \"euler\"\n"
        )
    };
    let set: Vec<(&str, String, u64, bool)> = vec![
        (
            "box_2d 8 x 4",
            "[mesh]\ngenerator = \"box_2d\"\nnx = 8\nny = 4\n".into(),
            32,
            true,
        ),
        (
            "box_2d 8 x 5 periodic_x",
            "[mesh]\ngenerator = \"box_2d\"\nnx = 8\nny = 5\nperiodic_x = true\n".into(),
            40,
            true,
        ),
        (
            "annulus_3d_cylindrical_interface with [mesh.sliding]",
            annulus("annulus_3d_cylindrical_interface", ""),
            128,
            false,
        ),
        (
            "annulus_3d_sector_cylindrical_interface with [mesh.sliding]",
            annulus("annulus_3d_sector_cylindrical_interface", "sector_angle = 30.0\n"),
            128,
            false,
        ),
    ];
    for (name, t, cells, full) in set {
        let c = case(&t);
        let built = sim::build_mesh(&c)
            .unwrap_or_else(|e| panic!("{name}: {e:?}"))
            .n_cells() as u64;
        let pl = sim::has_planar_sliding(&c);
        let ce = cell_estimate(&c);
        let mut ok = !pl && ce == Some(built) && built == cells;
        let mut what =
            format!("{name}: has_planar_sliding {pl}, cell_estimate {ce:?}, build_mesh {built} (registered {cells})");
        if full {
            let f = facts::case_facts(&c, InText::NotDefault, None).map(|f| f.cells);
            let r = count_refinement(&c, 2, None);
            let paths: Vec<String> = r
                .as_ref()
                .map(|r| r.edits.iter().map(|e| e.path.clone()).collect())
                .unwrap_or_default();
            let rc = r.as_ref().map(|r| r.cells).ok();
            ok &= f == Ok(built) && rc == Some(built) && paths == ["mesh.nx", "mesh.ny"];
            what += &format!(", facts cells {f:?}, refine cells {rc:?}, edits {paths:?}");
        }
        check(&mut fails, "NG1", ok, what);
    }
    require(&fails);
}
