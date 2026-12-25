//! The case table `[solver.consistent_correctors]` (F-366, ADR 1404): the flags of [`ConsistentCorrectors`] and, at the flag of
//! each, the combinations they are refused with ([`ConsistentCorrectors::conflicts`], ADR 0258 V2).

use crate::case::{Case, Diagnostic};
use crate::sim::get_b;
use rcfd_fv::pimple::{ConsistentContext, ConsistentCorrectors, ConsistentRefusal};

const TABLE: &str = "solver.consistent_correctors";

/// The flags of a case, `None` when the correctors are off.
pub(crate) fn flags(case: &Case) -> Option<ConsistentCorrectors> {
    let on = |key: &str| get_b(case, &format!("{TABLE}.{key}"));
    on("enabled").then(|| ConsistentCorrectors {
        enabled: true,
        periodic: on("periodic"),
        body_force: on("body_force"),
        non_orthogonal: on("non_orthogonal"),
        component_diagonal: on("component_diagonal"),
        face_jump: on("face_jump"),
    })
}

/// What `flags` cannot be used with. `ctx` is `None` when the flow is not solved by the incompressible transient solver.
pub(crate) fn refusals(flags: &ConsistentCorrectors, ctx: Option<&ConsistentContext>) -> Vec<Diagnostic> {
    let diag = |flag: &str, message: String| Diagnostic {
        path: format!("{TABLE}.{flag}"),
        line: None,
        message,
    };
    let Some(ctx) = ctx else {
        return vec![diag("enabled", "true needs the incompressible transient solver: solver.algorithm = \"piso\" or \"pimple\" with constant density, not VOF or compressible".into())];
    };
    let mut found = flags.conflicts(ctx);
    // ADR 1386 D7: `Simulation::new` sets the library's two opt-ins for these
    use ConsistentRefusal::{ComponentDiagonalMovingMesh, ComponentDiagonalPeriodic};
    found.retain(|r| !matches!(r, ComponentDiagonalPeriodic | ComponentDiagonalMovingMesh));
    let mut out: Vec<Diagnostic> = found.iter().map(|r| diag(r.flag(), message(*r))).collect();
    // ADR 1404 D4: a reader who looks at `enabled` finds the key that stops it
    let mut others: Vec<&str> = found.iter().map(|r| r.flag()).filter(|f| *f != "enabled").collect();
    others.dedup();
    if !others.is_empty() {
        out.push(diag(
            "enabled",
            format!(
                "true is not available with this case: see {}",
                others
                    .iter()
                    .map(|f| format!("{TABLE}.{f}"))
                    .collect::<Vec<_>>()
                    .join(", ")
            ),
        ));
    }
    out
}

/// The refusal in the words of the case file.
fn message(r: ConsistentRefusal) -> String {
    use ConsistentRefusal as R;
    const PERIODIC: &str = "periodic patches (ADR 0360)";
    const MOVING: &str = "dynamic_mesh or mesh.sliding (ADR 0258)";
    let missing = |with: &str| {
        format!("false: the consistent correctors are not available with {with} unless this key is true (ADR 0258)")
    };
    let both = |with: &str, and: &str| {
        format!("true: the consistent correctors with {with} are not available together with {and}")
    };
    const NON_ORTH: &str = "solver.non_orthogonal_correctors > 0";
    const DIAGONAL: &str = "solver.component_diagonal = \"corrected\"";
    const JUMP: &str = "lumped components ([components], their pressure jumps)";
    match r {
        R::FractionalStep => {
            "true is not available with solver.time_advance = \"fractional_step\", which has no pressure correctors (ADR 0214)"
                .into()
        }
        R::NonOrthogonal => missing(NON_ORTH),
        R::NonOrthogonalGradientOptions => both(NON_ORTH, "solver.gradient_equations.pressure = true (ADR 0258)"),
        R::NonOrthogonalPeriodic => both(NON_ORTH, PERIODIC),
        R::NonOrthogonalMovingMesh => both(NON_ORTH, MOVING),
        R::ComponentDiagonal => missing(DIAGONAL),
        R::ComponentDiagonalPeriodic => both(DIAGONAL, PERIODIC),
        R::ComponentDiagonalMovingMesh => both(DIAGONAL, MOVING),
        R::BodyForce => missing("a body force (buoyancy, a momentum UDF, sources other than porous, two-way particles)"),
        R::FaceJump => missing(JUMP),
        R::FaceJumpPeriodic => both(JUMP, PERIODIC),
        R::FaceJumpMovingMesh => both(JUMP, MOVING),
        R::PeriodicFaces => missing("periodic patches"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// ADR 1404 R: every refusal is reported at its flag, with a pointer at `enabled`.
    #[test]
    fn every_refusal_is_at_its_flag() {
        let (on, all) = (
            ConsistentCorrectors {
                enabled: true,
                ..Default::default()
            },
            ConsistentCorrectors::all(),
        );
        let mut seen = Vec::new();
        for (non_orth, diagonal, jump) in [(1, false, false), (0, true, false), (0, false, true), (0, false, false)] {
            for bits in 0..16u32 {
                let bit = |i: u32| bits & (1 << i) != 0;
                let ctx = ConsistentContext {
                    fractional: bit(0),
                    non_orth_correctors: non_orth,
                    gradient_pressure: bit(1),
                    component_diagonal: diagonal,
                    body_force: bit(2),
                    face_jump: jump,
                    periodic_faces: bit(3),
                    moving_mesh: bit(1),
                };
                for flags in [on, all] {
                    let (mut found, out) = (flags.conflicts(&ctx), refusals(&flags, Some(&ctx)));
                    // ADR 1386 D7: a case may have these two
                    found.retain(|r| {
                        !matches!(r.flag(), "component_diagonal") || *r == ConsistentRefusal::ComponentDiagonal
                    });
                    let pointer = usize::from(found.iter().any(|r| r.flag() != "enabled"));
                    assert_eq!(out.len(), found.len() + pointer);
                    for (r, d) in found.iter().zip(&out) {
                        assert_eq!(d.path, format!("{TABLE}.{}", r.flag()));
                        if !seen.contains(r) {
                            seen.push(*r);
                        }
                    }
                }
            }
        }
        assert_eq!(seen.len() + 2, ConsistentRefusal::ALL.len());
    }
}
