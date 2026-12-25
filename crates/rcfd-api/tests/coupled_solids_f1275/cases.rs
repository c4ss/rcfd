//! The case texts of F-1275 (ADR 1348), shared by `coupled_solids_f1275.rs` and `coupled_solids_start_f1275.rs` of `rcfd-mcp`:
//! the cavity C3 and the duct D of ADR 0029, as `coupled_cht.rs` writes them.

/// The cell of a `box_2d` mesh whose centre is nearest to (x, y).
pub fn nearest_cell(nx: usize, ny: usize, lx: f64, x: f64, y: f64) -> usize {
    let mesh = rcfd_mesh::gen::box_2d(nx, ny, lx, 1.0, false, false).unwrap();
    let cc = mesh.cell_centres();
    let d = |c: usize| (cc[c][0] - x).powi(2) + (cc[c][1] - y).powi(2);
    (0..cc.len()).min_by(|&a, &b| d(a).total_cmp(&d(b))).unwrap()
}

/// `[solids.<name>]`, a box over the whole height between `x0` and `x1`.
pub fn column(name: &str, x0: f64, x1: f64, conductivity: f64) -> String {
    format!(
        "[solids.{name}]\nzone = \"box\"\nbox_min = [{x0:?}, -10.0, -10.0]\nbox_max = [{x1:?}, 10.0, 10.0]\nconductivity = {conductivity:?}\ndensity = 1.0\nspecific_heat = 1.0\n"
    )
}

/// The heated cavity without its solid walls.
pub fn cavity_plain(nx: usize, ny: usize, lx: f64, p_ref: usize) -> String {
    format!(
        r#"
title = "cavity with solid walls"
[mesh]
generator = "box_2d"
nx = {nx}
ny = {ny}
lx = {lx}
ly = 1.0
[physics]
nu = 0.71
rho = 1.0
cp = 1.0
conductivity = 1.0
thermal_expansion = 1.0
gravity = [0.0, -710.0, 0.0]
reference_temperature = 0.5
[energy]
enabled = true
buoyancy = true
relax = 0.9
[initial]
temperature = 0.5
[boundaries.xmin]
velocity = "fixed"
temperature = "fixed"
temperature_value = 1.0
[boundaries.xmax]
velocity = "fixed"
temperature = "fixed"
temperature_value = 0.0
[boundaries.ymin]
velocity = "fixed"
[boundaries.ymax]
velocity = "fixed"
[solver]
algorithm = "coupled"
convection = "central"
alpha_u = 0.9
tolerance_u = 1e-10
tolerance_p = 1e-10
pressure_rel_tol = 1e-10
max_iterations = 12000
p_ref_cell = {p_ref}
[reports.q_in]
type = "heat_flow"
patch = "xmin"
[reports.q_out]
type = "heat_flow"
patch = "xmax"
"#
    )
}

/// The cavity between two solid walls of high conductivity (C3).
pub fn cavity(nx: usize, ny: usize, p_ref: usize) -> String {
    let walls = [column("left", -10.0, 0.1, 1e4), column("right", 1.1, 10.0, 1e4)];
    cavity_plain(nx, ny, 1.2, p_ref) + &walls.concat()
}

const EXACT_T: &str = "300 [K] + 1 [K/m] * x + if(y < 1 [m], 1.5 [K] * ((y / 1 [m])^2 / 2 - (y / 1 [m])^4 / 12), 0.625 [K] + 0.1 [K/m] * (y - 1 [m]))";

/// The solved-flow duct with a solid wall (D), `nf` cells across the fluid.
pub fn duct(nf: usize) -> String {
    let ny = nf + nf / 2;
    format!(
        r#"
title = "solved-flow fluid-solid duct"
[mesh]
generator = "box_2d"
nx = 8
ny = {ny}
lx = 2.0
ly = 1.5
[physics]
nu = 0.01
rho = 1.0
cp = 1.0
conductivity = 1.0
[energy]
enabled = true
relax = 1.0
[initial]
temperature = 301.0
[boundaries.xmin]
velocity = "fixed"
velocity_expression_x = "if(y < 1 [m], 1.5 [m/s] * (1 - (y / 1 [m])^2), 0 [m/s])"
temperature = "fixed"
temperature_expression = "{EXACT_T}"
[boundaries.xmax]
velocity = "zero_gradient"
pressure = "fixed"
pressure_value = 0.0
temperature = "fixed"
temperature_expression = "{EXACT_T}"
[boundaries.ymin]
velocity = "symmetry"
[boundaries.ymax]
velocity = "fixed"
temperature = "heat_flux"
heat_flux_value = 1.0
[solver]
algorithm = "coupled"
convection = "central"
alpha_u = 0.9
tolerance_u = 1e-10
tolerance_p = 1e-10
pressure_rel_tol = 1e-10
max_iterations = 3000
[solids.wall]
zone = "box"
box_min = [-10.0, 1.0, -10.0]
box_max = [10.0, 10.0, 10.0]
conductivity = 10.0
density = 4.0
specific_heat = 1.0
"#
    )
}

/// The duct without its wall's entry in `solids`.
pub fn duct_plain(nf: usize) -> String {
    let t = duct(nf);
    t[..t.find("[solids.wall]").unwrap()].to_string()
}

/// `text` with `from`, which it holds once, replaced by `to`.
pub fn with(text: &str, from: &str, to: &str) -> String {
    assert_eq!(text.matches(from).count(), 1, "{from}");
    text.replace(from, to)
}

/// `text` with another algorithm.
pub fn algorithm(text: &str, name: &str) -> String {
    let lines = match name {
        "piso" | "pimple" => format!("algorithm = \"{name}\"\ndt = 0.01\nend_time = 0.1"),
        _ => format!("algorithm = \"{name}\""),
    };
    with(text, "algorithm = \"coupled\"", &lines)
}

/// The three cases ADR 1312 names.
pub fn three() -> [(&'static str, String); 3] {
    [
        ("cavity", cavity(60, 50, nearest_cell(60, 50, 1.2, 0.6, 0.5))),
        ("duct_16", duct(16)),
        ("duct_32", duct(32)),
    ]
}

/// An MRF zone the coupled algorithm accepts (F-126).
pub const MRF: &str = "[sources.rotor]\ntype = \"mrf\"\nrotation_axis = [0.0, 0.0, 1.0]\nangular_velocity = 1.0\nzone = \"box\"\nbox_min = [0.5, 0.0, -1.0]\nbox_max = [1.0, 0.5, 1.0]\ntransient_coupled = true\n";

/// The closed cavity split by a slab.
pub fn split() -> String {
    cavity_plain(30, 50, 1.0, 0) + &column("slab", 0.4, 0.6, 1.0)
}
