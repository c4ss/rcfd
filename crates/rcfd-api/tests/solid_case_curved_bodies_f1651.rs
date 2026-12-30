//! ADR 1732 amendment 2, F-1651 (parts 2 and 4): second-order cells with curved edges in contact, preload and tie against
//! closed forms. C1 to C6, N2, N3: a shaft in a ring, meshes that do not match, facets ten times as far off the arc as the
//! interference; D1, N4: a preloaded hollow bolt; T1: a tied ring; K4, K5: the key of a body. Every value is printed.

mod curved_ring;

use curved_ring::{msh, rings, Ring};
use rcfd_api::case::Diagnostic;
use rcfd_api::solid_case::{run_solid_case_any, CaseRun, SolidCase, SolidOutcome, SolidRun};
use rcfd_fem::SolidMesh;
use std::f64::consts::PI;
use std::path::{Path, PathBuf};

const FILE: &str = "element_order = \"file\"\n";
const STRAIGHT: &str = "quadratic = true\n";

struct Checks(Vec<String>);

impl Checks {
    fn holds(&mut self, name: &str, ok: bool, detail: &str) {
        println!("{name}: {detail} {}", if ok { "met" } else { "MISSED" });
        if !ok {
            self.0.push(format!("{name}: {detail}"));
        }
    }
    fn at_most(&mut self, name: &str, value: f64, limit: f64) {
        self.holds(name, value <= limit, &format!("{value:.3e} (limit <= {limit:e})"));
    }
    fn finish(self) {
        assert!(self.0.is_empty(), "missed: {:?}", self.0);
    }
}

fn scratch(name: &str) -> PathBuf {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join("f1651b").join(name);
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

fn try_run(dir: &Path, text: &str) -> Result<Box<SolidRun>, Vec<Diagnostic>> {
    let file = dir.join("case.toml");
    std::fs::write(&file, text).unwrap();
    match run_solid_case_any(&file, None)? {
        CaseRun::Solid(r) => Ok(r),
        _ => panic!("not a plain run"),
    }
}

fn run(dir: &Path, text: &str) -> Box<SolidRun> {
    try_run(dir, text).unwrap_or_else(|d| panic!("{d:?}\n{text}"))
}

/// `[constraints.<n>]` of zero displacement, one per `(set, component)`.
fn held(sets: &[(String, &str)]) -> String {
    let one = |(i, (set, k)): (usize, &(String, &str))| {
        format!("[constraints.c{i}]\nset = \"{set}\"\ncomponents = [\"{k}\"]\n\n")
    };
    sets.iter().enumerate().map(one).collect()
}

fn material(name: &str, set: &str, e: f64, nu: f64) -> String {
    format!("[materials.{name}]\nelement_set = \"{set}\"\nyoungs_modulus = {e:?}\npoisson_ratio = {nu:?}\n\n")
}

/// The largest of the values; infinite if one is not a number.
fn worst(values: impl IntoIterator<Item = f64>) -> f64 {
    values
        .into_iter()
        .fold(0.0, |m, v| if v.is_nan() { f64::INFINITY } else { v.max(m) })
}

/// The point array `name` of `.vtu` text.
fn array(vtu: &str, name: &str) -> Vec<f64> {
    let at = vtu
        .find(&format!("Name=\"{name}\""))
        .unwrap_or_else(|| panic!("no array {name}"));
    let body = &vtu[at + vtu[at..].find('>').unwrap() + 1..];
    let numbers = body[..body.find('<').unwrap()].split_whitespace();
    numbers.map(|x| x.parse().unwrap()).collect()
}

/// Bore and rim of the shaft, rim of the ring, width; moduli and Poisson's ratios of shaft and ring (ADR 1677).
const RADII: [f64; 3] = [0.02, 0.04, 0.07];
const WIDTH: f64 = 0.005;
const E: [f64; 2] = [2.1e11, 7.0e10];
const NU: [f64; 2] = [0.3, 0.33];
/// The interference or the clearance.
const FIT: f64 = 2.0e-5;

/// The pressure of the fit for the interference `i`.
fn fit_pressure(i: f64) -> f64 {
    let [a, b, c] = RADII.map(|r| r * r);
    let shaft = ((b + a) / (b - a) - NU[0]) / E[0];
    let ring = ((c + b) / (c - b) + NU[1]) / E[1];
    i / (RADII[1] * (ring + shaft))
}

/// How far the rim of the free shaft moves out under the pressure `q` in its bore.
fn growth(q: f64) -> f64 {
    let [a, b, _] = RADII.map(|r| r * r);
    2.0 * q * a * RADII[1] / (E[0] * (b - a))
}

struct Fit {
    tets: bool,
    bodies: bool,
    keys: &'static str,
    /// Cells of the shaft and of the ring.
    cells: [[usize; 3]; 2],
    /// Added to the radius of the bore of the ring.
    clearance: f64,
    interference: f64,
    /// The pressure in the bore of the shaft.
    inside: f64,
    /// The first surface of the contact is that of the ring.
    ring_first: bool,
}

const COARSE: Fit = Fit {
    tets: true,
    bodies: false,
    keys: FILE,
    cells: [[3, 8, 1], [4, 10, 2]],
    clearance: 0.0,
    interference: FIT,
    inside: 0.0,
    ring_first: true,
};

impl Fit {
    /// The first surface of the contact, by the name of its set.
    fn first(&self) -> String {
        let (part, side) = if self.ring_first {
            ("ring", "bore")
        } else {
            ("shaft", "rim")
        };
        self.set(part, side)
    }

    fn set(&self, part: &str, side: &str) -> String {
        let body = if self.bodies { format!("{part}.") } else { String::new() };
        format!("{body}{part}_{side}")
    }

    /// Writes the meshes into `dir` and gives the case.
    fn case(&self, dir: &Path) -> String {
        let shaft = Ring {
            name: "shaft",
            radii: [RADII[0], RADII[1]],
            high: WIDTH,
            cells: self.cells[0],
        };
        let ring = Ring {
            name: "ring",
            radii: [RADII[1] + self.clearance, RADII[2]],
            high: WIDTH,
            cells: self.cells[1],
        };
        let keys = self.keys;
        let (meshes, element_sets) = if self.bodies {
            std::fs::write(dir.join("shaft.msh"), rings(&[shaft], self.tets)).unwrap();
            std::fs::write(dir.join("ring.msh"), rings(&[ring], self.tets)).unwrap();
            let one = |n: &str| format!("[bodies.{n}]\nfile = \"{n}.msh\"\n{keys}\n");
            (one("ring") + &one("shaft"), ["shaft.shaft", "ring.ring"])
        } else {
            std::fs::write(dir.join("fit.msh"), rings(&[ring, shaft], self.tets)).unwrap();
            let one = format!("[mesh]\nsource = \"file\"\nfile = \"fit.msh\"\n{keys}\n");
            (one, ["shaft", "ring"])
        };
        let sets: Vec<(String, &str)> = ["ring", "shaft"]
            .into_iter()
            .flat_map(|p| [("y0", "y"), ("x0", "x"), ("low", "z")].map(|(side, k)| (self.set(p, side), k)))
            .collect();
        let mut text = meshes + "[output]\nvtu = \"fit.vtu\"\n\n";
        text += &material("shaft", element_sets[0], E[0], NU[0]);
        text += &material("ring", element_sets[1], E[1], NU[1]);
        text += &held(&sets);
        if self.inside > 0.0 {
            let (set, q) = (self.set("shaft", "bore"), self.inside);
            text += &format!("[loads.inside]\nkind = \"pressure\"\nset = \"{set}\"\npressure = {q:?}\n\n");
        }
        let mut surfaces = [self.set("ring", "bore"), self.set("shaft", "rim")];
        if !self.ring_first {
            surfaces.reverse();
        }
        text += &format!("[contacts.fit]\nsurfaces = {surfaces:?}\n");
        if self.interference > 0.0 {
            text += &format!("interference = {:?}\n", self.interference);
        }
        text
    }

    /// The normal force of the report and the mean pressure.
    fn load(&self, r: &SolidRun) -> [f64; 2] {
        println!("fit {}", r.report["contacts"]["fit"]);
        let mesh = r.setup.model.mesh();
        let faces = mesh.surface_set(&self.first()).unwrap();
        let area: f64 = faces.iter().map(|&f| mesh.face_area(f)).sum();
        let force = r.report["contacts"]["fit"]["normal_force"].as_f64().unwrap();
        [force, force / area]
    }
}

#[test]
fn c1_c2_n2_a_shaft_pressed_into_a_ring_on_curved_cells() {
    let mut c = Checks(Vec::new());
    let exact = fit_pressure(FIT);
    println!("C1 closed form {exact:.6e} Pa");
    let mut forces = Vec::new();
    for (name, tets, bodies) in [
        ("Tet10, one file", true, false),
        ("Tet10, bodies", true, true),
        ("Hex20, bodies", false, true),
    ] {
        let fit = Fit { tets, bodies, ..COARSE };
        let dir = scratch(&format!("c1-{tets}-{bodies}"));
        let [force, mean] = fit.load(&run(&dir, &fit.case(&dir)));
        println!("C1 {name}: mean pressure {:.3e} off", mean / exact - 1.0);
        c.at_most(&format!("C1 {name}"), (mean / exact - 1.0).abs(), 0.01);
        forces.push(force);
    }
    c.at_most("C2", (forces[0] / forces[1] - 1.0).abs(), 1e-6);
    let straight = Fit {
        keys: STRAIGHT,
        ..COARSE
    };
    let dir = scratch("n2");
    match try_run(&dir, &straight.case(&dir)) {
        Ok(r) => {
            let off = (straight.load(&r)[1] / exact - 1.0).abs();
            c.holds("N2", off > 0.2, &format!("{off:.3e} (limit > 0.2)"));
        }
        Err(e) => c.holds("N2", unsolved(&e), &format!("{e:?}")),
    }
    c.finish();
}

fn unsolved(e: &[Diagnostic]) -> bool {
    e.iter().any(|d| d.message.contains("not converged"))
}

/// The gaps at the nodes of the first surface.
fn gaps(fit: &Fit, dir: &Path, r: &SolidRun) -> Vec<f64> {
    let gap = array(&std::fs::read_to_string(dir.join("fit.vtu")).unwrap(), "contact_gap");
    let nodes = r.setup.model.mesh().surface_set_nodes(&fit.first()).unwrap();
    nodes.iter().map(|&n| gap[n]).collect()
}

#[test]
fn c3_c4_n3_a_clearance_smaller_than_the_facets_closes_under_pressure() {
    let mut c = Checks(Vec::new());
    let loose = |inside: f64, keys: &'static str| Fit {
        clearance: FIT,
        interference: 0.0,
        inside,
        keys,
        ..COARSE
    };
    let open = loose(1.0e8, FILE);
    let want = FIT - growth(open.inside);
    let off = |v: &[f64]| worst(v.iter().map(|g| (g - want).abs()));
    let dir = scratch("c3");
    let r = run(&dir, &open.case(&dir));
    let found = off(&gaps(&open, &dir, &r));
    println!("C3 gap {want:.6e} m");
    c.at_most("C3 gap, m", found, 4.0e-7);
    c.at_most("C3 force", open.load(&r)[0].abs(), 0.0);

    let closed = loose(3.0e8, FILE);
    let dir = scratch("c4");
    let exact = fit_pressure(growth(closed.inside) - FIT);
    let mean = closed.load(&run(&dir, &closed.case(&dir)))[1];
    println!(
        "C4 closed form {exact:.6e} Pa, mean pressure {:.3e} off",
        mean / exact - 1.0
    );
    c.at_most("C4", (mean / exact - 1.0).abs(), 0.02);

    let straight = loose(1.0e8, STRAIGHT);
    let dir = scratch("n3");
    match try_run(&dir, &straight.case(&dir)) {
        Ok(r) => {
            let far = off(&gaps(&straight, &dir, &r));
            c.holds("N3", far > 1.0e-5, &format!("{far:.3e} m (limit > 1e-5)"));
        }
        Err(e) => c.holds("N3", unsolved(&e), &format!("{e:?}")),
    }
    c.finish();
}

/// The fit of P3 of ADR 1677, 32 cells round the quarter, with `along` cells along the axis of the ring and 2 along that of
/// the shaft: the largest distance of a nodal pressure from the closed form, over it.
fn nodal_pressures(name: &str, along: usize) -> f64 {
    let fit = Fit {
        cells: [[4, 32, 2], [5, 32, along]],
        ring_first: false,
        ..COARSE
    };
    let dir = scratch(name);
    let r = run(&dir, &fit.case(&dir));
    let exact = fit_pressure(FIT);
    println!("{name} mean pressure {:.3e} off", fit.load(&r)[1] / exact - 1.0);
    let pressure = array(
        &std::fs::read_to_string(dir.join("fit.vtu")).unwrap(),
        "contact_pressure",
    );
    let mesh = r.setup.model.mesh();
    let nodes = mesh.surface_set_nodes(&fit.first()).unwrap();
    let off = |n: usize| pressure[n] / exact - 1.0;
    let by_size = |a: &&usize, b: &&usize| off(**a).total_cmp(&off(**b));
    for n in [nodes.iter().min_by(by_size), nodes.iter().max_by(by_size)]
        .into_iter()
        .flatten()
    {
        println!("{name} {:.3e} at {:?}", off(*n), mesh.nodes()[*n]);
    }
    worst(nodes.iter().map(|&n| off(n).abs()))
}

#[test]
#[ignore = "known miss of ADR 1732 amendment 4 (hosted runs 52296467267, 52296471423): the worst nodal pressure is 7.9e-2 off the closed form (limit 5e-2); the mean is 5e-6 off"]
fn c5_every_nodal_pressure_of_the_fit_with_32_cells_round_the_quarter_known_miss() {
    let mut c = Checks(Vec::new());
    c.at_most("C5", nodal_pressures("C5", 1), 0.05);
    c.finish();
}

#[test]
fn c6_every_nodal_pressure_where_the_faces_match_along_the_axis() {
    let mut c = Checks(Vec::new());
    c.at_most("C6", nodal_pressures("C6", 2), 0.05);
    c.finish();
}

#[test]
fn d1_n4_a_hollow_bolt_with_curved_cells_is_preloaded() {
    let mut c = Checks(Vec::new());
    let (radii, high, e, force) = ([0.01, 0.02], 0.04, 2.0e11, 1.0e4);
    let area = PI * (radii[1] * radii[1] - radii[0] * radii[0]) / 4.0;
    let shorter = force * high / (e * area);
    let dir = scratch("d1");
    let bolt = Ring {
        name: "bolt",
        radii,
        high,
        cells: [2, 8, 4],
    };
    std::fs::write(dir.join("bolt.msh"), rings(&[bolt], true)).unwrap();
    let mesh = "[mesh]\nsource = \"file\"\nfile = \"bolt.msh\"\n";
    let surface = |p: &str| format!("surface = \"{p}bolt_mid\"\n");
    let plane = format!("origin = [0.0, 0.0, {:?}]\nnormal = [0.0, 0.0, 1.0]\n", 0.5 * high);
    for (name, head, p, section, curved) in [
        ("the key", format!("{mesh}{FILE}"), "", surface(""), true),
        ("prisms", format!("{mesh}prisms = true\n"), "", surface(""), true),
        ("a plane", format!("{mesh}{FILE}"), "", plane, true),
        (
            "a body",
            format!("[bodies.b]\nfile = \"bolt.msh\"\n{FILE}"),
            "b.",
            surface("b."),
            true,
        ),
        ("straight edges", format!("{mesh}{STRAIGHT}"), "", surface(""), false),
    ] {
        let sets = [("y0", "y"), ("x0", "x"), ("low", "z"), ("high", "z")].map(|(s, k)| (format!("{p}bolt_{s}"), k));
        let text = format!(
            "{head}\n{}{}[preloads.pull]\nelement_set = \"{p}bolt\"\n{section}force = {force:?}\n",
            material("steel", &format!("{p}bolt"), e, 0.3),
            held(&sets)
        );
        let r = run(&dir, &text);
        let said = &r.report["preloads"]["pull"];
        println!("D1 {name}: {said}, closed form {area:.9e} m^2, {shorter:.9e} m");
        let off = |key: &str, want: f64| (said[key].as_f64().unwrap() / want - 1.0).abs();
        if curved {
            c.at_most(&format!("D1 {name}: area"), off("area", area), 1e-5);
            c.at_most(&format!("D1 {name}: shortening"), off("shortening", shorter), 1e-5);
        } else {
            let a = off("area", area);
            c.holds("N4", a > 5e-3, &format!("{a:.3e} (limit > 5e-3)"));
        }
    }
    c.finish();
}

#[test]
fn t1_two_rings_tied_on_a_round_surface_are_one() {
    let mut c = Checks(Vec::new());
    let (a, b, nu, e, q) = (1.0, 2.0, 0.3, 2.0e11, 1.0e6);
    let want = q * a * (1.0 + nu) * ((1.0 - 2.0 * nu) * a * a + b * b) / (e * (b * b - a * a));
    let dir = scratch("t1");
    for (name, radii, cells) in [("inner", [a, 1.5], [2, 8, 1]), ("outer", [1.5, b], [2, 10, 2])] {
        let part = Ring {
            name: "r",
            radii,
            high: 0.25,
            cells,
        };
        std::fs::write(dir.join(format!("{name}.msh")), rings(&[part], true)).unwrap();
    }
    let one = |n: &str| format!("[bodies.{n}]\nfile = \"{n}.msh\"\n{FILE}\n");
    let sets: Vec<(String, &str)> = ["inner", "outer"]
        .into_iter()
        .flat_map(|p| [("y0", "y"), ("x0", "x"), ("low", "z"), ("high", "z")].map(|(s, k)| (format!("{p}.r_{s}"), k)))
        .collect();
    let text = format!(
        "{}{}{}{}[loads.inside]\nkind = \"pressure\"\nset = \"inner.r_bore\"\npressure = {q:?}\n\n[ties.joint]\nsurfaces = \
         [\"outer.r_bore\", \"inner.r_rim\"]\n",
        one("inner"),
        one("outer"),
        material("steel", "all", e, nu),
        held(&sets)
    );
    let r = run(&dir, &text);
    println!("T1 {}", r.report["ties"]);
    let SolidOutcome::Static { result, .. } = &r.outcome else {
        panic!("not static")
    };
    let mesh = r.setup.model.mesh();
    let bore = mesh.surface_set_nodes("inner.r_bore").unwrap();
    let radial = |&n: &usize| {
        let (p, u) = (mesh.nodes()[n], result.displacement(n));
        (p[0] * u[0] + p[1] * u[1]) / p[0].hypot(p[1])
    };
    let mean = bore.iter().map(radial).sum::<f64>() / bore.len() as f64;
    println!("T1 {mean:.6e} m of {want:.6e}");
    c.at_most("T1", (mean / want - 1.0).abs(), 0.01);
    c.finish();
}

fn same(a: &SolidMesh, b: &SolidMesh) -> bool {
    let bits = |m: &SolidMesh| -> Vec<[u64; 3]> { m.nodes().iter().map(|p| p.map(f64::to_bits)).collect() };
    let cells =
        |m: &SolidMesh| -> Vec<Vec<usize>> { (0..m.n_elements()).map(|e| m.element_nodes(e).to_vec()).collect() };
    bits(a) == bits(b) && cells(a) == cells(b)
}

#[test]
fn k4_k5_the_key_of_a_body() {
    let mut c = Checks(Vec::new());
    let dir = scratch("k4");
    let steel = material("steel", "all", 2.0e11, 0.3);
    let hold = |set: &str| format!("[constraints.c]\nset = \"{set}\"\ncomponents = [\"x\", \"y\", \"z\"]\n");
    let build = |text: String| SolidCase::parse_toml_in(&text, &dir).and_then(|c| c.build());
    let ring = Ring {
        name: "r",
        radii: [1.0, 2.0],
        high: 0.25,
        cells: [1, 4, 1],
    };
    std::fs::write(dir.join("r.msh"), rings(&[ring], true)).unwrap();
    let body = |rows: &str| build(format!("[bodies.a]\n{rows}\n{steel}{}", hold("a.r_low")));
    let single = build(format!(
        "[mesh]\nsource = \"file\"\nfile = \"r.msh\"\n{FILE}\n{steel}{}",
        hold("r_low")
    ))
    .unwrap();
    let as_body = body(&format!("file = \"r.msh\"\n{FILE}")).unwrap();
    let equal = same(single.model.mesh(), as_body.model.mesh()) && as_body.mesh_warnings.is_empty();
    c.holds("K4", equal, "the mesh of [mesh]");

    let said = body("file = \"r.msh\"\n").unwrap().mesh_warnings;
    let ok = matches!(&said[..], [d] if d.path == "bodies.a.file" && d.line == Some(2)
        && d.message.contains("bodies.a.element_order = \"file\"") && !d.message.contains("mesh.element_order"));
    c.holds("K5 warning", ok, &format!("{said:?}"));

    // a tetrahedron folded at a node by the middle of its first edge
    let folded = [
        [0.0; 3],
        [1.0, 0.0, 0.0],
        [0.0, 1.0, 0.0],
        [0.0, 0.0, 1.0],
        [0.8, 0.0, 0.0],
        [0.5, 0.5, 0.0],
        [0.0, 0.5, 0.0],
        [0.0, 0.0, 0.5],
        [0.5, 0.0, 0.5],
        [0.0, 0.5, 0.5],
    ];
    let elements = ["11 2 1 1 1 2 3 4 5 6 7 8 9 10".into(), "9 2 2 2 1 4 3 8 10 7".into()];
    let names = ["3 1 \"r\"".into(), "2 2 \"r_low\"".into()];
    std::fs::write(dir.join("folded.msh"), msh(&names, &folded, &elements)).unwrap();
    let boxed = "lengths = [1.0, 1.0, 1.0]\ndivisions = [1, 1, 1]\n";
    let key = "bodies.a.element_order";
    for (name, rows, path, words) in [
        ("a box", format!("{boxed}{FILE}"), key, "applies to a Gmsh"),
        (
            "another value",
            "file = \"r.msh\"\nelement_order = \"second\"\n".into(),
            key,
            "",
        ),
        (
            "an Exodus file",
            format!("file = \"r.exo\"\n{FILE}"),
            key,
            "applies to a Gmsh",
        ),
        (
            "quadratic",
            format!("file = \"r.msh\"\n{FILE}{STRAIGHT}"),
            key,
            "leave out bodies.a.quadratic",
        ),
        (
            "folded",
            format!("file = \"folded.msh\"\n{FILE}"),
            "bodies.a.file",
            "fold this cell",
        ),
    ] {
        let e = body(&rows).err().unwrap_or_default();
        let ok = e
            .iter()
            .any(|d| d.path == path && d.line.is_some() && d.message.contains(words));
        c.holds(&format!("K5 {name}"), ok, &format!("{e:?}"));
    }
    c.finish();
}
