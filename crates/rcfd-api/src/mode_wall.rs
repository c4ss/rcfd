//! Mode shapes of a solid-case result mapped to a named wall patch of a flow mesh that does not match it (F-1051,
//! ADR 1120): the structure's faces of a named surface set and the wall's points give the map of F-362 (ADR 0263,
//! `rcfd_fv::cosim::InterfaceMap::build`, unchanged), which carries every mode's translations to the wall points.
//! Opt-in: nothing else calls this module.
//!
//! A face of 3 or 4 nodes is an interface element as it is; an 8-node face (Hex20) is passed as its four corner triangles
//! and its inner quadrilateral through the mid-edge nodes (ADR 1120 D2), so the F-362 builders keep their exactness on
//! every node; a 6-node face (Tet10, Wedge15) is refused with the set name.

use crate::case::Case;
use crate::solid_case::{CaseRun, IntermediateOutcome, Part2Outcome, SolidOutcome};
use rcfd_core::vec3::{self, Vec3};
use rcfd_fem::modal::ModalResult;
use rcfd_fem::{DofMap, SolidModel};
use rcfd_fv::cosim::{InterfaceMap, MapReport, MapSettings};
use rcfd_mesh::mesh::PatchKind;
use rcfd_mesh::Mesh;

/// Mode shapes as translations at every node of the model, one entry per mode.
#[derive(Debug, Clone, PartialEq)]
pub struct ModeShapes {
    /// Frequencies, Hz.
    pub frequencies: Vec<f64>,
    /// The mode number in the result (the track number of a Campbell table).
    pub index: Vec<usize>,
    /// The real part (the shape of a real mode), per mode, per node.
    pub re: Vec<Vec<Vec3>>,
    /// The imaginary part of complex (Coriolis split) modes; `None` for real modes.
    pub im: Option<Vec<Vec<Vec3>>>,
}

/// The mapped modes and the map's quality.
#[derive(Debug, Clone)]
pub struct WallModes {
    /// The surface set of the structure.
    pub set: String,
    /// The wall patch.
    pub patch: String,
    /// The wall points, in order of first appearance in the patch's faces.
    pub points: Vec<Vec3>,
    /// The patch's faces, indices into `points`.
    pub faces: Vec<Vec<usize>>,
    /// The structural nodes of the set, sorted; node `i` of the map is `nodes[i]`.
    pub nodes: Vec<usize>,
    /// The map (F-362).
    pub map: InterfaceMap,
    /// The builder's report.
    pub report: MapReport,
    /// The largest distance of a wall point from the structure, m.
    pub largest_distance: f64,
    /// The wall points mapped by `Unmapped::Nearest`.
    pub outside: Vec<usize>,
    /// Frequencies, Hz.
    pub frequencies: Vec<f64>,
    /// The mode number in the result.
    pub index: Vec<usize>,
    /// The real part per mode, per wall point.
    pub re: Vec<Vec<Vec3>>,
    /// The imaginary part per mode, per wall point (complex modes).
    pub im: Option<Vec<Vec<Vec3>>>,
    /// The shapes at the set's nodes (`nodes` order): `(re, im)` per mode, `im` empty for a real mode.
    at_nodes: Vec<(Vec<Vec3>, Vec<Vec3>)>,
}

/// The translations of an equation vector at every node (0 where a component has no equation).
fn nodal(dofs: &DofMap, n: usize, phi: &[f64]) -> Vec<Vec3> {
    (0..n)
        .map(|node| {
            let mut v = [0.0; 3];
            for (c, x) in v.iter_mut().enumerate() {
                *x = dofs.equation(node, c).map_or(0.0, |e| phi[e]);
            }
            v
        })
        .collect()
}

/// The shapes of a modal result of `model`.
pub fn modal_shapes(model: &SolidModel, modal: &ModalResult) -> ModeShapes {
    let n = model.mesh().nodes().len();
    ModeShapes {
        frequencies: modal.frequencies.clone(),
        index: (0..modal.modes.len()).collect(),
        re: modal.modes.iter().map(|phi| nodal(modal.dofs(), n, phi)).collect(),
        im: None,
    }
}

fn no_speed(speed: Option<f64>, what: &str) -> Result<(), String> {
    match speed {
        Some(s) => Err(format!(
            "mode shapes: a speed ({s} rad/s) names a rotating result, and this one is {what}"
        )),
        None => Ok(()),
    }
}

fn speed_index(speeds: &[f64], speed: Option<f64>) -> Result<usize, String> {
    let s = speed.ok_or_else(|| format!("mode shapes: a rotating result needs a speed, one of {speeds:?} rad/s"))?;
    speeds
        .iter()
        .position(|&x| x == s)
        .ok_or_else(|| format!("mode shapes: the speed {s} rad/s is not one of the result's speeds {speeds:?}"))
}

/// The mode shapes of a solid case run: a modal or pre-stressed modal result, or a rotating (Campbell) or Coriolis result
/// at `speed`, one of its speeds (ADR 1120 D4). Returns the model with them.
pub fn mode_shapes(run: &CaseRun, speed: Option<f64>) -> Result<(&SolidModel, ModeShapes), String> {
    match run {
        CaseRun::Solid(r) => match &r.outcome {
            SolidOutcome::Modal(m) => {
                no_speed(speed, "a modal result")?;
                Ok((&r.setup.model, modal_shapes(&r.setup.model, m)))
            }
            SolidOutcome::Static { .. } => Err("mode shapes: a static result holds no mode shapes".into()),
        },
        CaseRun::Intermediate(r) => {
            let model = &r.setup.model;
            match &r.outcome {
                IntermediateOutcome::PrestressedModal(m) => {
                    no_speed(speed, "a pre-stressed modal result")?;
                    Ok((model, modal_shapes(model, m)))
                }
                IntermediateOutcome::Rotating(t) => {
                    let j = speed_index(&t.speeds, speed)?;
                    let (dofs, n) = (model.dof_map(), model.mesh().nodes().len());
                    let mut s = ModeShapes {
                        frequencies: Vec::new(),
                        index: Vec::new(),
                        re: Vec::new(),
                        im: None,
                    };
                    for (k, tr) in t.tracks.iter().enumerate() {
                        if let (Some(phi), Some(f)) = (&tr.modes[j], tr.frequencies[j]) {
                            s.frequencies.push(f);
                            s.index.push(k);
                            s.re.push(nodal(&dofs, n, phi));
                        }
                    }
                    Ok((model, s))
                }
                _ => Err("mode shapes: a buckling result holds no mode shapes".into()),
            }
        }
        CaseRun::Part2(r) => match &r.outcome {
            Part2Outcome::Coriolis { speeds, .. } => {
                let list: Vec<f64> = speeds.iter().map(|s| s.speed).collect();
                let at = &speeds[speed_index(&list, speed)?];
                let model = &r.setup.model;
                let (dofs, n) = (model.dof_map(), model.mesh().nodes().len());
                Ok((
                    model,
                    ModeShapes {
                        frequencies: at.modes.iter().map(|m| m.frequency).collect(),
                        index: (0..at.modes.len()).collect(),
                        re: at.modes.iter().map(|m| nodal(&dofs, n, &m.re)).collect(),
                        im: Some(at.modes.iter().map(|m| nodal(&dofs, n, &m.im)).collect()),
                    },
                ))
            }
            _ => Err("mode shapes: this analysis of ADR 0872 holds no mode shapes".into()),
        },
        _ => Err("mode shapes: this run holds no mode shapes".into()),
    }
}

/// The set's nodes (sorted) and its faces as interface elements in the local numbering (ADR 1120 D2).
fn set_elements(model: &SolidModel, set: &str) -> Result<(Vec<usize>, Vec<Vec<usize>>), String> {
    let mesh = model.mesh();
    let faces = mesh
        .surface_set(set)
        .ok_or_else(|| format!("mode shapes: the model has no surface set '{set}'"))?;
    let mut global: Vec<Vec<usize>> = Vec::new();
    for &f in faces {
        let v = mesh.face_nodes(f);
        match v.len() {
            3 | 4 => global.push(v),
            8 => {
                let [c0, c1, c2, c3, m01, m12, m23, m30] = [v[0], v[1], v[2], v[3], v[4], v[5], v[6], v[7]];
                global.push(vec![c0, m01, m30]);
                global.push(vec![c1, m12, m01]);
                global.push(vec![c2, m23, m12]);
                global.push(vec![c3, m30, m23]);
                global.push(vec![m01, m12, m23, m30]);
            }
            6 => {
                return Err(format!(
                    "surface set '{set}': six-node triangle faces (Tet10, Wedge15) are not mapped (refused, F-1051)"
                ))
            }
            n => return Err(format!("surface set '{set}': a face of {n} nodes is not mapped")),
        }
    }
    let mut nodes: Vec<usize> = global.iter().flatten().copied().collect();
    nodes.sort_unstable();
    nodes.dedup();
    let local = |g: usize| nodes.binary_search(&g).expect("a node of the set");
    let elements = global.iter().map(|e| e.iter().map(|&g| local(g)).collect()).collect();
    Ok((nodes, elements))
}

/// Maps `shapes` of `model` from the surface set `set` to the wall patch `patch` of `mesh` (ADR 1120 D5).
pub fn map_modes(
    model: &SolidModel,
    shapes: &ModeShapes,
    set: &str,
    mesh: &Mesh,
    patch: &str,
    settings: &MapSettings,
) -> Result<WallModes, String> {
    let p = mesh.patch(patch).ok_or_else(|| {
        let names: Vec<&str> = mesh.patches().iter().map(|p| p.name.as_str()).collect();
        format!("mode shapes: the flow mesh has no patch '{patch}' (patches: {names:?})")
    })?;
    if p.kind != PatchKind::Wall {
        return Err(format!(
            "mode shapes: patch '{patch}' is a {:?} patch, not a wall",
            p.kind
        ));
    }
    let mut index = vec![usize::MAX; mesh.n_points()];
    let mut points = Vec::new();
    let mut faces = Vec::with_capacity(p.size);
    for f in p.start..p.start + p.size {
        let face = mesh
            .face_points(f)
            .iter()
            .map(|&q| {
                if index[q] == usize::MAX {
                    index[q] = points.len();
                    points.push(mesh.points()[q]);
                }
                index[q]
            })
            .collect();
        faces.push(face);
    }
    let (nodes, elements) = set_elements(model, set)?;
    let coords: Vec<Vec3> = nodes.iter().map(|&i| model.mesh().nodes()[i]).collect();
    let (map, report) = InterfaceMap::build(&coords, &elements, &points, faces.clone(), settings)?;
    let mut w = WallModes {
        set: set.to_string(),
        patch: patch.to_string(),
        points,
        faces,
        nodes,
        largest_distance: report.distances.iter().fold(0.0, |a: f64, &d| a.max(d)),
        outside: report.outside.clone(),
        map,
        report,
        frequencies: shapes.frequencies.clone(),
        index: shapes.index.clone(),
        re: Vec::new(),
        im: None,
        at_nodes: Vec::new(),
    };
    let pick = |s: &[Vec3]| -> Vec<Vec3> { w.nodes.iter().map(|&i| s[i]).collect() };
    w.at_nodes = (0..shapes.re.len())
        .map(|k| {
            (
                pick(&shapes.re[k]),
                shapes.im.as_ref().map_or(Vec::new(), |im| pick(&im[k])),
            )
        })
        .collect();
    w.re = shapes.re.iter().map(|s| w.map_nodal(s)).collect::<Result<_, _>>()?;
    if let Some(im) = &shapes.im {
        w.im = Some(im.iter().map(|s| w.map_nodal(s)).collect::<Result<_, _>>()?);
    }
    Ok(w)
}

/// [`mode_shapes`] of `run` at `speed`, mapped to the wall patch `patch` of the flow case's mesh.
pub fn map_case_modes(
    run: &CaseRun,
    speed: Option<f64>,
    set: &str,
    flow: &Case,
    patch: &str,
    settings: &MapSettings,
) -> Result<WallModes, String> {
    let (model, shapes) = mode_shapes(run, speed)?;
    let mesh = crate::sim::build_mesh(flow).map_err(|d| {
        let m: Vec<String> = d.iter().map(|d| format!("{}: {}", d.path, d.message)).collect();
        format!("mode shapes: the flow case's mesh: {}", m.join("; "))
    })?;
    map_modes(model, &shapes, set, &mesh, patch, settings)
}

impl WallModes {
    /// A field given at every node of the model, mapped to the wall points.
    pub fn map_nodal(&self, nodal: &[Vec3]) -> Result<Vec<Vec3>, String> {
        let local: Vec<Vec3> = self
            .nodes
            .iter()
            .map(|&i| {
                nodal
                    .get(i)
                    .copied()
                    .ok_or_else(|| format!("mode shapes: no value at node {i}"))
            })
            .collect::<Result<_, _>>()?;
        self.map.displacement_to_points(&local)
    }

    /// The generalised force of the wall face forces on every mode through the transposed map (ADR 1120 D3): `(Q(re),
    /// Q(im))`, `Q(im) = 0` for a real mode.
    pub fn generalised_forces(&self, face_forces: &[Vec3]) -> Result<Vec<(f64, f64)>, String> {
        let f = self.map.forces_to_nodes(face_forces)?;
        let q = |phi: &[Vec3]| -> f64 { phi.iter().zip(&f).map(|(a, b)| vec3::dot(*a, *b)).sum() };
        Ok(self.at_nodes.iter().map(|(re, im)| (q(re), q(im))).collect())
    }

    /// The `.vtu` text of the wall with one point array per mode, `mode_<k>`, and `mode_<k>_im` for a complex mode.
    pub fn vtu_string(&self) -> Result<String, String> {
        use rcfd_io::vtk::{fe_vtu_string, FeArray, FeCellBlock};
        let (mut tri, mut quad) = (Vec::new(), Vec::new());
        for (f, face) in self.faces.iter().enumerate() {
            match face.len() {
                3 => tri.extend_from_slice(face),
                4 => quad.extend_from_slice(face),
                n => return Err(format!("mode shapes: wall face {f} has {n} points (3 or 4 written)")),
            }
        }
        let mut blocks = Vec::new();
        if !tri.is_empty() {
            blocks.push(FeCellBlock {
                cell_type: 5,
                connectivity: &tri,
            });
        }
        if !quad.is_empty() {
            blocks.push(FeCellBlock {
                cell_type: 9,
                connectivity: &quad,
            });
        }
        let flat = |v: &[Vec3]| -> Vec<f64> { v.iter().flatten().copied().collect() };
        let mut named: Vec<(String, Vec<f64>)> = Vec::new();
        for k in 0..self.re.len() {
            named.push((format!("mode_{}", k + 1), flat(&self.re[k])));
            if let Some(im) = &self.im {
                named.push((format!("mode_{}_im", k + 1), flat(&im[k])));
            }
        }
        let arrays: Vec<FeArray> = named
            .iter()
            .map(|(name, values)| FeArray {
                name,
                components: 3,
                values,
            })
            .collect();
        fe_vtu_string(&self.points, &blocks, &arrays, &[]).map_err(|e| e.to_string())
    }
}
