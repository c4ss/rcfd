//! Gaps that shut and open during a run (F-1509, ADR 1673 amendments 5 and 6): what is tried before the first step while a
//! gap is shut, and what the run records of the separate spaces.

use super::{bare_at_start, d, gap_of, later_meshes, DynMesh, MESHES};
use crate::case::{Case, Diagnostic};
use crate::sim::{get_f, get_s};
use rcfd_core::cancel;
use rcfd_core::vec3::{self, Vec3};
use rcfd_fv::motion_mesh::RigidMap;
use rcfd_fv::pimple::PimpleSolver;
use rcfd_fv::varden::VarDensitySolver;
use rcfd_fv::FvGeometry;
use rcfd_mesh::motion::{moved_mesh, patch_points};
use rcfd_mesh::overlap::Spaces;
use rcfd_mesh::Mesh;
use serde_json::Value;

/// Distance over the size of the mesh within which two motions put a point that they share.
const TOGETHER: f64 = 1e-9;
/// Part of its volume by which a closed space of an incompressible fluid may change.
const RIGID_SPACE: f64 = 1e-9;

/// A gap while it is shut: the key that names its walls, and the walls.
#[derive(Debug, Clone)]
struct Shut {
    key: String,
    walls: [String; 2],
}

/// What a run whose meshes close or open gaps knows of them.
pub(super) struct Gaps {
    /// The gaps that are shut before the first change, between the first and the second, and so on.
    legs: Vec<Vec<Shut>>,
    /// The density follows the gas law, so that a closed space may change its volume.
    gas: bool,
    /// The patches that give the pressure.
    open: Vec<String>,
    dt: f64,
    end: f64,
    /// The warning that a space without given pressure has no known level, until the run takes it.
    note: Option<Value>,
    told: bool,
    /// Of the last step the largest difference of a mass balance over the mass of its space, and the number of spaces.
    last: Option<(f64, usize)>,
}

impl Gaps {
    pub(super) fn new(case: &Case, first: &Mesh) -> Option<Gaps> {
        let gaps: Vec<_> = (later_meshes(case).into_iter())
            .map(|(n, _)| (gap_of(case, &n), n))
            .collect();
        if gaps.iter().all(|(g, _)| g.is_none()) {
            return None;
        }
        let mut now: Vec<Shut> = Vec::new();
        if !bare_at_start(case).is_empty() {
            let mut all = gaps.iter().filter_map(|(g, n)| Some((g.as_ref()?, n)));
            now.extend(all.next().map(|(g, n)| Shut {
                key: format!("{MESHES}.{n}.opens"),
                walls: g.walls.clone(),
            }));
        }
        let mut legs = vec![now.clone()];
        for (gap, n) in &gaps {
            match gap {
                Some(g) if g.opens => now.retain(|s| !s.walls.iter().all(|w| g.walls.contains(w))),
                Some(g) => now.push(Shut {
                    key: format!("{MESHES}.{n}.closes"),
                    walls: g.walls.clone(),
                }),
                None => {}
            }
            legs.push(now.clone());
        }
        let given = |n: &String| {
            let of = |k: &str| get_s(case, &format!("boundaries.{n}.{k}"));
            of("velocity") != "fixed" && matches!(of("pressure").as_str(), "fixed" | "freestream")
        };
        let mut out = Gaps {
            legs,
            gas: crate::vd::enabled(case),
            open: (first.patches().iter().map(|p| p.name.clone())).filter(given).collect(),
            dt: get_f(case, "solver.dt"),
            end: get_f(case, "solver.end_time"),
            note: None,
            told: false,
            last: None,
        };
        out.look(first, 0.0);
        Some(out)
    }

    /// The spaces of `mesh`, and which of them no patch gives a pressure.
    fn closed(&self, mesh: &Mesh) -> (Spaces, Vec<bool>) {
        let spaces = Spaces::new(mesh);
        let mut closed = vec![true; spaces.count()];
        for p in mesh.patches().iter().filter(|p| self.open.contains(&p.name)) {
            p.faces().for_each(|f| closed[spaces.of[mesh.owner()[f]]] = false);
        }
        (spaces, closed)
    }

    /// Notes that the run has no pressure difference between a closed space of an incompressible fluid and another.
    pub(super) fn look(&mut self, mesh: &Mesh, time: f64) {
        if self.gas || self.told {
            return;
        }
        let (spaces, closed) = self.closed(mesh);
        if spaces.count() < 2 || !closed.contains(&true) {
            return;
        }
        self.told = true;
        self.note = Some(serde_json::json!({
            "message": format!(
                "dynamic_mesh: t = {time:.6e}: a gap is shut and a space of the incompressible fluid has no given pressure. Its \
                 level against the other space is not known, so the force on a wall between them has no meaning; the forces of \
                 friction and the flow do not depend on it"
            ),
            "kind": "pressure_level_not_known", "time": time, "spaces": spaces.count(),
        }));
    }

    pub(super) fn take_note(&mut self) -> Option<Value> {
        self.note.take()
    }

    fn record(&mut self, errors: impl Iterator<Item = f64>, spaces: usize) {
        // a value that is no number stays
        let worst = errors.fold(0.0, |m: f64, e| if e > m || e.is_nan() { e } else { m });
        self.last = Some((worst, spaces));
    }

    /// After a step of `dt` from the masses `before`.
    pub(super) fn after_gas(&mut self, s: &VarDensitySolver, before: &[f64], dt: f64) {
        let (now, flows) = (s.masses(), s.boundary_flows());
        let errors = (now.iter().zip(before))
            .zip(&flows)
            .map(|((a, b), q)| (a - b + dt * q).abs() / b);
        self.record(errors, now.len());
    }

    /// After a step of `dt`: what comes into a space of constant density goes out of it, with the walls taken as they move.
    pub(super) fn after_liquid(&mut self, s: &PimpleSolver, dt: f64) {
        let g: &FvGeometry = &s.geom;
        let n = g.spaces.as_ref().map_or(1, |s| s.count());
        let of = |c: usize| g.spaces.as_ref().map_or(0, |s| s.of[c]);
        let (mut out, mut volume) = (vec![0.0; n], vec![0.0; n]);
        for f in (g.n_internal..g.mesh.n_faces()).filter(|&f| !g.empty[f]) {
            out[of(g.mesh.owner()[f])] += s.phi[f];
        }
        for (c, v) in g.mesh.cell_volumes().iter().enumerate() {
            volume[of(c)] += v;
        }
        self.record(out.iter().zip(&volume).map(|(q, v)| (dt * q).abs() / v), n);
    }
}

impl DynMesh {
    /// The monitors `space_mass_error` and `mesh_spaces` of the last step, in a run that closes or opens a gap.
    pub(crate) fn space_monitors(&self) -> Option<(f64, usize)> {
        self.gaps.as_ref().and_then(|g| g.last)
    }

    /// The rehearsal from the time `from` to the change to `later[i]`.
    pub(super) fn rehearse_shut(&mut self, i: usize, from: f64) -> Result<(), Vec<Diagnostic>> {
        let to = self.later[i].time;
        self.rehearse_leg(self.later.len() - 1 - i, from, to)
    }

    /// The rehearsal from the last change to the end of the run.
    pub(super) fn rehearse_last(&mut self, from: f64) -> Result<(), Vec<Diagnostic>> {
        let to = self.gaps.as_ref().map_or(from, |g| g.end);
        self.rehearse_leg(self.later.len(), from, to)
    }

    /// Where the motion of the wall `name` has put its point `p` of the present first mesh at the time `t`.
    fn carried(&self, name: &String, p: Vec3, t: f64) -> Vec3 {
        let own = self.walls.iter().find(|(w, _)| w.contains(name));
        let map: RigidMap = match own {
            Some((_, m)) => m.map_at(t),
            None if self.tech.moving.contains(name) => self.map_at(t),
            None => return p,
        };
        map.map_point(p)
    }

    /// While a gap is shut, at the end of every step: the points of its strips have one place, and a closed space of an
    /// incompressible fluid keeps its volume.
    fn rehearse_leg(&mut self, leg: usize, from: f64, to: f64) -> Result<(), Vec<Diagnostic>> {
        let Some(gaps) = &self.gaps else { return Ok(()) };
        let shut = gaps.legs[leg].clone();
        let Some(last) = shut.last() else { return Ok(()) };
        let mesh = self.tech.mesh0.clone();
        let x = mesh.points();
        let (lo, hi) = x
            .iter()
            .fold(([f64::INFINITY; 3], [f64::NEG_INFINITY; 3]), |(lo, hi), p| {
                (
                    [0, 1, 2].map(|k| f64::min(lo[k], p[k])),
                    [0, 1, 2].map(|k| f64::max(hi[k], p[k])),
                )
            });
        let size = vec3::norm(vec3::sub(hi, lo));
        let shared = |s: &Shut| {
            let [a, b] = [0, 1].map(|k| patch_points(&mesh, &s.walls[k]).unwrap_or_default());
            a.into_iter().filter(|q| b.binary_search(q).is_ok()).collect::<Vec<_>>()
        };
        let strips: Vec<(Shut, Vec<usize>)> = shut.iter().map(|s| (s.clone(), shared(s))).collect();
        let (spaces, closed) = gaps.closed(&mesh);
        let rigid = !gaps.gas && spaces.count() > 1 && closed.contains(&true);
        let movers: Vec<(String, Vec<usize>)> = (self.tech.moving.iter())
            .map(|n| (n.clone(), patch_points(&mesh, n).unwrap_or_default()))
            .collect();
        let dt = gaps.dt;
        let steps = ((to - from) / dt * (1.0 - 1e-9)).ceil().max(1.0) as usize;
        for k in 1..=steps {
            cancel::step(k);
            let t = (from + k as f64 * dt).min(to);
            for (s, points) in &strips {
                for &q in points {
                    let [a, b] = [0, 1].map(|k| self.carried(&s.walls[k], x[q], t));
                    let apart = vec3::norm(vec3::sub(a, b));
                    if apart > TOGETHER * size {
                        return Err(vec![d(
                            &s.key,
                            format!(
                                "at {t} s, while the gap is shut, the motions of '{}' and '{}' put a point that they share at ({:.4e}, \
                                 {:.4e}, {:.4e}) {apart:.3e} m apart: walls that touch rest on each other or move together",
                                s.walls[0], s.walls[1], x[q][0], x[q][1], x[q][2]
                            ),
                        )]);
                    }
                }
            }
            let moved = |(n, points): &(String, Vec<usize>)| points.iter().any(|&q| self.carried(n, x[q], t) != x[q]);
            if !rigid || !movers.iter().any(moved) {
                continue;
            }
            let at = |e: String| vec![d(&last.key, format!("at {t} s: {e}"))];
            self.place_walls(t);
            let points = self.tech.points(&self.map_at(t)).map_err(at)?;
            let now = moved_mesh(&mesh, points).map_err(|e| at(e.to_string()))?;
            let mut volume = vec![0.0; spaces.count()];
            for (c, v) in now.cell_volumes().iter().enumerate() {
                volume[spaces.of[c]] += v;
            }
            for s in (0..volume.len()).filter(|&s| closed[s]) {
                let change = volume[s] / spaces.volume[s] - 1.0;
                if change.abs() > RIGID_SPACE {
                    return Err(at(format!(
                        "the shut gap closes off a space of {:.3e} m3 whose volume changes by {change:.2e} of itself, which an \
                         incompressible fluid cannot follow: use fluid.density = \"ideal_gas\", or give the space a patch with a \
                         fixed pressure",
                        spaces.volume[s]
                    )));
                }
            }
        }
        Ok(())
    }
}
