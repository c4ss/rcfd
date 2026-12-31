//! The walls of a turning rotor zone as the fluid participant of a coupled step (F-1045, ADR 1568).
//!
//! A wall point `X` of the rotor (angle 0) is at `O + R(theta) (X - O + d)`: the structure lives in the rotor frame
//! (ADR 0931 D6), so the displacement `d` comes in rotor components and the load of every face goes back in them,
//! `R(-theta)` times the load in space, `theta` the angle of the time the load belongs to. What the structure feels because
//! its frame turns (Coriolis, centrifugal) is the structure's.

use super::{Fluid, Participant};
use crate::fsi::WallPressure;
use crate::motion_coupling::Start;
use crate::motion_mesh::{
    DeformingRotorJoin, FluidLoad, MeshTechnique, MotionSource, Prescribed, RotorState, StepData,
};
use crate::pimple::PimpleSolver;
use crate::sixdof::patch_face_forces;
use rcfd_core::vec3::{self, Vec3};
use rcfd_mesh::motion::{mat_vec, patch_points, rotation_matrix};
use std::collections::HashMap;

/// The flow in and around a rotor that turns as prescribed while a structure moves its walls.
pub struct RotorWall {
    /// The flow.
    pub flow: PimpleSolver,
    /// How the wall pressure of the force is evaluated (ADR 0252). The constructor sets the prescribed gradient.
    pub wall_pressure: WallPressure,
    /// The fixed-flux pressure gradient of the walls of the last flow step (empty before the first); part of the state.
    pub wall_dpdn: Vec<f64>,
    join: DeformingRotorJoin,
    motion: Prescribed,
    reference: Vec<Vec3>,
    faces: Vec<Vec<usize>>,
    saved: Option<(Start, Vec<f64>, RotorState)>,
}

fn key(x: Vec3) -> [u64; 3] {
    x.map(f64::to_bits)
}

impl RotorWall {
    /// The deforming walls of `join` as a participant, the rotor at `angle(t)` [rad]. `flow` stands on the join's mesh, at a
    /// time at which the rotor has the join's angle; the displacement the join was made with holds until the first step.
    /// The wall points are those of the deforming patches on the rotor at angle 0, in ascending order of their index there;
    /// the faces go patch by patch.
    ///
    /// Refused: a flow on another mesh, another angle at the flow's time, and the settings `corrector_control` and
    /// `outer_scale_window`, whose schedules span steps. A step refuses what [`DeformingRotorJoin`] does.
    pub fn new(
        flow: PimpleSolver,
        join: DeformingRotorJoin,
        angle: Box<dyn Fn(f64) -> f64 + Send + Sync>,
    ) -> Result<RotorWall, String> {
        if flow.settings.corrector_control.is_some() || flow.settings.outer_scale_window.is_some() {
            return Err("rotor wall: corrector_control and outer_scale_window are not supported".into());
        }
        if flow.geom.mesh.points() != join.mesh().points() || flow.geom.mesh.n_faces() != join.mesh().n_faces() {
            return Err("rotor wall: the flow does not stand on the join's mesh".into());
        }
        let (at, held) = (angle(flow.time), join.angle());
        // a NaN angle is refused too
        if (at - held).abs() > 1e-12 || at.is_nan() {
            return Err(format!(
                "rotor wall: the rotor is at {at} rad at t = {} s, the join at {held} rad",
                flow.time
            ));
        }
        let rotor = join.reference().rotor();
        let mut ids: Vec<usize> = Vec::new();
        for name in join.deforming() {
            ids.extend(patch_points(rotor, name).ok_or_else(|| format!("rotor wall: no patch '{name}'"))?);
        }
        ids.sort_unstable();
        ids.dedup();
        let mut faces = Vec::new();
        for p in join.deforming().iter().filter_map(|n| rotor.patch(n)) {
            for f in p.faces() {
                let of = |q| {
                    ids.binary_search(q)
                        .map_err(|_| "rotor wall: a face point is not a patch point".to_string())
                };
                faces.push(
                    rotor
                        .face_points(f)
                        .iter()
                        .map(of)
                        .collect::<Result<Vec<usize>, String>>()?,
                );
            }
        }
        let reference: Vec<Vec3> = ids.iter().map(|&q| rotor.points()[q]).collect();
        let motion = Prescribed::new(
            join.reference().origin(),
            join.reference().axis(),
            angle,
            Box::new(|_| vec3::ZERO),
        );
        Ok(RotorWall {
            flow,
            wall_pressure: WallPressure::PrescribedGradient,
            wall_dpdn: Vec::new(),
            join,
            motion,
            reference,
            faces,
            saved: None,
        })
    }

    /// The angle of the rotor [rad].
    pub fn angle(&self) -> f64 {
        self.join.angle()
    }

    /// The join, with the mesh of the present time.
    pub fn join(&self) -> &DeformingRotorJoin {
        &self.join
    }
}

impl Participant for RotorWall {
    fn name(&self) -> &str {
        "fluid"
    }

    fn time(&self) -> f64 {
        self.flow.time
    }

    fn checkpoint(&mut self) -> Result<(), String> {
        self.saved = Some((Start::of(&mut self.flow)?, self.wall_dpdn.clone(), self.join.state()));
        Ok(())
    }

    fn restore(&mut self) -> Result<(), String> {
        let (flow, dpdn, join) = self.saved.as_ref().ok_or("rotor wall: restore without a checkpoint")?;
        flow.restore(&mut self.flow)?;
        self.wall_dpdn.clone_from(dpdn);
        self.join.set_state(join);
        Ok(())
    }
}

impl Fluid for RotorWall {
    fn point_coordinates(&self) -> Vec<Vec3> {
        self.reference.clone()
    }

    fn face_points(&self) -> Vec<Vec<usize>> {
        self.faces.clone()
    }

    /// In rotor components.
    fn forces(&self) -> Result<Vec<Vec3>, String> {
        let gradient = (self.wall_pressure == WallPressure::PrescribedGradient && !self.wall_dpdn.is_empty())
            .then_some(self.wall_dpdn.as_slice());
        let (s, (rho, nu)) = (&self.flow, self.join.fluid());
        let mut load = patch_face_forces(&s.geom, &s.u, &s.p, rho, nu, self.join.deforming(), gradient)?;
        let back = rotation_matrix(self.join.reference().axis(), -self.angle());
        for f in &mut load {
            *f = mat_vec(&back, *f);
        }
        Ok(load)
    }

    /// `displacements` and the forces in rotor components.
    fn advance(&mut self, dt: f64, displacements: &[Vec3]) -> Result<Vec<Vec3>, String> {
        if displacements.len() != self.reference.len() {
            return Err(format!(
                "rotor wall: {} displacements for {} wall points",
                displacements.len(),
                self.reference.len()
            ));
        }
        let at: HashMap<[u64; 3], Vec3> = self
            .reference
            .iter()
            .map(|x| key(*x))
            .zip(displacements.iter().copied())
            .collect();
        self.join.set_displacement(Box::new(move |x, _| at[&key(x)]));
        let pose = self.motion.trial(self.flow.time, dt, FluidLoad::default())?;
        let data = self.join.step_data(&mut self.flow, &pose, dt)?;
        self.wall_dpdn = match &data {
            StepData::Sliding(_, dpdn) | StepData::Moved { walls: dpdn, .. } => dpdn.clone(),
            _ => return Err("rotor wall: a step other than implicit Euler on the full annulus".into()),
        };
        let moved = matches!(data, StepData::Moved { .. });
        data.run(&mut self.flow, dt)?;
        // F-1655, ADR 1736
        if let Some(w) = self.flow.retimed_walls().filter(|_| moved) {
            self.wall_dpdn = w.to_vec();
        }
        self.flow.undiverged().map_err(|e| format!("rotor wall: {e}"))?;
        if !self.flow.u.values.iter().flatten().all(|x| x.is_finite()) {
            return Err("rotor wall: non-finite velocity".into());
        }
        self.join.accept();
        self.forces()
    }
}
