//! ADR 1690, F-1605: the reports `volume_average`, `mass_average` and `angular_momentum` with the table `[reports.<n>.region]`,
//! against sums that this test makes itself from the overlaps of the cells with the box (A1, A2), on a moving mesh (A3), as the
//! monitor of a stop condition (A4), with parts and threads (A5), and with the cells kept between evaluations (A6, A7); the refusals (E1); a case without the table (K1). Every case
//! text is made by `format!`.

use rcfd_api::case::{Case, Diagnostic};
use rcfd_api::sim::{ReportDef, Simulation};
use rcfd_core::vec3::{self, Vec3};
use rcfd_io::native_mesh::{write_file, NativeMesh};
use rcfd_mesh::gen::{box_mesh, Grading};
use rcfd_mesh::{subset, Mesh};
use rcfd_post::region::Region;
use std::path::PathBuf;

const LIMIT: f64 = 1e-12;
const LO: Vec3 = [0.023, 0.012, 0.033];
const HI: Vec3 = [0.087, 0.064, 0.061];
const AXIS: Vec3 = [1.0, 0.2, 0.0];
const CENTRE: Vec3 = [0.06, 0.03, 0.02];
const RHO: f64 = 1.2;

/// Mesh P of ADR 1624 in a file of its own, deleted at the end of the test: a narrow duct that opens into a wide one, of boxes
/// of 1 cm, with the patches `inlet`, `outlet`, `walls` and the cell zones `narrow` and `wide`.
struct MeshFile(PathBuf);

impl MeshFile {
    fn new(tag: &str) -> MeshFile {
        let path = std::env::temp_dir().join(format!("rcfd_f1605_{}_{tag}.rcfdmesh", std::process::id()));
        let native = NativeMesh {
            mesh: Some(mesh_p()),
            ..Default::default()
        };
        write_file(&path, &native).unwrap();
        MeshFile(path)
    }

    fn text(&self) -> String {
        self.0.to_str().unwrap().replace('\\', "/")
    }
}

impl Drop for MeshFile {
    fn drop(&mut self) {
        if let Err(e) = std::fs::remove_file(&self.0) {
            eprintln!("{}: {e}", self.0.display());
        }
    }
}

fn mesh_p() -> Mesh {
    let n = [12, 8, 8];
    let b = box_mesh(n, [0.12, 0.08, 0.08], [Grading::Uniform; 3]).unwrap();
    let (mut inlet, mut outlet, mut walls) = (vec![], vec![], vec![]);
    for (c, x) in b.cell_centres().iter().enumerate() {
        let i = x.map(|v| (v / 0.01) as usize);
        let core = |d: usize| (3..=4).contains(&i[d]);
        if i[0] == 0 {
            inlet.push(c);
        } else if i[0] == n[0] - 1 {
            outlet.push(c);
        } else if [1, 2].iter().any(|&d| i[d] == 0 || i[d] == n[d] - 1) || i[0] <= 4 && !(core(1) && core(2)) {
            walls.push(c);
        }
    }
    let mut m = subset::remove_cells(&b, &[("inlet", &inlet), ("outlet", &outlet), ("walls", &walls)]).unwrap();
    let at = |narrow: bool| -> Vec<usize> {
        let x = m.cell_centres();
        (0..m.n_cells()).filter(|&c| (x[c][0] < 0.05) == narrow).collect()
    };
    let (narrow, wide) = (at(true), at(false));
    m.add_cell_zone("narrow", narrow).unwrap();
    m.add_cell_zone("wide", wide).unwrap();
    m
}

/// A constant-density run without reports.
fn constant(file: &MeshFile, iterations: usize) -> String {
    format!(
        r#"[mesh]
source = "file"
file = "{}"
[physics]
rho = {RHO}
nu = 0.001
[boundaries.inlet]
velocity = "fixed"
velocity_value = [2.0, 0.5, 0.3]
[boundaries.outlet]
velocity = "zero_gradient"
pressure = "fixed"
[boundaries.walls]
velocity = "fixed"
[solver]
algorithm = "simplec"
max_iterations = {iterations}
tolerance_u = 1e-14
tolerance_p = 1e-14
"#,
        file.text()
    )
}

/// A run of the density-based solver without reports.
fn density_based(file: &MeshFile) -> String {
    format!(
        r#"[mesh]
source = "file"
file = "{}"
[solver]
algorithm = "compressible"
end_time = 1.0
[compressible]
flux = "hllc"
[compressible.initial.left]
density = 1.2
velocity = [20.0, 5.0, 3.0]
pressure = 101325.0
[boundaries.inlet]
compressible_bc = "total_inlet"
total_pressure_value = 105000.0
temperature_value = 300.0
flow_direction = [1.0, 0.2, 0.1]
[boundaries.outlet]
compressible_bc = "pressure_outlet"
pressure_value = 101325.0
[boundaries.walls]
compressible_bc = "slip"
"#,
        file.text()
    )
}

fn mean(name: &str, kind: &str, field: &str) -> String {
    format!("[reports.{name}]\ntype = \"{kind}\"\nfield = \"{field}\"\n")
}

fn turning(name: &str) -> String {
    format!(
        "[reports.{name}]\ntype = \"angular_momentum\"\n[reports.{name}.angular_momentum]\naxis = {AXIS:?}\ncentre = {CENTRE:?}\n"
    )
}

fn in_box(name: &str, lo: Vec3, hi: Vec3) -> String {
    format!("[reports.{name}.region]\nshape = \"box\"\nbox_min = {lo:?}\nbox_max = {hi:?}\n")
}

fn in_zone(name: &str, zone: &str) -> String {
    format!("[reports.{name}.region]\nshape = \"zone\"\nzone = \"{zone}\"\n")
}

fn sim_of(text: &str) -> Simulation {
    let case = Case::parse_toml(text).unwrap_or_else(|e| panic!("{e:?}\n{text}"));
    Simulation::new(&case).unwrap_or_else(|e| panic!("{e:?}\n{text}"))
}

fn stepped(text: &str) -> Simulation {
    let mut sim = sim_of(text);
    for _ in 0..5 {
        sim.step();
    }
    assert!(sim.velocity().values.iter().flatten().all(|v| v.is_finite()));
    sim
}

fn report(sim: &Simulation, name: &str) -> f64 {
    let all = sim.report_values();
    let (_, r) = all.into_iter().find(|(n, _)| n == name).expect("the report");
    r.unwrap_or_else(|e| panic!("{name}: {e}")).value
}

/// The volume of every cell of a mesh of boxes that is between `lo` and `hi`, from the overlaps of the sides.
fn overlaps(m: &Mesh, lo: Vec3, hi: Vec3) -> Vec<f64> {
    let part = |c: usize| {
        let points = m.cell_faces(c).iter().flat_map(|&f| m.face_points(f));
        let (mut a, mut b) = ([f64::INFINITY; 3], [f64::NEG_INFINITY; 3]);
        for &p in points {
            for k in 0..3 {
                a[k] = a[k].min(m.points()[p][k]);
                b[k] = b[k].max(m.points()[p][k]);
            }
        }
        (0..3).map(|k| (b[k].min(hi[k]) - a[k].max(lo[k])).max(0.0)).product()
    };
    (0..m.n_cells()).map(part).collect()
}

/// The volumes of the cells of a zone, zero elsewhere.
fn of_zone(m: &Mesh, zone: &str) -> Vec<f64> {
    let mut v = vec![0.0; m.n_cells()];
    for &c in &m.cell_zone(zone).unwrap().ids {
        v[c] = m.cell_volumes()[c];
    }
    v
}

fn weighted(w: &[f64], f: &[f64]) -> f64 {
    w.iter().zip(f).map(|(w, f)| w * f).sum::<f64>() / w.iter().sum::<f64>()
}

fn times(v: &[f64], rho: &[f64]) -> Vec<f64> {
    v.iter().zip(rho).map(|(v, r)| v * r).collect()
}

/// Angular momentum about the axis of the masses `mass`, by the definition.
fn momentum(sim: &Simulation, mass: &[f64]) -> f64 {
    let (x, u, a) = (sim.geom.mesh.cell_centres(), &sim.velocity().values, vec3::unit(AXIS));
    (0..mass.len())
        .map(|c| mass[c] * vec3::dot(vec3::cross(a, vec3::sub(x[c], CENTRE)), u[c]))
        .sum()
}

/// Prints and collects rows `|a - b| <= LIMIT |b|`.
#[derive(Default)]
struct Rows(Vec<String>);

impl Rows {
    fn equal(&mut self, id: &str, got: f64, want: f64) {
        let rel = (got - want).abs() / want.abs();
        println!("{id}: {got:.15e} against {want:.15e}, relative {rel:.2e}");
        self.holds(id, rel <= LIMIT);
    }

    fn holds(&mut self, id: &str, ok: bool) {
        if !ok {
            println!("{id}: MISSED");
            self.0.push(id.into());
        }
    }

    fn end(self) {
        assert!(self.0.is_empty(), "missed: {:?}", self.0);
    }
}

#[test]
fn a1_k1_constant_density() {
    let file = MeshFile::new("a1");
    let base = constant(&file, 5) + &mean("p_all", "volume_average", "p");
    let text = base.clone()
        + &mean("p_box", "volume_average", "p")
        + &in_box("p_box", LO, HI)
        + &mean("speed_box", "mass_average", "speed")
        + &in_box("speed_box", LO, HI)
        + &turning("turn_box")
        + &in_box("turn_box", LO, HI)
        + &mean("p_zone", "volume_average", "p")
        + &in_zone("p_zone", "wide")
        + &mean("speed_zone", "mass_average", "speed")
        + &in_zone("speed_zone", "wide")
        + &turning("turn_zone")
        + &in_zone("turn_zone", "wide");
    let sim = stepped(&text);
    let m = &sim.geom.mesh;
    let (p, speed) = (sim.field("p").unwrap(), sim.field("speed").unwrap());
    let rho = vec![RHO; m.n_cells()];
    let mut rows = Rows::default();
    for (at, v) in [("box", overlaps(m, LO, HI)), ("zone", of_zone(m, "wide"))] {
        let one = |k: &str| report(&sim, &format!("{k}_{at}"));
        rows.equal(&format!("A1 p {at}"), one("p"), weighted(&v, &p));
        rows.equal(&format!("A1 speed {at}"), one("speed"), weighted(&v, &speed));
        rows.equal(&format!("A1 turn {at}"), one("turn"), momentum(&sim, &times(&v, &rho)));
    }
    let (some, all) = (report(&sim, "p_box"), report(&sim, "p_all"));
    rows.holds("the box differs from the whole", (some - all).abs() > 1e-6 * all.abs());
    let data = Case::parse_toml(&base).unwrap().tree.to_json();
    println!("K1: {}", data["reports"]["p_all"]);
    rows.holds(
        "K1",
        data["reports"]["p_all"].is_object() && data["reports"]["p_all"].get("region").is_none(),
    );
    rows.end();
}

#[test]
fn a2_mass_mean_with_a_density_that_varies() {
    let file = MeshFile::new("a2");
    let text = density_based(&file)
        + &mean("all", "mass_average", "T")
        + &mean("box", "mass_average", "T")
        + &in_box("box", LO, HI)
        + &mean("volume", "volume_average", "T")
        + &in_box("volume", LO, HI);
    let sim = stepped(&text);
    let m = &sim.geom.mesh;
    let (t, rho) = (sim.field("T").unwrap(), sim.field("rho").unwrap());
    let v = overlaps(m, LO, HI);
    let mut rows = Rows::default();
    rows.equal(
        "A2 all",
        report(&sim, "all"),
        weighted(&times(m.cell_volumes(), &rho), &t),
    );
    rows.equal("A2 box", report(&sim, "box"), weighted(&times(&v, &rho), &t));
    rows.equal("A2 volume", report(&sim, "volume"), weighted(&v, &t));
    let gap = (report(&sim, "box") / report(&sim, "volume") - 1.0).abs();
    println!("A2: the mass mean differs from the volume mean by {gap:.2e}");
    rows.holds("A2 the means differ", gap > 1e-9);
    rows.end();
}

/// Area of the polygon `p` between `lo` and `hi`: cut at the four sides, then the shoelace formula.
fn area_between(mut p: Vec<[f64; 2]>, lo: [f64; 2], hi: [f64; 2]) -> f64 {
    for k in 0..2 {
        for (sign, limit) in [(1.0, hi[k]), (-1.0, -lo[k])] {
            let over = |x: [f64; 2]| sign * x[k] - limit;
            let mut kept = vec![];
            for i in 0..p.len() {
                let (a, b) = (p[i], p[(i + 1) % p.len()]);
                if over(a) <= 0.0 {
                    kept.push(a);
                }
                if (over(a) <= 0.0) != (over(b) <= 0.0) {
                    let w = over(a) / (over(a) - over(b));
                    kept.push([a[0] + w * (b[0] - a[0]), a[1] + w * (b[1] - a[1])]);
                }
            }
            p = kept;
        }
    }
    let next = |i: usize| p[(i + 1) % p.len()];
    let twice: f64 = (0..p.len()).map(|i| p[i][0] * next(i)[1] - p[i][1] * next(i)[0]).sum();
    twice.abs() / 2.0
}

/// The volumes of the cells of a mesh of one layer between `lo` and `hi`, by the areas of their bases.
fn of_layer(m: &Mesh, lo: [f64; 2], hi: [f64; 2]) -> Vec<f64> {
    let x = m.points();
    let floor = x.iter().map(|p| p[2]).fold(f64::INFINITY, f64::min);
    let part = |c: usize| {
        let base = m
            .cell_faces(c)
            .iter()
            .find(|&&f| m.face_points(f).iter().all(|&p| x[p][2] == floor));
        let base: Vec<[f64; 2]> = m
            .face_points(*base.unwrap())
            .iter()
            .map(|&p| [x[p][0], x[p][1]])
            .collect();
        let whole = area_between(base.clone(), [-1e3; 2], [1e3; 2]);
        area_between(base, lo, hi) / whole * m.cell_volumes()[c]
    };
    (0..m.n_cells()).map(part).collect()
}

/// A wall that moves along x and pushes the cells before it.
const MOVING: &str = r#"[mesh]
generator = "box_2d"
nx = 20
ny = 2
lx = 1.0
ly = 0.2
[physics]
nu = 0.01
rho = 1.2
[boundaries.xmin]
velocity = "fixed"
[boundaries.xmax]
velocity = "zero_gradient"
pressure = "fixed"
[boundaries.ymin]
velocity = "zero_gradient"
[boundaries.ymax]
velocity = "zero_gradient"
[solver]
algorithm = "piso"
convection = "central"
dt = 0.01
end_time = 0.5
[dynamic_mesh]
enabled = true
moving_patches = ["xmin"]
deformation = "smoothing"
displacement_expression_x = "1 [m/s^2] * t^2"
fixed_patches = ["xmax"]
"#;

/// The wall of [`MOVING`] goes into the box, which stands still.
#[test]
fn a3_a_moving_mesh() {
    let (lo, hi) = ([0.13, 0.03], [0.62, 0.17]);
    let text = MOVING.to_string()
        + &mean("p", "volume_average", "p")
        + &in_box("p", [lo[0], lo[1], -10.0], [hi[0], hi[1], 10.0])
        + &mean("speed", "mass_average", "speed")
        + &in_box("speed", [lo[0], lo[1], -10.0], [hi[0], hi[1], 10.0]);
    let mut sim = sim_of(&text);
    let cells = |v: &[f64]| (0..v.len()).filter(|&c| v[c] > 0.0).collect::<Vec<_>>();
    let start = cells(&of_layer(&sim.geom.mesh, lo, hi));
    let mut rows = Rows::default();
    for k in 1..=50 {
        sim.step();
        let v = of_layer(&sim.geom.mesh, lo, hi);
        for name in ["p", "speed"] {
            let want = weighted(&v, &sim.field(name).unwrap());
            rows.equal(&format!("A3 {name} step {k}"), report(&sim, name), want);
        }
    }
    let end = cells(&of_layer(&sim.geom.mesh, lo, hi));
    println!("A3: {} cells at the start, {} at the end", start.len(), end.len());
    rows.holds("A3 cells enter and leave", start != end);
    rows.end();
}

#[test]
fn a4_a_stop_condition_watches_the_report() {
    let file = MeshFile::new("a4");
    let text = constant(&file, 400)
        + &turning("turn")
        + &in_box("turn", LO, HI)
        + "[convergence.settled]\nmonitor = \"turn\"\ntype = \"change\"\ntolerance = 0.001\nrelative = true\n";
    let mut sim = sim_of(&text);
    let n = sim.run(1000);
    let why = sim.stop_reason().unwrap_or_default().to_string();
    println!("A4: {n} iterations: {why}");
    assert!(sim.is_done() && sim.is_converged() && n < 400);
    assert!(why.contains("settled") && why.contains("turn"), "{why}");
    let y = &sim.monitors.get("turn").unwrap().y;
    assert_eq!(y.len(), n);
    let change = |i: usize| ((y[i] - y[i - 1]) / y[i - 1]).abs();
    assert!(change(n - 1) <= 0.001);
    assert!((1..n - 1).all(|i| change(i) > 0.001), "{y:?}");
}

#[test]
fn a5_parts_and_threads() {
    let file = MeshFile::new("a5");
    let text = constant(&file, 5)
        + "[initial]\nvelocity_expression_x = \"1 [m/s] + 9 [1/s] * y\"\nvelocity_expression_y = \"-7 [1/s] * z\"\n"
        + &mean("speed", "mass_average", "speed")
        + &in_box("speed", LO, HI)
        + &turning("turn")
        + &in_box("turn", LO, HI);
    let bits = |text: &str| {
        let sim = sim_of(text);
        ["speed", "turn"].map(|n| report(&sim, n).to_bits())
    };
    let one = bits(&text);
    println!("A5 bits {one:?}");
    // this test starts itself with a number of threads
    if std::env::var_os("RCFD_F1605_CHILD").is_some() {
        return;
    }
    println!("A5: {:?}", one.map(f64::from_bits));
    assert!(one.iter().all(|&b| f64::from_bits(b) != 0.0));
    for threads in ["1", "3"] {
        let child = std::process::Command::new(std::env::current_exe().unwrap())
            .args(["--exact", "a5_parts_and_threads", "--nocapture"])
            .env("RCFD_F1605_CHILD", "1")
            .env("RAYON_NUM_THREADS", threads)
            .output()
            .unwrap();
        let said = String::from_utf8_lossy(&child.stdout);
        assert!(child.status.success(), "{said}");
        assert!(said.contains(&format!("A5 bits {one:?}")), "{threads} threads: {said}");
    }
    let parts = text + "[decomposition]\nmethod = \"bisection\"\nparts = 4\n";
    assert_eq!(one, bits(&parts), "parts");
}

fn in_cylinder(name: &str, start: Vec3, end: Vec3, radius: f64) -> String {
    format!("[reports.{name}.region]\nshape = \"cylinder\"\nstart = {start:?}\nend = {end:?}\nradius = {radius:?}\n")
}

/// The volume mean of `field` with cells that are made anew on the mesh of now.
fn anew(sim: &Simulation, region: &Region, field: &str) -> f64 {
    let cells = region.cells(&sim.geom.mesh).unwrap();
    cells.mean(&sim.field(field).unwrap())
}

#[test]
fn a6_the_kept_cells_follow_a_moving_mesh() {
    let (min, max) = ([0.13, 0.03, -10.0], [0.62, 0.17, 10.0]);
    let (start, end, radius) = ([0.4, 0.1, -10.0], [0.4, 0.1, 10.0], 0.08);
    let regions = [
        ("boxed", Region::Box { min, max }),
        ("round", Region::Cylinder { start, end, radius }),
    ];
    let text = MOVING.to_string()
        + &mean("boxed", "volume_average", "speed")
        + &in_box("boxed", min, max)
        + &mean("round", "volume_average", "speed")
        + &in_cylinder("round", start, end, radius);
    let mut sim = sim_of(&text);
    let first = regions.each_ref().map(|(_, r)| r.cells(&sim.geom.mesh).unwrap());
    let mut rows = Rows::default();
    for k in 1..=50 {
        sim.step();
        for (name, region) in &regions {
            let (got, want) = (report(&sim, name), anew(&sim, region, "speed"));
            rows.holds(&format!("A6 {name} step {k}"), got.to_bits() == want.to_bits());
        }
    }
    let speed = sim.field("speed").unwrap();
    for ((name, _), old) in regions.iter().zip(&first) {
        let (now, stale) = (report(&sim, name), old.mean(&speed));
        println!("A6 {name}: {now:.6e}, with the cells of the start {stale:.6e}");
        rows.holds(&format!("A6 {name} control"), (stale - now).abs() > 1e-6 * now.abs());
    }
    rows.end();
}

#[test]
fn a7_reports_over_different_regions_do_not_mix() {
    let file = MeshFile::new("a7");
    let (start, end, radius) = ([0.055, 0.03, 0.03], [0.1, 0.05, 0.045], 0.012);
    let (lo, hi) = ([0.061, 0.022, 0.014], [0.098, 0.041, 0.037]);
    let regions = [
        ("a", Region::Box { min: LO, max: HI }),
        ("b", Region::Box { min: lo, max: hi }),
        ("c", Region::Cylinder { start, end, radius }),
        ("d", Region::Zone("narrow".into())),
    ];
    let mut text = constant(&file, 5);
    for (name, table) in [
        ("a", in_box("a", LO, HI)),
        ("b", in_box("b", lo, hi)),
        ("c", in_cylinder("c", start, end, radius)),
        ("d", in_zone("d", "narrow")),
    ] {
        text += &(mean(name, "volume_average", "speed") + &table);
    }
    // definitions that live as long as the run, as its own do
    let defs = ReportDef::from_case(&Case::parse_toml(&text).unwrap());
    let mut sim = sim_of(&text);
    let mut rows = Rows::default();
    for k in 1..=5 {
        sim.step();
        for (name, region) in regions.iter().chain(regions.iter().rev()) {
            let r = defs.iter().find(|r| r.name == *name).unwrap();
            let (got, want) = (sim.eval_report(r).unwrap(), anew(&sim, region, "speed"));
            rows.holds(&format!("A7 {name} iteration {k}"), got.to_bits() == want.to_bits());
        }
    }
    let v = regions.each_ref().map(|(name, _)| report(&sim, name));
    println!("A7: {v:?}");
    for i in 0..4 {
        for j in 0..i {
            rows.holds("A7 the values differ", (v[i] - v[j]).abs() > 1e-9 * v[i].abs());
        }
    }
    rows.end();
}

fn refusals(text: &str) -> Vec<Diagnostic> {
    match Case::parse_toml(text) {
        Err(d) => d,
        Ok(c) => Simulation::new(&c).err().unwrap_or_default(),
    }
}

/// Every text of `faults` is `text` with one replacement and is refused at its path, with its word in the message.
fn refused(rows: &mut Rows, text: &str, faults: &[(&str, &str, &str, &str)]) {
    let ok = refusals(text);
    println!("E1: without a fault: {ok:?}");
    rows.holds("E1 without a fault", ok.is_empty());
    for (from, to, path, word) in faults {
        assert_eq!(text.matches(from).count(), 1, "{from}");
        let d = refusals(&text.replace(from, to));
        println!("E1 {from:?} -> {to:?} at {path}: {d:?}");
        let met = d.iter().any(|d| d.path == *path && d.message.contains(word));
        rows.holds(&format!("E1 {from:?} -> {to:?}"), met);
    }
}

#[test]
fn e1_refusals() {
    let file = MeshFile::new("e1");
    let flow = constant(&file, 5);
    let mut rows = Rows::default();
    let at = "reports.r.region";
    let p = |k: &str| format!("{at}.{k}");
    let boxed = flow.clone() + &mean("r", "mass_average", "speed") + &in_box("r", LO, HI);
    refused(
        &mut rows,
        &boxed,
        &[
            ("shape = \"box\"\n", "", &p("shape"), "name the shape"),
            ("shape = \"box\"", "shape = \"zone\"", &p("box_min"), "does not use"),
            ("shape = \"box\"", "shape = \"zone\"", &p("zone"), "no default"),
            ("box_min = [0.023, 0.012, 0.033]\n", "", &p("box_min"), "no default"),
            ("box_max = [0.087,", "box_max = [0.02,", &p("box_max"), "above"),
            ("box_max = [0.087, ", "box_max = [", &p("box_max"), "[x, y, z]"),
            (
                "[0.087, 0.064, 0.061]\n",
                "[0.087, 0.064, 0.061]\nradius = 0.1\n",
                &p("radius"),
                "does not use",
            ),
            (
                "type = \"mass_average\"",
                "type = \"maximum\"",
                at,
                "does not use this table",
            ),
            (
                "[solver]",
                "[multiphase]\nenabled = true\n[solver]",
                "reports.r.type",
                "multiphase",
            ),
        ],
    );
    // beside the narrow duct the block of mesh P has no cells; and a box far away
    for (lo, hi) in [([0.012, 0.012, 0.012], [0.048, 0.028, 0.028]), ([1.0; 3], [2.0; 3])] {
        let bad = refusals(&(flow.clone() + &mean("r", "volume_average", "p") + &in_box("r", lo, hi)));
        println!("E1 empty box: {bad:?}");
        rows.holds(
            "E1 empty box",
            bad.iter().any(|d| {
                d.path == at && d.message.contains("no cell of the mesh") && d.message.contains("reaches from")
            }),
        );
    }
    refused(
        &mut rows,
        &(flow.clone()
            + &turning("r")
            + "[reports.r.region]\nshape = \"cylinder\"\nstart = [0.05, 0.04, 0.04]\nend = [0.1, 0.05, 0.04]\nradius = 0.02\n"),
        &[
            ("radius = 0.02\n", "", &p("radius"), "above zero"),
            ("start = [0.05, 0.04, 0.04]\n", "", &p("start"), "no default"),
            ("end = [0.1, 0.05, 0.04]", "end = [0.05, 0.04, 0.04]", &p("end"), "same point"),
            ("start = [0.05, 0.04, 0.04]\nend = [0.1,", "start = [5.0, 0.04, 0.04]\nend = [5.1,", at, "no cell of the mesh"),
        ],
    );
    refused(
        &mut rows,
        &(flow + &mean("r", "volume_average", "p") + &in_zone("r", "wide")),
        &[("zone = \"wide\"", "zone = \"nowhere\"", &p("zone"), "nowhere")],
    );
    // a solid: the mass mean refuses it, the volume mean does not
    let solid = constant(&file, 5)
        .replace("algorithm = \"simplec\"", "algorithm = \"simple\"\nfrozen_flow = true")
        .replace("[2.0, 0.5, 0.3]", "[0.0, 0.0, 0.0]")
        .replace("nu = 0.001\n", "nu = 0.001\ncp = 1000.0\nconductivity = 0.03\n")
        + "[energy]\nenabled = true\n[solids.block]\nzone = \"cell_zone\"\ncell_zone = \"narrow\"\nconductivity = 1.0\ndensity = 3.0\nspecific_heat = 1.0\n";
    refused(
        &mut rows,
        &(solid.clone() + &mean("r", "mass_average", "T") + &in_box("r", [0.055, 0.0, 0.0], [0.1, 0.08, 0.08])),
        &[("box_min = [0.055,", "box_min = [0.045,", at, "solid")],
    );
    let whole = solid + &mean("r", "volume_average", "T") + &in_box("r", [0.0; 3], [0.1, 0.08, 0.08]);
    rows.holds("E1 volume mean over a solid", refusals(&whole).is_empty());
    rows.end();
}
