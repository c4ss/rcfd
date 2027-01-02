//! Wall distance and standard wall functions (F-040).
//!
//! Wall distance is the exact Euclidean distance from a cell centre to the
//! nearest wall face (every face is split into a triangle fan). The wall
//! functions are the equilibrium log-law functions of Launder and Spalding,
//! "The numerical computation of turbulent flows", Comput. Methods Appl. Mech.
//! Eng. 3 (1974) 269-289: `u+ = ln(E y+) / kappa` above the intersection
//! `y+ = y+_lam` with the viscous sublayer law `u+ = y+`, expressed as an
//! eddy viscosity on the wall faces so that the wall shear stress is
//! `(nu + nu_t,w) u_P / y_P`.

use rcfd_core::vec3::{self, Vec3};
use rcfd_core::{Error, Result};
use rcfd_mesh::Mesh;

pub mod search;

/// Constants of the log law and of the k-epsilon family.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct WallConstants {
    /// von Karman constant.
    pub kappa: f64,
    /// Log-law roughness parameter `E` (smooth wall).
    pub e: f64,
    /// Eddy-viscosity constant `C_mu`.
    pub cmu: f64,
}

impl Default for WallConstants {
    fn default() -> Self {
        // Launder and Spalding (1974): kappa = 0.4187 and E = 9.793 are often rounded to 0.41 / 9.8.
        WallConstants {
            kappa: 0.41,
            e: 9.8,
            cmu: 0.09,
        }
    }
}

impl WallConstants {
    /// Additive constant `B = ln(E) / kappa` of the log law `u+ = ln(y+) / kappa + B`.
    pub fn b(&self) -> f64 {
        self.e.ln() / self.kappa
    }

    /// `y+` at which the log law and the viscous sublayer law `u+ = y+` intersect.
    pub fn y_plus_lam(&self) -> f64 {
        let mut y = 11.0;
        for _ in 0..50 {
            y = (self.e * y).ln() / self.kappa;
        }
        y
    }

    /// Log-law velocity `u+` for a given `y+` (viscous sublayer below the intersection).
    pub fn u_plus(&self, y_plus: f64) -> f64 {
        if y_plus < self.y_plus_lam() {
            y_plus
        } else {
            (self.e * y_plus).ln() / self.kappa
        }
    }

    /// Friction velocity from the velocity `u_p` at distance `y` from the wall, by solving
    /// `u_p / u_tau = u+(y u_tau / nu)` with Newton's method.
    pub fn u_tau_from_velocity(&self, nu: f64, u_p: f64, y: f64) -> f64 {
        let u = u_p.abs();
        if u == 0.0 {
            return 0.0;
        }
        let lam = (nu * u / y).sqrt();
        if lam * y / nu < self.y_plus_lam() {
            return lam;
        }
        // f(ut) = ut ln(E y ut / nu) / kappa - u = 0
        let mut ut = lam;
        for _ in 0..60 {
            let yp = y * ut / nu;
            let f = ut * (self.e * yp).ln() / self.kappa - u;
            let df = ((self.e * yp).ln() + 1.0) / self.kappa;
            let step = f / df;
            ut = (ut - step).max(1e-12);
            if step.abs() < 1e-14 * ut {
                break;
            }
        }
        ut
    }

    /// Wall eddy viscosity from the first-cell velocity (equilibrium log law):
    /// `nu_t,w = u_tau^2 y / u_p - nu`, zero in the viscous sublayer.
    pub fn nut_wall_from_velocity(&self, nu: f64, u_p: f64, y: f64) -> f64 {
        let u = u_p.abs();
        if u == 0.0 {
            return 0.0;
        }
        let ut = self.u_tau_from_velocity(nu, u, y);
        (ut * ut * y / u - nu).max(0.0)
    }

    /// Wall eddy viscosity from the turbulent kinetic energy of the first cell (k-based wall
    /// function): `y* = C_mu^(1/4) sqrt(k) y / nu`, `nu_t,w = nu (y* kappa / ln(E y*) - 1)` for
    /// `y*` above the intersection and zero below it.
    pub fn nut_wall_from_k(&self, nu: f64, k: f64, y: f64) -> f64 {
        let ystar = self.cmu.powf(0.25) * k.max(0.0).sqrt() * y / nu;
        if ystar < self.y_plus_lam() {
            0.0
        } else {
            nu * (ystar * self.kappa / (self.e * ystar).ln() - 1.0)
        }
    }

    /// k-based wall eddy viscosity from Spalding's law (F-300, ADR 0225 D4): `nu_t,w = nu (y* / u+ - 1)` with
    /// `y* = C_mu^(1/4) sqrt(k) y / nu` and `u+` the root of Spalding's law `y+(u+) = y*` with these `kappa` and `E`
    /// ([`SpaldingLaw::u_plus`]). [`WallConstants::nut_wall_from_k`] is the same expression with the two-branch law
    /// `u+ = min(y*, ln(E y*) / kappa)`, whose switch at `y*_lam` is a kink; Spalding's single formula has the same two limits and
    /// no switch. Zero for `y* <= 0`; the `max(0, .)` only removes a round-off sign (`y+(u+) > u+` for `u+ > 0`).
    pub fn nut_wall_from_k_spalding(&self, nu: f64, k: f64, y: f64) -> f64 {
        let ystar = self.cmu.powf(0.25) * k.max(0.0).sqrt() * y / nu;
        let law = SpaldingLaw {
            kappa: self.kappa,
            e: self.e,
        };
        let up = law.u_plus(ystar);
        if up <= 0.0 {
            return 0.0;
        }
        (nu * (ystar / up - 1.0)).max(0.0)
    }
}

/// Spalding's single-formula law of the wall (J. Appl. Mech. 28 (1961) 455-458), valid from the
/// viscous sublayer through the log layer without a switch:
/// `y+ = u+ + (1/E) [exp(kappa u+) - 1 - kappa u+ - (kappa u+)^2/2 - (kappa u+)^3/6]`, `E = exp(kappa B)`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SpaldingLaw {
    /// von Karman constant.
    pub kappa: f64,
    /// `E = exp(kappa B)` (B = 5.5 gives 9.5; rcfd uses the wall-function value 9.8).
    pub e: f64,
}

impl Default for SpaldingLaw {
    fn default() -> Self {
        SpaldingLaw { kappa: 0.41, e: 9.8 }
    }
}

impl SpaldingLaw {
    /// `y+` as a function of `u+`.
    pub fn y_plus(&self, u_plus: f64) -> f64 {
        let ku = self.kappa * u_plus;
        u_plus + (ku.exp() - 1.0 - ku - 0.5 * ku * ku - ku * ku * ku / 6.0) / self.e
    }

    /// `d y+ / d u+` (`d u+ / d y+` is its inverse).
    pub fn dy_du(&self, u_plus: f64) -> f64 {
        let ku = self.kappa * u_plus;
        1.0 + self.kappa / self.e * (ku.exp() - 1.0 - ku - 0.5 * ku * ku)
    }

    /// `u+` as a function of `y+`, the root of `y_plus(u+) = y+` (F-300, ADR 0225 D4). Bisection on `[0, y+]` (the law is
    /// increasing and `y+(u+) >= u+`) until the bracket is below `1e-3` of its upper end, then Newton's method from the upper end:
    /// the law is convex for `u+ >= 0`, so the iterates decrease monotonically to the root; it stops when a step is at most
    /// `1e-15 u+` (at most 50 steps). Zero for `y+ <= 0`.
    pub fn u_plus(&self, y_plus: f64) -> f64 {
        if y_plus.is_nan() || y_plus <= 0.0 {
            return 0.0;
        }
        let (mut lo, mut hi) = (0.0_f64, y_plus);
        for _ in 0..200 {
            if hi - lo <= 1e-3 * hi {
                break;
            }
            let mid = 0.5 * (lo + hi);
            if self.y_plus(mid) > y_plus {
                hi = mid;
            } else {
                lo = mid;
            }
        }
        let mut u = hi;
        for _ in 0..50 {
            let step = (self.y_plus(u) - y_plus) / self.dy_du(u);
            u -= step;
            if step.abs() <= 1e-15 * u {
                break;
            }
        }
        u
    }

    /// `T+` where the velocity is `u_plus`, in the layer of constant heat flux with the eddy viscosity this law implies,
    /// `mu_t/mu = dy+/du+ - 1` (F-1503, ADR 1646): `T+ = int_0^{u+} (dy+/du+) / (1/Pr + (dy+/du+ - 1)/Pr_t) du+`, by the
    /// five-point Gauss rule on pieces of at most one unit of `u+`. It is `Pr y+` at the wall and `u+` for `Pr = Pr_t = 1`.
    /// The same holds for a mass fraction with the Schmidt numbers.
    pub fn t_plus(&self, u_plus: f64, prandtl: f64, prandtl_t: f64) -> f64 {
        const RULE: [(f64, f64); 5] = [
            (-0.906_179_845_938_664, 0.236_926_885_056_189_1),
            (-0.538_469_310_105_683_1, 0.478_628_670_499_366_47),
            (0.0, 0.568_888_888_888_888_9),
            (0.538_469_310_105_683_1, 0.478_628_670_499_366_47),
            (0.906_179_845_938_664, 0.236_926_885_056_189_1),
        ];
        let pieces = u_plus.ceil().max(1.0);
        let half = 0.5 * u_plus / pieces;
        let mut sum = 0.0;
        for i in 0..pieces as usize {
            let middle = (2 * i + 1) as f64 * half;
            for (x, w) in RULE {
                let d = self.dy_du(middle + x * half);
                sum += w * d / (1.0 / prandtl + (d - 1.0) / prandtl_t);
            }
        }
        sum * half
    }

    /// Friction velocity from the tangential speed `u` at distance `y` (bisection on `u_tau`; the
    /// law is monotone). Zero speed gives zero.
    pub fn u_tau(&self, nu: f64, u: f64, y: f64) -> f64 {
        let u = u.abs();
        if u == 0.0 {
            return 0.0;
        }
        // g(ut) = y+(u/ut) - y ut / nu is decreasing in ut
        let g = |ut: f64| self.y_plus(u / ut) - y * ut / nu;
        let mut hi = 2.0 * u.max((nu * u / y).sqrt());
        let mut lo = hi * 1e-8;
        for _ in 0..200 {
            let mid = 0.5 * (lo + hi);
            if g(mid) > 0.0 {
                lo = mid;
            } else {
                hi = mid;
            }
            if hi - lo < 1e-14 * hi {
                break;
            }
        }
        0.5 * (lo + hi)
    }
}

/// Equivalent-sand-grain roughness with a velocity-shift law (F-203, ADR 0015):
/// `u+ = ln(E y+)/kappa - Delta B(k_s+)`, `k_s+ = k_s u_tau / nu` (`C_mu^(1/4) sqrt(k)` replaces `u_tau` in the
/// k-based k-epsilon wall functions).
///
/// `Delta B` after Cebeci and Bradshaw (1977), recalled from memory (not re-fetched): zero for `k_s+ <= 2.25`,
/// `(1/kappa) ln[(k_s+ - 2.25)/87.75 + C_s k_s+] sin[0.4258 (ln k_s+ - 0.811)]` for `2.25 < k_s+ < 90` (implemented with
/// the exact constants `0.4258 -> (pi/2)/ln 40`, `0.811 -> ln 2.25`, see [`Roughness::delta_b`]), and
/// `(1/kappa) ln(1 + C_s k_s+)` in the fully rough regime. `C_s` defaults to the value that makes the fully rough
/// law reproduce Nikuradse's `u+ = ln(y/k_s)/kappa + 8.5` for the smooth law's own constants
/// ([`Roughness::nikuradse_cs`]).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Roughness {
    /// Equivalent sand-grain height (length units); 0 = smooth wall.
    pub ks: f64,
    /// Roughness constant `C_s`.
    pub cs: f64,
}

impl Roughness {
    /// Smooth wall.
    pub const SMOOTH: Roughness = Roughness { ks: 0.0, cs: 0.0 };

    /// `C_s = exp(-kappa (8.5 - B))`, `B = ln(E)/kappa`.
    pub fn nikuradse_cs(kappa: f64, e: f64) -> f64 {
        (-kappa * (8.5 - e.ln() / kappa)).exp()
    }

    /// Rough wall of height `ks` with the Nikuradse-consistent `C_s` of the given smooth log law.
    pub fn new(ks: f64, kappa: f64, e: f64) -> Self {
        Roughness {
            ks,
            cs: Self::nikuradse_cs(kappa, e),
        }
    }

    /// Whether the wall is rough.
    pub fn is_rough(&self) -> bool {
        self.ks > 0.0
    }

    /// Velocity shift `Delta B(k_s+)`.
    pub fn delta_b(&self, ks_plus: f64, kappa: f64) -> f64 {
        if ks_plus <= 2.25 {
            0.0
        } else if ks_plus < 90.0 {
            // The published constants 0.4258 and 0.811 are rounded forms of (pi/2)/ln(90/2.25) and ln(2.25); the exact
            // forms make Delta B continuous at both ends (the rounded ones jump by 6e-5 at 2.25 and 3e-8 at 90).
            let theta = std::f64::consts::FRAC_PI_2 * (ks_plus / 2.25).ln() / 40f64.ln();
            // limited below by zero: with the Nikuradse-consistent C_s (about 0.3) the bracket is below 1 just above
            // 2.25 and the raw formula would give a (non-physical) friction reduction of up to 1e-3 in u+
            (((ks_plus - 2.25) / 87.75 + self.cs * ks_plus).ln() / kappa * theta.sin()).max(0.0)
        } else {
            (1.0 + self.cs * ks_plus).ln() / kappa
        }
    }

    /// Effective log-law constant `E exp(-kappa Delta B)` at the given `k_s+`.
    pub fn e_eff(&self, ks_plus: f64, kappa: f64, e: f64) -> f64 {
        e * (-kappa * self.delta_b(ks_plus, kappa)).exp()
    }
}

impl WallConstants {
    /// Rough-wall version of [`WallConstants::nut_wall_from_k`]: the log-law constant is replaced by
    /// `E exp(-kappa Delta B(k_s*))`, `k_s* = C_mu^(1/4) sqrt(k) k_s/nu`. The logarithm is limited below by 1
    /// (the cell centre must lie above the roughness height; the caller warns otherwise).
    pub fn nut_wall_from_k_rough(&self, nu: f64, k: f64, y: f64, rough: &Roughness) -> f64 {
        let ustar = self.cmu.powf(0.25) * k.max(0.0).sqrt();
        let ystar = ustar * y / nu;
        if ystar < self.y_plus_lam() {
            0.0
        } else {
            let e_eff = rough.e_eff(ustar * rough.ks / nu, self.kappa, self.e);
            let ln = (e_eff * ystar).ln().max(1.0);
            (nu * (ystar * self.kappa / ln - 1.0)).max(0.0)
        }
    }

    /// Scalable wall function (Grotjans and Menter, ECCOMAS 1998, as recalled; not re-fetched): the logarithm uses
    /// `max(y*, y*_lam)`. Returns the EFFECTIVE wall-face viscosity `nu + nu_t,w` (it can be below `nu` when
    /// `y* < y*_lam`) with a floor of `0.05 nu`.
    pub fn nu_eff_wall_scalable(&self, nu: f64, k: f64, y: f64, rough: &Roughness) -> f64 {
        let ustar = self.cmu.powf(0.25) * k.max(0.0).sqrt();
        let ystar = (ustar * y / nu).max(1e-12);
        let yt = ystar.max(self.y_plus_lam());
        let e_eff = if rough.is_rough() {
            rough.e_eff(ustar * rough.ks / nu, self.kappa, self.e)
        } else {
            self.e
        };
        let ln = (e_eff * yt).ln().max(1.0);
        (nu * ystar * self.kappa / ln).max(0.05 * nu)
    }
}

/// The wall layer of the non-equilibrium wall function (F-1280, ADR 1481 D2): total shear stress `tau = tau_w + P y` (per unit
/// density; Shih et al., NASA/TM-1999-209398, Eq. 14), `nu_t = 0` below `y_v = y*_lam nu / u*` and `nu_t = kappa u* y` above it.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PressureLayer {
    /// Wall shear stress `tau_w` (signed with the tangential speed).
    pub tau_w: f64,
    /// What the cell average of `tau^2 / nu_t` over the wall cell has beyond its `tau_w^2` part.
    pub extra_production: f64,
}

impl WallConstants {
    /// Wall shear and added production of a wall cell of height `2 y` with speed `u_t` and driving pressure gradient `p_s`
    /// along it (ADR 1481 D2). `p_s = 0` gives the standard wall function's shear and no added production.
    pub fn pressure_layer(&self, nu: f64, k: f64, y: f64, u_t: f64, p_s: f64) -> PressureLayer {
        let ustar = self.cmu.powf(0.25) * k.max(0.0).sqrt();
        let nu_eff = nu + self.nut_wall_from_k(nu, k, y);
        if u_t <= 0.0 || p_s == 0.0 {
            return PressureLayer {
                tau_w: nu_eff * u_t / y,
                extra_production: 0.0,
            };
        }
        let y_v = if ustar > 0.0 {
            self.y_plus_lam() * nu / ustar
        } else {
            f64::INFINITY
        };
        // the velocity that the pressure gradient takes from the wall layer
        let du = if y > y_v {
            p_s * (y_v * y_v / (2.0 * nu) + (y - y_v) / (self.kappa * ustar))
        } else {
            p_s * y * y / (2.0 * nu)
        };
        let ratio = ((u_t - du) / u_t).clamp(0.0, 2.0);
        let tau_w = (nu_eff * ratio).max(0.05 * nu) * u_t / y;
        let y_n = 2.0 * y;
        let extra_production = if y_n > y_v {
            (2.0 * tau_w * p_s * (y_n - y_v) + 0.5 * p_s * p_s * (y_n * y_n - y_v * y_v)) / (self.kappa * ustar * y_n)
        } else {
            0.0
        };
        PressureLayer {
            tau_w,
            extra_production,
        }
    }
}

impl SpaldingLaw {
    /// `y+(u+)` with an explicit log-law constant `e` (rough walls: `e` = effective constant).
    pub fn y_plus_with_e(&self, u_plus: f64, e: f64) -> f64 {
        let ku = self.kappa * u_plus;
        u_plus + (ku.exp() - 1.0 - ku - 0.5 * ku * ku - ku * ku * ku / 6.0) / e
    }

    /// `d y+/d u+` with an explicit log-law constant `e`.
    pub fn dy_du_with_e(&self, u_plus: f64, e: f64) -> f64 {
        let ku = self.kappa * u_plus;
        1.0 + self.kappa / e * (ku.exp() - 1.0 - ku - 0.5 * ku * ku)
    }

    /// Effective constant `E exp(-kappa Delta B(k_s u_tau/nu))` of a rough wall at friction velocity `ut`.
    pub fn e_rough(&self, nu: f64, ut: f64, rough: &Roughness) -> f64 {
        rough.e_eff(ut * rough.ks / nu, self.kappa, self.e)
    }

    /// Friction velocity over a rough wall (bisection; `k_s+` follows `u_tau` inside the iteration).
    pub fn u_tau_rough(&self, nu: f64, u: f64, y: f64, rough: &Roughness) -> f64 {
        let u = u.abs();
        if u == 0.0 {
            return 0.0;
        }
        let g = |ut: f64| self.y_plus_with_e(u / ut, self.e_rough(nu, ut, rough)) - y * ut / nu;
        let mut hi = 2.0 * u.max((nu * u / y).sqrt());
        let mut lo = hi * 1e-8;
        for _ in 0..200 {
            let mid = 0.5 * (lo + hi);
            if g(mid) > 0.0 {
                lo = mid;
            } else {
                hi = mid;
            }
            if hi - lo < 1e-14 * hi {
                break;
            }
        }
        0.5 * (lo + hi)
    }
}

/// Kader's (1981) smooth blend of the viscous and logarithmic laws, used by the enhanced wall treatment
/// (constants recalled from memory, not re-fetched): `u+ = exp(Gamma) y+ + exp(1/Gamma) ln(E y+)/kappa`,
/// `Gamma = -0.01 y+^4/(1 + 5 y+)`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct KaderLaw {
    /// von Karman constant.
    pub kappa: f64,
    /// Log-law constant `E`.
    pub e: f64,
}

impl Default for KaderLaw {
    fn default() -> Self {
        KaderLaw { kappa: 0.41, e: 9.8 }
    }
}

impl KaderLaw {
    /// `u+` as a function of `y+`.
    pub fn u_plus(&self, y_plus: f64) -> f64 {
        if y_plus <= 0.0 {
            return 0.0;
        }
        let gamma = -0.01 * y_plus.powi(4) / (1.0 + 5.0 * y_plus);
        let turb = (self.e * y_plus).ln() / self.kappa;
        gamma.exp() * y_plus + (1.0 / gamma).exp() * turb
    }

    /// `d u+/d y+` (central difference of the closed form).
    pub fn du_dy(&self, y_plus: f64) -> f64 {
        let h = 1e-5 * y_plus.max(1e-3);
        (self.u_plus(y_plus + h) - self.u_plus((y_plus - h).max(0.0))) / (y_plus + h - (y_plus - h).max(0.0))
    }

    /// Friction velocity from the tangential speed `u` at distance `y` (bisection; `u_tau u+(y u_tau/nu)` is
    /// monotone in `u_tau`).
    pub fn u_tau(&self, nu: f64, u: f64, y: f64) -> f64 {
        let u = u.abs();
        if u == 0.0 {
            return 0.0;
        }
        let g = |ut: f64| ut * self.u_plus(y * ut / nu) - u;
        let mut hi = 2.0 * u.max((nu * u / y).sqrt());
        let mut lo = hi * 1e-8;
        for _ in 0..200 {
            let mid = 0.5 * (lo + hi);
            if g(mid) > 0.0 {
                hi = mid;
            } else {
                lo = mid;
            }
            if hi - lo < 1e-14 * hi {
                break;
            }
        }
        0.5 * (lo + hi)
    }
}

/// Distance from `p` to the triangle `(a, b, c)`.
fn point_triangle_distance(p: Vec3, a: Vec3, b: Vec3, c: Vec3) -> f64 {
    // Ericson, Real-Time Collision Detection, section 5.1.5 (closest point on a triangle).
    let ab = vec3::sub(b, a);
    let ac = vec3::sub(c, a);
    let ap = vec3::sub(p, a);
    let d1 = vec3::dot(ab, ap);
    let d2 = vec3::dot(ac, ap);
    let closest = if d1 <= 0.0 && d2 <= 0.0 {
        a
    } else {
        let bp = vec3::sub(p, b);
        let d3 = vec3::dot(ab, bp);
        let d4 = vec3::dot(ac, bp);
        if d3 >= 0.0 && d4 <= d3 {
            b
        } else {
            let vc = d1 * d4 - d3 * d2;
            if vc <= 0.0 && d1 >= 0.0 && d3 <= 0.0 {
                vec3::add(a, vec3::scale(ab, d1 / (d1 - d3)))
            } else {
                let cp = vec3::sub(p, c);
                let d5 = vec3::dot(ab, cp);
                let d6 = vec3::dot(ac, cp);
                if d6 >= 0.0 && d5 <= d6 {
                    c
                } else {
                    let vb = d5 * d2 - d1 * d6;
                    if vb <= 0.0 && d2 >= 0.0 && d6 <= 0.0 {
                        vec3::add(a, vec3::scale(ac, d2 / (d2 - d6)))
                    } else {
                        let va = d3 * d6 - d5 * d4;
                        if va <= 0.0 && (d4 - d3) >= 0.0 && (d5 - d6) >= 0.0 {
                            let w = (d4 - d3) / ((d4 - d3) + (d5 - d6));
                            vec3::add(b, vec3::scale(vec3::sub(c, b), w))
                        } else {
                            let denom = 1.0 / (va + vb + vc);
                            let v = vb * denom;
                            let w = vc * denom;
                            vec3::add(a, vec3::add(vec3::scale(ab, v), vec3::scale(ac, w)))
                        }
                    }
                }
            }
        }
    };
    vec3::norm(vec3::sub(p, closest))
}

/// Exact distance of every cell centre to the nearest face of the named wall patches.
pub fn wall_distance(mesh: &Mesh, wall_patches: &[&str]) -> Result<Vec<f64>> {
    distance_to(mesh, &wall_triangles(mesh, wall_patches)?)
}

/// A way across one or more periodic sides: `x -> turn x + shift`.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Crossing {
    turn: [[f64; 3]; 3],
    shift: Vec3,
    /// The sum of the angles it turns by.
    angle: f64,
}

impl Crossing {
    /// No side at all.
    pub(crate) const NONE: Crossing = Crossing {
        turn: [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]],
        shift: [0.0; 3],
        angle: 0.0,
    };

    pub(crate) fn of(&self, v: Vec3) -> Vec3 {
        vec3::add(self.turn.map(|r| vec3::dot(r, v)), self.shift)
    }

    fn then(&self, side: &Crossing) -> Crossing {
        let col = |j: usize| [self.turn[0][j], self.turn[1][j], self.turn[2][j]];
        Crossing {
            turn: side.turn.map(|r| [0, 1, 2].map(|j| vec3::dot(r, col(j)))),
            shift: side.of(self.shift),
            angle: self.angle + side.angle,
        }
    }
}

/// [`wall_distance`] on a mesh with periodic patches, to the wall faces and their images one period forward and back (F-1046,
/// ADR 1273 D3); without periodic patches the same as [`wall_distance`].
pub fn wall_distance_periodic(geom: &rcfd_fv::FvGeometry, wall_patches: &[&str]) -> Result<Vec<f64>> {
    let mesh = &geom.mesh;
    let base = wall_triangles(mesh, wall_patches)?;
    let mut tris = base.clone();
    for (pi, p) in mesh.patches().iter().enumerate() {
        // the period from the partner patch to this one: x -> R x + t
        let (Some(map), Some(f)) = (&geom.periodic_partner[pi], p.faces().next()) else {
            continue;
        };
        let turn = |v: Vec3| match &geom.periodic_rot[pi] {
            Some(r) => [0, 1, 2].map(|i| vec3::dot(r[i], v)),
            None => v,
        };
        let cf = mesh.face_centres();
        let t = vec3::sub(cf[f], turn(cf[map[0]]));
        let image: Vec<[Vec3; 3]> = base.iter().map(|q| q.map(|v| vec3::add(turn(v), t))).collect();
        // the wrap patches repeat the period of the seams
        let known = tris.chunks(base.len()).any(|c| {
            c[0].iter()
                .zip(&image[0])
                .all(|(a, b)| vec3::norm(vec3::sub(*a, *b)) <= 1e-9 * vec3::norm(*a))
        });
        if !known {
            tris.extend(image);
        }
    }
    distance_to(mesh, &tris)
}

/// [`wall_distance`] on a mesh with periodic patches, to the wall faces and to their images across any number of periodic sides
/// (F-1782, ADR 1838); [`wall_distance_periodic`] looks across one side only. Without periodic patches the same as [`wall_distance`].
///
/// The images come in rings: across one side, across two, and so on. The line from a point to its nearest wall across `n` sides runs
/// through a copy of the mesh where that wall is `n - 1` sides away, so the search ends with the first ring that is nearer to no cell.
pub fn wall_distance_across(geom: &rcfd_fv::FvGeometry, wall_patches: &[&str]) -> Result<Vec<f64>> {
    Ok(distance_and_ways(geom, wall_patches)?.0)
}

/// The error text of a `wall_distance` option of a model that is not `across`; `inside` is what a new model has.
pub(crate) fn no_such_distance(value: &str) -> String {
    format!("wall_distance = '{value}': the option takes across, a new model has inside")
}

/// For every cell the index into `faces` of the wall face whose centre, or its image on one of the `ways`, is nearest (F-1782).
pub(crate) fn nearest_across(geom: &rcfd_fv::FvGeometry, ways: &[Crossing], faces: &[usize]) -> Vec<usize> {
    let fc = geom.mesh.face_centres();
    let centres: Vec<(usize, Vec3)> = (ways.iter())
        .flat_map(|w| faces.iter().enumerate().map(|(i, &f)| (i, w.of(fc[f]))))
        .collect();
    (geom.mesh.cell_centres().iter())
        .map(|&p| {
            let mut best = (f64::INFINITY, 0);
            for &(i, c) in &centres {
                let r = vec3::sub(p, c);
                let d2 = vec3::dot(r, r);
                if d2 < best.0 {
                    best = (d2, i);
                }
            }
            best.1
        })
        .collect()
}

/// The distances of [`wall_distance_across`] and the ways across the sides that were searched, the first of them none at all.
pub(crate) fn distance_and_ways(
    geom: &rcfd_fv::FvGeometry,
    wall_patches: &[&str],
) -> Result<(Vec<f64>, Vec<Crossing>)> {
    let mesh = &geom.mesh;
    let base = wall_triangles(mesh, wall_patches)?;
    let mut sides: Vec<Crossing> = Vec::new();
    for (pi, p) in mesh.patches().iter().enumerate() {
        // the period from the partner patch to this one: x -> R x + t
        let (Some(map), Some(f)) = (&geom.periodic_partner[pi], p.faces().next()) else {
            continue;
        };
        let here = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];
        let mut side = Crossing {
            turn: geom.periodic_rot[pi].unwrap_or(here),
            shift: [0.0; 3],
            angle: p.rotation.as_ref().map_or(0.0, |r| r.angle),
        };
        let cf = mesh.face_centres();
        side.shift = vec3::sub(cf[f], side.of(cf[map[0]]));
        sides.push(side);
    }
    let mut seen = vec![Crossing::NONE];
    let mut d = distance_to(mesh, &base)?;
    if sides.is_empty() {
        return Ok((d, seen));
    }
    // three points that tell one image from another
    let (lo, hi) = mesh
        .points()
        .iter()
        .fold(([f64::INFINITY; 3], [f64::NEG_INFINITY; 3]), |(lo, hi), p| {
            ([0, 1, 2].map(|k| lo[k].min(p[k])), [0, 1, 2].map(|k| hi[k].max(p[k])))
        });
    let near = 1e-9 * vec3::norm(vec3::sub(hi, lo));
    let marks = [lo, [hi[0], lo[1], lo[2]], [lo[0], hi[1], lo[2]]];
    let same = |a: &Crossing, b: &Crossing| marks.iter().all(|&m| vec3::norm(vec3::sub(a.of(m), b.of(m))) <= near);
    let mut ring = seen.clone();
    loop {
        let mut next = Vec::new();
        for (at, side) in ring.iter().flat_map(|a| sides.iter().map(move |s| (a, s))) {
            let image = at.then(side);
            // a straight line never goes round by more than half a turn; the wrap patches repeat the period of the seams
            if image.angle.abs() <= std::f64::consts::PI + 1e-9 && !seen.iter().any(|s| same(s, &image)) {
                seen.push(image);
                next.push(image);
            }
        }
        if next.is_empty() {
            return Ok((d, seen));
        }
        let tris: Vec<[Vec3; 3]> = next
            .iter()
            .flat_map(|i| base.iter().map(|q| q.map(|v| i.of(v))))
            .collect();
        let mut nearer = false;
        for (d, image) in d.iter_mut().zip(distance_to(mesh, &tris)?) {
            nearer |= image < *d * (1.0 - 1e-9);
            *d = d.min(image);
        }
        if !nearer {
            return Ok((d, seen));
        }
        ring = next;
    }
}

/// The triangles of all wall faces (fan around the face centre).
fn wall_triangles(mesh: &Mesh, wall_patches: &[&str]) -> Result<Vec<[Vec3; 3]>> {
    let pts = mesh.points();
    let mut tris: Vec<[Vec3; 3]> = Vec::new();
    for name in wall_patches {
        let patch = mesh
            .patch(name)
            .ok_or_else(|| Error::Mesh(format!("wall distance: mesh has no patch '{name}'")))?;
        for f in patch.faces() {
            let ids = mesh.face_points(f);
            let c = mesh.face_centres()[f];
            for i in 0..ids.len() {
                tris.push([pts[ids[i]], pts[ids[(i + 1) % ids.len()]], c]);
            }
        }
    }
    if tris.is_empty() {
        return Err(Error::Mesh("wall distance: no wall faces".into()));
    }
    Ok(tris)
}

/// Exact distance of every cell centre to the nearest of the triangles `tris` (F-1442, ADR 1578: a tree picks the candidates).
fn distance_to(mesh: &Mesh, tris: &[[Vec3; 3]]) -> Result<Vec<f64>> {
    let walls = search::WallSearch::new(tris);
    let mut scratch = search::Scratch::default();
    Ok(mesh
        .cell_centres()
        .iter()
        .map(|&p| walls.distance(p, &mut scratch))
        .collect())
}

/// `y+ = u_tau y / nu` of every given wall face from the wall-adjacent cell velocity (log-law `u_tau`),
/// `y` being the normal distance of the cell centre from the face.
pub fn wall_y_plus(
    geom: &rcfd_fv::FvGeometry,
    u: &rcfd_fv::VectorField,
    wc: &WallConstants,
    nu: f64,
    faces: &[usize],
) -> Vec<f64> {
    faces
        .iter()
        .map(|&f| {
            let c = geom.mesh.owner()[f];
            let y = geom.dn[f - geom.n_internal];
            let n = geom.normal(f);
            let v = u.values[c];
            let t = vec3::sub(v, vec3::scale(n, vec3::dot(v, n)));
            wc.u_tau_from_velocity(nu, vec3::norm(t), y) * y / nu
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn constants_and_log_law_are_self_consistent() {
        let c = WallConstants::default();
        let yl = c.y_plus_lam();
        // intersection of u+ = y+ and u+ = ln(E y+)/kappa (11.2 for kappa 0.4187, E 9.793; 11.5 for 0.41, 9.8)
        assert!((yl - (c.e * yl).ln() / c.kappa).abs() < 1e-12);
        assert!((11.0..12.0).contains(&yl), "{yl}");
        assert!((c.u_plus(yl) - yl).abs() < 1e-9);
        // continuity of u+ at the intersection; log branch above
        assert!((c.u_plus(100.0) - ((c.e * 100.0).ln() / c.kappa)).abs() < 1e-12);
        assert!((c.b() - 5.5).abs() < 0.1, "B = {}", c.b());
    }

    #[test]
    fn friction_velocity_inverts_the_log_law() {
        let c = WallConstants::default();
        let nu = 1.5e-5;
        for &(ut, y) in &[(0.5, 0.01), (1.0, 0.002), (0.05, 0.0008)] {
            let yp: f64 = y * ut / nu;
            let u = ut * c.u_plus(yp);
            let got = c.u_tau_from_velocity(nu, u, y);
            assert!((got - ut).abs() < 1e-9 * ut, "{got} vs {ut} (y+ {yp})");
            // wall eddy viscosity reproduces the shear: (nu + nu_t) u / y = u_tau^2
            let nutw = c.nut_wall_from_velocity(nu, u, y);
            assert!(((nu + nutw) * u / y - ut * ut).abs() < 1e-9 * ut * ut);
        }
        // viscous sublayer: nu_t,w = 0 and tau = nu u / y
        let (nu, y, u) = (1e-3, 1e-3, 0.002);
        assert_eq!(c.nut_wall_from_velocity(nu, u, y), 0.0);
        assert_eq!(c.nut_wall_from_k(nu, 1e-12, y), 0.0);
        // k-based: y* = cmu^(1/4) sqrt(k) y / nu = 100 -> nut_w = nu (100 kappa / ln(100 E) - 1)
        let k = (100.0 * nu / (c.cmu.powf(0.25) * y)).powi(2);
        let want = nu * (100.0 * c.kappa / (100.0 * c.e).ln() - 1.0);
        assert!((c.nut_wall_from_k(nu, k, y) - want).abs() < 1e-12);
    }

    #[test]
    fn spalding_law_recovers_both_limits() {
        let sp = SpaldingLaw::default();
        // viscous limit u+ = y+ (1 percent at y+ = 1)
        assert!((sp.y_plus(1.0) - 1.0).abs() < 1e-3);
        assert!((sp.dy_du(1.0) - 1.0).abs() < 1e-3);
        // log layer: u+ = ln(E y+)/kappa within 2 percent at y+ = 100..1000
        for &yp in &[100.0, 300.0, 1000.0] {
            let (mut lo, mut hi) = (1.0, 40.0);
            for _ in 0..100 {
                let mid = 0.5 * (lo + hi);
                if sp.y_plus(mid) < yp {
                    lo = mid;
                } else {
                    hi = mid;
                }
            }
            let log = (sp.e * yp).ln() / sp.kappa;
            assert!((lo / log - 1.0).abs() < 0.02, "y+ {yp}: {lo} vs {log}");
        }
        // inversion for u_tau, including the viscous regime
        let nu = 1.5e-5;
        for &(ut, y) in &[(0.5, 0.01), (1.0, 0.002), (0.05, 0.0008), (0.3, 3e-5)] {
            let yp: f64 = y * ut / nu;
            let up = {
                let (mut lo, mut hi) = (0.0, 60.0);
                for _ in 0..200 {
                    let mid = 0.5 * (lo + hi);
                    if sp.y_plus(mid) < yp {
                        lo = mid;
                    } else {
                        hi = mid;
                    }
                }
                lo
            };
            let got = sp.u_tau(nu, ut * up, y);
            assert!((got / ut - 1.0).abs() < 1e-9, "{got} vs {ut} (y+ {yp})");
        }
        assert_eq!(sp.u_tau(nu, 0.0, 0.01), 0.0);
    }

    /// ADR 0015 C4: velocity-shift law of the equivalent sand grain.
    #[test]
    fn roughness_shift_is_continuous_monotone_and_fully_rough_is_nikuradse() {
        let c = WallConstants::default();
        let r = Roughness::new(1.0, c.kappa, c.e);
        // continuity at 2.25 and 90
        assert!((r.delta_b(2.25 + 1e-12, c.kappa) - r.delta_b(2.25, c.kappa)).abs() < 1e-9);
        let (lo, hi) = (r.delta_b(90.0 - 1e-9, c.kappa), r.delta_b(90.0, c.kappa));
        assert!((lo - hi).abs() < 1e-8, "{lo} {hi}");
        // non-decreasing
        let mut prev = 0.0;
        for i in 0..4000 {
            let ks = 0.01 * 1.003f64.powi(i);
            let d = r.delta_b(ks, c.kappa);
            assert!(d >= prev - 1e-12, "k_s+ {ks}: {d} < {prev}");
            prev = d;
        }
        // fully rough: u+ = ln(E_eff y+)/kappa equals ln(y/k_s)/kappa + 8.5 within 0.05 at k_s+ = 1000
        let (ks_plus, y_over_ks) = (1000.0, 30.0);
        let u_plus = (r.e_eff(ks_plus, c.kappa, c.e) * (y_over_ks * ks_plus)).ln() / c.kappa;
        let nik = y_over_ks.ln() / c.kappa + 8.5;
        assert!((u_plus - nik).abs() < 0.05, "{u_plus} vs {nik}");
        // smooth limit: rough friction velocity equals the smooth one for k_s+ << 2.25
        let sp = SpaldingLaw::default();
        let nu = 1.5e-5;
        let r_small = Roughness::new(1e-9, c.kappa, c.e);
        let (u, y) = (10.0, 0.01);
        assert!((sp.u_tau_rough(nu, u, y, &r_small) / sp.u_tau(nu, u, y) - 1.0).abs() < 1e-9);
        // rough wall gives a larger friction velocity at the same velocity
        let r_big = Roughness::new(2e-3, c.kappa, c.e);
        assert!(sp.u_tau_rough(nu, u, y, &r_big) > 1.2 * sp.u_tau(nu, u, y));
    }

    /// ADR 0015 C4: scalable wall function and Kader blend limits.
    #[test]
    fn scalable_and_kader_limits() {
        let c = WallConstants::default();
        let nu = 1e-3;
        let y = 1e-2;
        let k_for = |yst: f64| (yst * nu / (c.cmu.powf(0.25) * y)).powi(2);
        // identical to the standard wall function where y* >= y*_lam
        for &ys in &[12.0, 30.0, 100.0, 1000.0] {
            let k = k_for(ys);
            let std_eff = nu + c.nut_wall_from_k(nu, k, y);
            let sc = c.nu_eff_wall_scalable(nu, k, y, &Roughness::SMOOTH);
            assert!((sc / std_eff - 1.0).abs() < 1e-14, "y* {ys}: {sc} {std_eff}");
        }
        // below y*_lam the standard wall function gives nu (viscous), the scalable one a smaller viscosity
        let k = k_for(3.0);
        let sc = c.nu_eff_wall_scalable(nu, k, y, &Roughness::SMOOTH);
        assert!(sc < nu && sc > 0.0, "{sc}");
        // Kader: viscous and log limits
        let kd = KaderLaw::default();
        for &yp in &[0.1, 0.5, 1.0] {
            assert!((kd.u_plus(yp) / yp - 1.0).abs() < 0.01, "y+ {yp}: {}", kd.u_plus(yp));
        }
        for &yp in &[50.0, 100.0, 1000.0] {
            let log = (kd.e * yp).ln() / kd.kappa;
            assert!((kd.u_plus(yp) / log - 1.0).abs() < 0.01, "y+ {yp}");
        }
        // inversion
        let nu = 1.5e-5;
        for &(ut, y) in &[(0.5, 0.01), (1.0, 0.002), (0.05, 0.0008), (0.3, 3e-5)] {
            let u = ut * kd.u_plus(ut * y / nu);
            let got = kd.u_tau(nu, u, y);
            assert!((got / ut - 1.0).abs() < 1e-9, "{got} vs {ut}");
        }
    }

    #[test]
    fn triangle_distance_covers_face_edge_and_vertex_regions() {
        let (a, b, c) = ([0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]);
        assert!((point_triangle_distance([0.2, 0.2, 0.5], a, b, c) - 0.5).abs() < 1e-14); // face
        assert!((point_triangle_distance([0.5, -1.0, 0.0], a, b, c) - 1.0).abs() < 1e-14); // edge ab
        assert!((point_triangle_distance([-1.0, -1.0, 0.0], a, b, c) - 2f64.sqrt()).abs() < 1e-14); // vertex a
        assert!((point_triangle_distance([1.0, 1.0, 0.0], a, b, c) - (0.5f64).sqrt()).abs() < 1e-14); // edge bc
        assert!(point_triangle_distance([0.25, 0.25, 0.0], a, b, c) < 1e-14);
    }
}
