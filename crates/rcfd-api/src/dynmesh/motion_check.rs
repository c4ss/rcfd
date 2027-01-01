//! The mesh of a case moved through its whole prescribed motion, without the flow (F-1690, ADR 1775): what the cells have left
//! at every time, with the smoothing of the case and with the others.

use super::*;
use rcfd_mesh::motion::worst_cell;

/// The worst cell of the mesh at one time.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Left {
    /// Its number.
    pub cell: usize,
    /// The share of its first size that it has left; below 0 it is turned over.
    pub ratio: f64,
    /// Its centre.
    pub position: Vec3,
}

/// What one smoothing leaves of the cells.
#[derive(Debug, Clone, PartialEq)]
pub struct Tried {
    /// The value of `dynamic_mesh.smoothing.method`.
    pub method: &'static str,
    /// The value of `dynamic_mesh.smoothing.exponent`; the laplacian has none.
    pub exponent: Option<f64>,
    /// One for each of [`MotionCheck::times`].
    pub left: Vec<Left>,
    /// Not 0 when a displacement was not solved to its aim (ADR 1772).
    pub unsettled: f64,
}

impl Tried {
    /// The time and the worst cell of the whole motion.
    pub fn worst(&self, times: &[f64]) -> (f64, Left) {
        let all = times.iter().copied().zip(self.left.iter().copied());
        all.min_by(|a, b| a.1.ratio.total_cmp(&b.1.ratio))
            .expect("at least one time")
    }
}

/// The result of [`check_motion`].
#[derive(Debug, Clone, PartialEq)]
pub struct MotionCheck {
    /// The times, the last one `solver.end_time`, with those at which the run changes its mesh.
    pub times: Vec<f64>,
    /// The mesh in use at each time: the name of its entry in `[dynamic_mesh.meshes]`, `None` for the first.
    pub meshes: Vec<Option<String>>,
    /// The smoothing of the case, then the others.
    pub tried: Vec<Tried>,
}

impl MotionCheck {
    /// Whether the run would go through its motion with the smoothing of the case.
    pub fn is_ok(&self) -> bool {
        self.tried[0].worst(&self.times).1.ratio > WORST_CELL_LIMIT
    }

    /// The smoothing that leaves its worst cell the most.
    pub fn best(&self) -> &Tried {
        let left = |t: &Tried| t.worst(&self.times).1.ratio;
        // the case's own where another is not better
        self.tried
            .iter()
            .rev()
            .max_by(|a, b| left(a).total_cmp(&left(b)))
            .expect("the case has a smoothing")
    }

    /// The body of `rcfd check --motion --json`.
    pub fn to_json(&self) -> Value {
        let of = |t: &Tried| {
            let (time, w) = t.worst(&self.times);
            serde_json::json!({
                "method": t.method, "exponent": t.exponent, "unsettled": t.unsettled,
                "ratio": t.left.iter().map(|l| l.ratio).collect::<Vec<_>>(),
                "cell": t.left.iter().map(|l| l.cell).collect::<Vec<_>>(),
                "worst": {"time": time, "ratio": w.ratio, "cell": w.cell, "position": w.position},
            })
        };
        let best = self.best();
        serde_json::json!({
            "ok": self.is_ok(), "limit": WORST_CELL_LIMIT, "times": self.times, "meshes": self.meshes,
            "case": of(&self.tried[0]), "others": self.tried[1..].iter().map(of).collect::<Vec<_>>(),
            "best": {"method": best.method, "exponent": best.exponent},
        })
    }
}

/// Why the motion of the case cannot be tried without the flow, if so.
fn refusal(case: &Case) -> Option<Diagnostic> {
    if !enabled(case) {
        return Some(d("dynamic_mesh.enabled", "the mesh of this case does not move"));
    }
    let why = no_single_solve(case)?;
    // the inverse distance is refused for the key alone
    (get_s(case, "dynamic_mesh.deformation") != "smoothing" || solved_drive(case) || crate::sim::has_mesh_sliding(case))
        .then(|| {
            d(
                "dynamic_mesh",
                format!("only a stretched mesh with a prescribed motion can be tried without the flow ({why})"),
            )
        })
}

/// Whether [`check_motion`] can move the mesh of `case`: a stretched mesh with a prescribed motion.
pub fn can_check_motion(case: &Case) -> bool {
    refusal(case).is_none()
}

/// Moves the mesh of `case` to `poses` evenly spaced times up to `solver.end_time` and to its changes of mesh, with the smoothing
/// of the case and with `inverse_volume` 1, `inverse_distance` 1 and `laplacian`, and measures the worst cell of each mesh.
pub fn check_motion(case: &Case, poses: usize) -> Result<MotionCheck, Vec<Diagnostic>> {
    let errs = case.semantic_errors();
    if !errs.is_empty() {
        return Err(errs);
    }
    if let Some(e) = refusal(case) {
        return Err(vec![e]);
    }
    let end = get_f(case, "solver.end_time");
    if !(end.is_finite() && end > 0.0) || poses == 0 {
        return Err(vec![d("solver.end_time", "the motion needs a time to go through")]);
    }
    let failed = |e: String| vec![d("dynamic_mesh", e)];
    let mesh = crate::sim::build_mesh(case)?;
    let geom = FvGeometry::new(Arc::new(mesh)).map_err(|e| failed(e.to_string()))?;
    let Some(mut dm) = DynMesh::from_case(case, &geom)? else {
        return Err(failed("the mesh of this case does not move".into()));
    };
    drop(geom);

    let own = dm.tech.method;
    let mut methods = vec![own];
    for m in [
        SmoothingMethod::InverseVolume(1.0),
        SmoothingMethod::InverseDistance(1.0),
        SmoothingMethod::Laplacian,
    ] {
        if m != own {
            methods.push(m);
        }
    }
    let mut tried: Vec<Tried> = methods.iter().map(|m| new_try(*m)).collect();

    let mut times: Vec<f64> = (1..=poses).map(|k| end * k as f64 / poses as f64).collect();
    let near = 1e-9 * end;
    for m in dm.later.iter().rev().filter(|m| m.time < end) {
        // the last time of a mesh is where it is stretched most
        times.retain(|t| (t - m.time).abs() > near);
        times.push(m.time);
    }
    times.sort_by(f64::total_cmp);

    let mut names: Vec<Option<String>> = Vec::new();
    let mut from = 0;
    let mut name = None;
    while from < times.len() {
        let until = dm.later.last().map_or(f64::INFINITY, |m| m.time);
        let to = from + times[from..].iter().take_while(|t| **t <= until + near).count();
        names.extend(vec![name.clone(); to - from]);
        dm.leave(&methods, &times[from..to], &mut tried).map_err(failed)?;
        from = to;
        if let Some(LaterMesh {
            name: next, time, geom, ..
        }) = dm.later.pop()
        {
            dm.start_from((*geom).clone(), Some(time)).map_err(failed)?;
            name = Some(next);
        }
    }
    Ok(MotionCheck {
        times,
        meshes: names,
        tried,
    })
}

fn new_try(m: SmoothingMethod) -> Tried {
    let (method, exponent) = match m {
        SmoothingMethod::Laplacian => ("laplacian", None),
        SmoothingMethod::InverseDistance(k) => ("inverse_distance", Some(k)),
        SmoothingMethod::InverseVolume(k) => ("inverse_volume", Some(k)),
    };
    Tried {
        method,
        exponent,
        left: Vec::new(),
        unsettled: 0.0,
    }
}

impl DynMesh {
    /// The worst cells of the present mesh at `times` with each method.
    fn leave(&mut self, methods: &[SmoothingMethod], times: &[f64], tried: &mut [Tried]) -> Result<(), String> {
        let first = face_pyramids(&self.tech.mesh0, self.tech.mesh0.points());
        for (method, tried) in methods.iter().zip(tried) {
            self.tech.method = *method;
            // one solve for each direction of the motion, so many times cost little (ADR 1685)
            self.tech.set_one_solve_per_motion(true);
            for &t in times {
                self.place_walls(t);
                let map = self.map_at(t);
                let points = self.tech.points(&map)?;
                tried.unsettled = tried.unsettled.max(self.tech.unsettled());
                let mesh = &self.tech.mesh0;
                let (cell, ratio) = worst_cell(mesh, &first, &face_pyramids(mesh, &points));
                let ids: std::collections::BTreeSet<usize> = mesh
                    .cell_faces(cell)
                    .iter()
                    .flat_map(|&f| mesh.face_points(f))
                    .copied()
                    .collect();
                let sum = ids.iter().fold(vec3::ZERO, |s, &q| vec3::add(s, points[q]));
                tried.left.push(Left {
                    cell,
                    ratio,
                    position: vec3::scale(sum, 1.0 / ids.len() as f64),
                });
            }
        }
        self.tech.method = methods[0];
        Ok(())
    }
}
