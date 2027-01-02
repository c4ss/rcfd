//! Heat through the walls of a k-omega SST run of constant density (F-1796, ADR 1852 D1).

use super::{KOmegaSst, SstWallMode};
use rcfd_linalg::vecops::map_costly;

impl KOmegaSst {
    /// Thermal diffusivity of every wall face that returns the heat flux of the law of the wall
    /// ([`SpaldingLaw::t_plus`](crate::wall::SpaldingLaw::t_plus)) for the temperature of the wall cell, as
    /// `(global face, diffusivity)`: `flux = u_tau dT/T+ = a dT/y`, so `a = nu y+/T+`. It is the molecular `nu/prandtl` where the
    /// wall is resolved, before the first sweep, and with [`SstWallMode::LowRe`], which has no law of the wall. For smooth walls.
    pub fn wall_heat_diffusivity(&self, prandtl: f64, prandtl_t: f64) -> Vec<(usize, f64)> {
        let molecular = self.nu / prandtl;
        let low_re = self.wall_mode == SstWallMode::LowRe;
        map_costly(self.wall_faces.len(), |i| {
            let y_plus = self.y_plus[i];
            let a = if low_re || y_plus <= 1e-6 {
                molecular
            } else {
                let t_plus = self.law.t_plus(self.law.u_plus(y_plus), prandtl, prandtl_t);
                (self.nu * y_plus / t_plus).max(molecular)
            };
            (self.wall_faces[i], a)
        })
    }
}
