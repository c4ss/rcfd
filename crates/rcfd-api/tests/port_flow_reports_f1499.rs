//! ADR 1624, F-1499: the reports `discharge_coefficient`, `flow_coefficient`, `tumble_ratio` and `swirl_ratio` of the case file
//! against the library `rcfd_post::port_flow` fed with sums that this test makes itself, on a mesh read from a file (R1 to R6);
//! the refusals (E1, E2); what stays as it was (K1, K2); the way of the assistant tools (S1). Mesh P is a narrow duct that opens
//! into a wide one, with the patches `inlet`, `outlet`, `walls` and the cell zones `port` and `cylinder`. Every case text is made
//! by `format!`.

use rcfd_api::case::{Case, Diagnostic};
use rcfd_api::service::{Service, ServiceConfig};
use rcfd_api::sim::{build_mesh, Simulation};
use rcfd_core::vec3::{self, Vec3};
use rcfd_io::native_mesh::{write_file, NativeMesh};
use rcfd_mesh::gen::{annulus_3d_sector, box_mesh, Grading};
use rcfd_mesh::{subset, Mesh};
use rcfd_post::port_flow::{discharge_coefficient_compressible, flow_coefficients_incompressible, rotation_ratio};
use serde_json::{json, Value};
use std::path::{Path, PathBuf};

const LIMIT: f64 = 1e-12;
const AXIS: Vec3 = [1.0, 0.2, 0.0];
const CENTRE: Vec3 = [0.06, 0.03, 0.02];

/// A folder of its own, deleted at the end of the test.
struct Folder(PathBuf);

impl Folder {
    fn new(tag: &str) -> Folder {
        let d = std::env::temp_dir().join(format!("rcfd_f1499_{}_{tag}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        Folder(d)
    }

    /// `mesh` as a mesh file; its path as a TOML string.
    fn file(&self, mesh: Mesh) -> String {
        let path = self.0.join("mesh.rcfdmesh");
        let native = NativeMesh {
            mesh: Some(mesh),
            ..Default::default()
        };
        write_file(&path, &native).unwrap();
        slashed(&path)
    }
}

impl Drop for Folder {
    fn drop(&mut self) {
        if let Err(e) = std::fs::remove_dir_all(&self.0) {
            eprintln!("{}: {e}", self.0.display());
        }
    }
}

fn slashed(p: &Path) -> String {
    p.to_str().unwrap().replace('\\', "/")
}

/// Mesh P: of a box of 12 x 8 x 8 cells of 1 cm the outer layer is cut away, and the corners around the port. The cut faces take
/// the names of the groups.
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
    let at = |port: bool| -> Vec<usize> {
        let x = m.cell_centres();
        (0..m.n_cells()).filter(|&c| (x[c][0] < 0.05) == port).collect()
    };
    let (port, cylinder) = (at(true), at(false));
    m.add_cell_zone("port", port).unwrap();
    m.add_cell_zone("cylinder", cylinder).unwrap();
    let names: Vec<&str> = m.patches().iter().map(|p| p.name.as_str()).collect();
    assert_eq!(names, ["inlet", "outlet", "walls"]);
    m
}

/// The constant-density run of R1 without reports.
fn constant(file: &str) -> String {
    format!(
        r#"[mesh]
source = "file"
file = "{file}"
[physics]
rho = 1.2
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
max_iterations = 5
"#
    )
}

/// The density-based run of R2 without reports.
fn density_based(file: &str) -> String {
    format!(
        r#"[mesh]
source = "file"
file = "{file}"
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
"#
    )
}

/// The pressure-based ideal-gas run of R3 without reports.
fn ideal_gas(file: &str) -> String {
    format!(
        r#"[mesh]
source = "file"
file = "{file}"
[fluid]
density = "ideal_gas"
gas_constant = 287.0
[energy]
enabled = true
relax = 0.9
[initial]
velocity = [30.0, 5.0, 3.0]
temperature = 300.0
pressure = 101700.0
[boundaries.inlet]
inlet = "stagnation"
total_pressure_value = 102500.0
temperature_value = 300.0
velocity = "zero_gradient"
[boundaries.outlet]
velocity = "zero_gradient"
pressure = "fixed"
pressure_value = 101325.0
temperature = "zero_gradient"
[boundaries.walls]
velocity = "symmetry"
[solver]
algorithm = "simplec"
convection = "upwind"
max_iterations = 5
"#
    )
}

/// The reference values of the tests: area, pressures, density, temperature, gas constant, gamma.
const A: f64 = 3.1e-4;
const P0: f64 = 105000.0;
const P1: f64 = 101325.0;
const RHO: f64 = 1.2;
const T0: f64 = 300.0;
const R: f64 = 287.0;
const G: f64 = 1.4;

fn incompressible(name: &str, patch: &str, flow: &str) -> String {
    format!(
        "[reports.{name}]\ntype = \"discharge_coefficient\"\npatch = \"{patch}\"\n[reports.{name}.port_flow]\nform = \"incompressible\"\n\
         reference_area = {A}\nflow = \"{flow}\"\nupstream_pressure = {P0:.1}\ndownstream_pressure = {P1:.1}\ndensity = {RHO}\n"
    )
}

fn flow_coefficient(name: &str, patch: &str, flow: &str) -> String {
    incompressible(name, patch, flow)
        .replace("discharge_coefficient", "flow_coefficient")
        .replace("form = \"incompressible\"\n", "")
}

fn compressible(name: &str, patch: &str, flow: &str) -> String {
    incompressible(name, patch, flow)
        .replace("incompressible", "compressible")
        .replace(
            &format!("density = {RHO}\n"),
            &format!("upstream_temperature = {T0:.1}\ngas_constant = {R:.1}\ngamma = {G}\n"),
        )
}

fn rotation(name: &str, kind: &str, axis: Vec3, centre: Vec3, speed: f64, zone: &str) -> String {
    format!(
        "[reports.{name}]\ntype = \"{kind}\"\n[reports.{name}.port_flow]\naxis = {axis:?}\ncentre = {centre:?}\n\
         reference_speed = {speed:?}\nzone = \"{zone}\"\n"
    )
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

fn report(sim: &Simulation, name: &str) -> Result<f64, String> {
    let all = sim.report_values();
    let (_, r) = all.into_iter().find(|(n, _)| n == name).expect("the report");
    r.map(|v| {
        assert_eq!(v.unit, "", "{name}");
        v.value
    })
}

/// The mass flow out of the domain, summed here.
fn mass_flow(sim: &Simulation, patch: &str, rho: f64) -> f64 {
    let faces = sim.geom.mesh.patch(patch).unwrap().faces();
    rho * faces.map(|f| sim.flux()[f]).sum::<f64>()
}

/// Prints and collects rows `|a - b| <= LIMIT |b|`.
#[derive(Default)]
struct Rows(Vec<String>);

impl Rows {
    fn equal(&mut self, id: &str, got: f64, want: f64) {
        let rel = (got - want).abs() / want.abs();
        let met = rel <= LIMIT;
        println!(
            "{id}: {got:.15e} against {want:.15e}, relative {rel:.2e}: {}",
            if met { "met" } else { "MISSED" }
        );
        self.holds(id, met);
    }

    fn holds(&mut self, id: &str, ok: bool) {
        if !ok {
            self.0.push(id.into());
        }
    }

    fn end(self) {
        assert!(self.0.is_empty(), "missed: {:?}", self.0);
    }
}

fn cd_incompressible(mdot: f64) -> f64 {
    flow_coefficients_incompressible(mdot / RHO, A, A, P0 - P1, RHO)
        .unwrap()
        .cd
}

fn cd_compressible(mdot: f64) -> f64 {
    discharge_coefficient_compressible(mdot, A, R, T0, P0, P1, G).unwrap()
}

/// The ratio over the cells of a zone, by the definition: angular momentum over moment of inertia over the speed.
fn ratio_of_zone(sim: &Simulation, zone: &str, rho: &[f64], speed: f64) -> f64 {
    let m = &sim.geom.mesh;
    let a = vec3::unit(AXIS);
    let (mut l, mut i) = (0.0, 0.0);
    for &c in &m.cell_zone(zone).unwrap().ids {
        let mass = rho[c] * m.cell_volumes()[c];
        let arm = vec3::cross(a, vec3::sub(m.cell_centres()[c], CENTRE));
        l += mass * vec3::dot(arm, sim.velocity().values[c]);
        i += mass * vec3::dot(arm, arm);
    }
    l / i / speed
}

fn rotations() -> String {
    rotation("tumble", "tumble_ratio", AXIS, CENTRE, 50.0, "")
        + &rotation("swirl", "swirl_ratio", AXIS, CENTRE, 50.0, "")
        + &rotation("swirl_cylinder", "swirl_ratio", AXIS, CENTRE, 50.0, "cylinder")
}

fn check_rotations(rows: &mut Rows, id: &str, sim: &Simulation, rho: &[f64]) {
    let whole = rotation_ratio(&sim.geom.mesh, rho, &sim.velocity().values, CENTRE, AXIS, 50.0).unwrap();
    rows.equal(&format!("{id} tumble"), report(sim, "tumble").unwrap(), whole);
    rows.equal(&format!("{id} swirl"), report(sim, "swirl").unwrap(), whole);
    let zone = ratio_of_zone(sim, "cylinder", rho, 50.0);
    rows.equal(&format!("{id} zone"), report(sim, "swirl_cylinder").unwrap(), zone);
    rows.holds(
        "the zone differs from the whole",
        (zone - whole).abs() > 1e-6 * whole.abs(),
    );
}

#[test]
fn r1_r4_k2_constant_density() {
    let d = Folder::new("r1");
    let base = constant(&d.file(mesh_p()));
    let text = base.clone()
        + &incompressible("cd_in", "inlet", "in")
        + &incompressible("cd_out", "outlet", "out")
        + &flow_coefficient("cf_in", "inlet", "in")
        + &flow_coefficient("cf_out", "outlet", "out")
        + &rotations();
    let sim = stepped(&text);
    let mut rows = Rows::default();
    for (side, patch, sign) in [("in", "inlet", -1.0), ("out", "outlet", 1.0)] {
        let want = cd_incompressible(sign * mass_flow(&sim, patch, RHO));
        rows.equal(
            &format!("R1 cd_{side}"),
            report(&sim, &format!("cd_{side}")).unwrap(),
            want,
        );
        rows.equal(
            &format!("R1 cf_{side}"),
            report(&sim, &format!("cf_{side}")).unwrap(),
            want,
        );
    }
    check_rotations(&mut rows, "R4", &sim, &vec![RHO; sim.geom.n_cells()]);
    let plain = stepped(&base);
    let bits = |v: &[f64]| v.iter().map(|x| x.to_bits()).collect::<Vec<_>>();
    let same = bits(plain.flux()) == bits(sim.flux())
        && bits(&plain.pressure().values) == bits(&sim.pressure().values)
        && bits(plain.velocity().values.as_flattened()) == bits(sim.velocity().values.as_flattened());
    println!("K2: the run without the reports has the same bits: {same}");
    rows.holds("K2", same);
    rows.end();
}

#[test]
fn r2_r4_density_based_solver() {
    let d = Folder::new("r2");
    let text = density_based(&d.file(mesh_p()))
        + &compressible("cd", "outlet", "out")
        + &compressible("cd_in", "inlet", "in")
        + &incompressible("cd_low_speed", "outlet", "out")
        + &rotations();
    let sim = stepped(&text);
    let mut rows = Rows::default();
    let (out, inlet) = (mass_flow(&sim, "outlet", 1.0), -mass_flow(&sim, "inlet", 1.0));
    rows.equal("R2 cd", report(&sim, "cd").unwrap(), cd_compressible(out));
    rows.equal("R2 cd_in", report(&sim, "cd_in").unwrap(), cd_compressible(inlet));
    rows.equal(
        "R2 cd_low_speed",
        report(&sim, "cd_low_speed").unwrap(),
        cd_incompressible(out),
    );
    let rho = sim.field("rho").unwrap();
    rows.holds("the density varies", rho.iter().any(|r| r != &rho[0]));
    check_rotations(&mut rows, "R4", &sim, &rho);
    rows.end();
}

#[test]
fn r3_ideal_gas_with_the_pressure_based_solver() {
    let d = Folder::new("r3");
    let text = ideal_gas(&d.file(mesh_p()))
        + &compressible("cd", "outlet", "out")
        + &incompressible("cd_low_speed", "outlet", "out")
        + &rotations();
    let sim = stepped(&text);
    let mut rows = Rows::default();
    let out = mass_flow(&sim, "outlet", 1.0);
    rows.equal("R3 cd", report(&sim, "cd").unwrap(), cd_compressible(out));
    rows.equal(
        "R3 cd_low_speed",
        report(&sim, "cd_low_speed").unwrap(),
        cd_incompressible(out),
    );
    check_rotations(&mut rows, "R3", &sim, &sim.field("rho").unwrap());
    rows.end();
}

/// `3 rad/s` about the x axis through (0, 0.04, 0.04), from the start state.
#[test]
fn r5_rigid_rotation() {
    let d = Folder::new("r5");
    let centre = [0.0, 0.04, 0.04];
    let text = constant(&d.file(mesh_p()))
        + "[initial]\nvelocity_expression_y = \"-3 [1/s] * (z - 0.04 [m])\"\nvelocity_expression_z = \"3 [1/s] * (y - 0.04 [m])\"\n"
        + &rotation("whole", "swirl_ratio", [2.0, 0.0, 0.0], centre, 2.0, "")
        + &rotation("zone", "swirl_ratio", [1.0, 0.0, 0.0], centre, 2.0, "port")
        + &rotation("back", "swirl_ratio", [1.0, 0.0, 0.0], centre, -2.0, "port")
        + &rotation("normal", "tumble_ratio", [0.0, 1.0, 0.0], centre, 2.0, "");
    let sim = sim_of(&text);
    let mut rows = Rows::default();
    rows.equal("R5 whole", report(&sim, "whole").unwrap(), 1.5);
    rows.equal("R5 zone", report(&sim, "zone").unwrap(), 1.5);
    rows.equal("R5 back", report(&sim, "back").unwrap(), -1.5);
    let normal = report(&sim, "normal").unwrap();
    println!("R5 about a normal axis: {normal:.3e}");
    rows.holds("R5 normal", (normal - 1.5).abs() > 0.1);
    rows.end();
}

/// Mesh G, a bar of hexahedra made by Gmsh: in at the end x = 0, out at the other.
#[test]
fn r6_a_file_of_gmsh() {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../rcfd-io/tests/data/calculix_every_face_hex8.msh");
    let head = format!("[mesh]\nsource = \"file\"\nfile = \"{}\"\n", slashed(&path));
    let mesh = build_mesh(&Case::parse_toml(&head).unwrap()).unwrap();
    let mut text = head + "[physics]\nrho = 1.2\nnu = 0.01\n[solver]\nalgorithm = \"simplec\"\nmax_iterations = 5\n";
    let (mut inlet, mut outlet) = (String::new(), String::new());
    for p in mesh.patches() {
        let s = p
            .faces()
            .fold([0.0; 3], |s, f| vec3::add(s, mesh.face_area_vectors()[f]));
        let end = s[0].abs() > 0.9 * vec3::norm(s);
        text += &format!("[boundaries.\"{}\"]\n", p.name);
        text += match (end, s[0] < 0.0) {
            (true, true) => "velocity = \"fixed\"\nvelocity_value = [1.0, 0.2, 0.1]\n",
            (true, false) => "velocity = \"zero_gradient\"\npressure = \"fixed\"\n",
            _ => "velocity = \"fixed\"\n",
        };
        if end {
            *(if s[0] < 0.0 { &mut inlet } else { &mut outlet }) = p.name.clone();
        }
    }
    println!(
        "R6: in through '{inlet}', out through '{outlet}', {} cells",
        mesh.n_cells()
    );
    let zone = &mesh.cell_zones()[0];
    assert_eq!(zone.ids.len(), mesh.n_cells());
    text += &incompressible("cd", &inlet, "in");
    text += &flow_coefficient("cf", &outlet, "out");
    text += &rotation("swirl", "swirl_ratio", AXIS, CENTRE, 50.0, &zone.name);
    let sim = stepped(&text);
    let mut rows = Rows::default();
    rows.equal(
        "R6 cd",
        report(&sim, "cd").unwrap(),
        cd_incompressible(-mass_flow(&sim, &inlet, RHO)),
    );
    rows.equal(
        "R6 cf",
        report(&sim, "cf").unwrap(),
        cd_incompressible(mass_flow(&sim, &outlet, RHO)),
    );
    let rho = vec![RHO; mesh.n_cells()];
    let swirl = rotation_ratio(&sim.geom.mesh, &rho, &sim.velocity().values, CENTRE, AXIS, 50.0).unwrap();
    rows.equal("R6 swirl", report(&sim, "swirl").unwrap(), swirl);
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
        let met = d.iter().any(|d| d.path == *path && d.message.contains(word));
        println!(
            "E1 {from:?} -> {to:?} at {path}: {}: {d:?}",
            if met { "met" } else { "MISSED" }
        );
        rows.holds(&format!("E1 {from:?} -> {to:?}"), met);
    }
}

#[test]
fn e1_refusals() {
    let d = Folder::new("e1");
    let file = d.file(mesh_p());
    let mut rows = Rows::default();
    let flow = constant(&file);
    let at = "reports.r.port_flow";
    let p = |k: &str| format!("{at}.{k}");
    refused(
        &mut rows,
        &(flow.clone() + &incompressible("r", "outlet", "out")),
        &[
            ("form = \"incompressible\"\n", "", &p("form"), "name the form"),
            ("reference_area = 0.00031\n", "", &p("reference_area"), "no default"),
            (
                "reference_area = 0.00031",
                "reference_area = -1.0",
                &p("reference_area"),
                "",
            ),
            (
                "upstream_pressure = 105000.0\n",
                "",
                &p("upstream_pressure"),
                "no default",
            ),
            (
                "downstream_pressure = 101325.0\n",
                "",
                &p("downstream_pressure"),
                "no default",
            ),
            (
                "downstream_pressure = 101325.0",
                "downstream_pressure = 105000.0",
                &p("downstream_pressure"),
                "below",
            ),
            ("density = 1.2\n", "", &p("density"), "no default"),
            ("density = 1.2\n", "density = 1.3\n", &p("density"), "physics.rho"),
            (
                "density = 1.2\n",
                "density = 1.2\ngamma = 1.4\n",
                &p("gamma"),
                "does not use",
            ),
            (
                "density = 1.2\n",
                "density = 1.2\nzone = \"port\"\n",
                &p("zone"),
                "does not use",
            ),
            (
                "patch = \"outlet\"",
                "patch = \"walls\"",
                "reports.r.patch",
                "no flow goes through",
            ),
            (
                "patch = \"outlet\"",
                "patch = \"nowhere\"",
                "reports.r.patch",
                "no patch",
            ),
            ("patch = \"outlet\"\n", "", "reports.r.patch", "needs the patch"),
            (
                "type = \"discharge_coefficient\"",
                "type = \"mass_flow\"",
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
    for wall in ["symmetry", "moving_wall"] {
        let text = flow.replace(
            "velocity = \"fixed\"\n[solver]",
            &format!("velocity = \"{wall}\"\n[solver]"),
        );
        let bad = refusals(&(text + &flow_coefficient("r", "walls", "out")));
        println!("E1 {wall}: {bad:?}");
        rows.holds(
            wall,
            bad.iter()
                .any(|d| d.path == "reports.r.patch" && d.message.contains(wall)),
        );
    }
    // the compressible form, with a gas and in a constant-density run
    let gas = density_based(&file);
    refused(
        &mut rows,
        &(gas.clone() + &compressible("r", "outlet", "out")),
        &[
            (
                "upstream_temperature = 300.0\n",
                "",
                &p("upstream_temperature"),
                "no default",
            ),
            ("gas_constant = 287.0\n", "", &p("gas_constant"), "no default"),
            ("gamma = 1.4\n", "", &p("gamma"), "no default"),
            ("gamma = 1.4\n", "gamma = 1.0\n", &p("gamma"), "above 1"),
            (
                "downstream_pressure = 101325.0",
                "downstream_pressure = 55000.0",
                &p("downstream_pressure"),
                "choked",
            ),
            ("patch = \"outlet\"", "patch = \"walls\"", "reports.r.patch", "slip"),
        ],
    );
    let just = gas + &compressible("r", "outlet", "out").replace("101325.0", "55500.0");
    rows.holds("E1 just above the critical ratio 0.5283", refusals(&just).is_empty());
    let bad = refusals(&(flow.clone() + &compressible("r", "outlet", "out")));
    println!("E1 compressible form at constant density: {bad:?}");
    rows.holds("E1 constant density", bad.iter().any(|d| d.path == p("form")));
    // the ratios
    refused(
        &mut rows,
        &(flow.clone() + &rotation("r", "tumble_ratio", [0.0, 1.0, 0.0], CENTRE, 50.0, "cylinder")),
        &[
            ("axis = [0.0, 1.0, 0.0]\n", "", &p("axis"), "no default"),
            (
                "axis = [0.0, 1.0, 0.0]",
                "axis = [0.0, 0.0, 0.0]",
                &p("axis"),
                "length zero",
            ),
            ("axis = [0.0, 1.0, 0.0]", "axis = [0.0, 1.0]", &p("axis"), "[x, y, z]"),
            ("centre = [0.06, 0.03, 0.02]\n", "", &p("centre"), "no default"),
            ("reference_speed = 50.0\n", "", &p("reference_speed"), "no default"),
            (
                "reference_speed = 50.0",
                "reference_speed = 0.0",
                &p("reference_speed"),
                "not zero",
            ),
            ("zone = \"cylinder\"", "zone = \"nowhere\"", &p("zone"), "no cell zone"),
            ("zone = \"cylinder\"", "density = 1.2", &p("density"), "does not use"),
        ],
    );
    rows.end();
}

/// E1 for a sector of a turn and for a mesh with a solid.
#[test]
fn e1_refusals_of_the_mesh() {
    let mut rows = Rows::default();
    let d = Folder::new("e1_mesh");
    let sector = annulus_3d_sector(4, 3, 3, 0.02, 0.05, 0.03, 1.0, Grading::Uniform).unwrap();
    let sides: String = ["inner", "outer", "zmin", "zmax"]
        .iter()
        .map(|p| format!("[boundaries.{p}]\nvelocity = \"fixed\"\n"))
        .collect();
    let text = format!(
        "[mesh]\nsource = \"file\"\nfile = \"{}\"\n[solver]\nalgorithm = \"simplec\"\n{sides}",
        d.file(sector)
    );
    refused(
        &mut rows,
        &(text.clone() + &rotation("r", "swirl_ratio", [0.0, 0.0, -2.0], [0.0, 0.0, 0.7], 50.0, "")),
        &[
            (
                "axis = [0.0, 0.0, -2.0]",
                "axis = [0.0, 1.0, 0.0]",
                "reports.r.port_flow.axis",
                "sectors",
            ),
            (
                "centre = [0.0, 0.0, 0.7]",
                "centre = [0.01, 0.0, 0.7]",
                "reports.r.port_flow.centre",
                "sectors",
            ),
        ],
    );
    let bad = refusals(&(text + &incompressible("r", "theta_min", "in").replace("density = 1.2", "density = 1.0")));
    println!("E1 periodic side: {bad:?}");
    rows.holds(
        "periodic",
        bad.iter()
            .any(|d| d.path == "reports.r.patch" && d.message.contains("periodic pair")),
    );

    let d = Folder::new("e1_solid");
    let solid = constant(&d.file(mesh_p())).replace("algorithm = \"simplec\"", "algorithm = \"simple\"\nfrozen_flow = true")
        .replace("[2.0, 0.5, 0.3]", "[0.0, 0.0, 0.0]")
        + "[energy]\nenabled = true\n[solids.block]\nzone = \"cell_zone\"\ncell_zone = \"port\"\nconductivity = 1.0\ndensity = 3.0\nspecific_heat = 1.0\n";
    let solid = solid.replace("nu = 0.001\n", "nu = 0.001\ncp = 1000.0\nconductivity = 0.03\n");
    refused(
        &mut rows,
        &(solid + &rotation("r", "swirl_ratio", AXIS, CENTRE, 50.0, "cylinder")),
        &[
            (
                "zone = \"cylinder\"",
                "zone = \"\"",
                "reports.r.port_flow.zone",
                "solid",
            ),
            (
                "zone = \"cylinder\"",
                "zone = \"port\"",
                "reports.r.port_flow.zone",
                "solid",
            ),
        ],
    );
    rows.end();
}

#[test]
fn e2_k1_a_flow_the_other_way_and_a_case_without_the_table() {
    let d = Folder::new("e2");
    let base = constant(&d.file(mesh_p())) + "[reports.flow]\ntype = \"mass_flow\"\npatch = \"inlet\"\n";
    let sim = stepped(&(base.clone() + &incompressible("r", "inlet", "out") + &rotations()));
    let e = report(&sim, "r").unwrap_err();
    println!("E2: {e}");
    assert!(e.contains("port_flow.flow = \"in\"") && e.contains("inlet"), "{e}");
    assert!(report(&sim, "swirl").is_ok());
    let all = sim.report_values();
    let flow = all.iter().find(|(n, _)| n == "flow").unwrap().1.as_ref().unwrap().value;
    assert!(flow < 0.0, "the other report goes on: {flow}");
    let data = Case::parse_toml(&base).unwrap().tree.to_json();
    println!("K1: {}", data["reports"]["flow"]);
    assert!(data["reports"]["flow"].is_object() && data["reports"]["flow"].get("port_flow").is_none());
}

/// S1: keys set one by one, the run and the numbers through the service that the assistant tools call.
#[test]
fn s1_through_the_service() {
    let d = Folder::new("s1");
    let base = constant(&d.file(mesh_p()));
    let want = stepped(&(base.clone() + &incompressible("cd", "inlet", "in") + &rotations()));
    let svc = Service::new(ServiceConfig::default());
    let call = |method: &str, params: Value| {
        svc.call(method, &params)
            .unwrap_or_else(|e| panic!("{method} {params}: {e:?}"))
    };
    let id = call("session.create", json!({"toml": base}))["session"].clone();
    let set = |path: &str, value: Value| call("settings.set", json!({"session": id, "path": path, "value": value}));
    set("reports.cd.type", json!("discharge_coefficient"));
    let open = call("settings.validate", json!({"session": id}));
    println!("S1: before the keys are set: {open}");
    assert_eq!(open["ok"], false);
    set("reports.cd.patch", json!("inlet"));
    for (k, v) in [
        ("form", json!("incompressible")),
        ("reference_area", json!(A)),
        ("flow", json!("in")),
        ("upstream_pressure", json!(P0)),
        ("downstream_pressure", json!(P1)),
        ("density", json!(RHO)),
    ] {
        set(&format!("reports.cd.port_flow.{k}"), v);
    }
    set("reports.swirl.type", json!("swirl_ratio"));
    for (k, v) in [
        ("axis", json!(AXIS)),
        ("centre", json!(CENTRE)),
        ("reference_speed", json!(50.0)),
        ("zone", json!("cylinder")),
    ] {
        set(&format!("reports.swirl.port_flow.{k}"), v);
    }
    let ready = call("settings.validate", json!({"session": id}));
    assert_eq!(ready["ok"], true, "{ready}");
    call("run.start", json!({"session": id}));
    let done = call("run.wait", json!({"session": id, "timeout_ms": 60000}));
    let got = call("reports.get", json!({"session": id}));
    println!("S1: {done}\nS1: {got}");
    let value = |n: &str| {
        let all = got["reports"].as_array().unwrap();
        all.iter().find(|r| r["name"] == n).unwrap()["value"].as_f64().unwrap()
    };
    assert_eq!(value("cd"), report(&want, "cd").unwrap());
    assert_eq!(value("swirl"), report(&want, "swirl_cylinder").unwrap());
}
