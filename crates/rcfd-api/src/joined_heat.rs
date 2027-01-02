//! A steady run on joined (periodic) ends whose heat does not add up says so at its end (F-1850, ADR 1906). Its residuals do not
//! show it: they measure the change of one iteration, and the heat leaves such a piece over many.

use crate::held_back::TimeNotice;
use rcfd_fv::energy::JoinedHeat;
use serde_json::json;

/// Said above this part of the heat put in or taken out (D2).
const LIMIT: f64 = 0.01;

/// What is above the limit in `heat`, which `rho_cp` makes watts.
pub(crate) fn notice(heat: &JoinedHeat, rho_cp: f64, iteration: usize) -> Option<TimeNotice> {
    let most = heat.heat_in.max(heat.heat_out);
    let (unsettled, by_flow) = (heat.unsettled / most, heat.by_flow / most);
    let over = |x: f64| x.is_nan() || x.abs() > LIMIT;
    if !over(unsettled) && !over(by_flow) {
        return None;
    }
    let (heat_in, heat_out) = (heat.heat_in * rho_cp, heat.heat_out * rho_cp);
    let mut message = format!(
        "the heat of this run on joined (periodic) ends does not add up: {heat_in:.4e} W go in by walls and sources, {heat_out:.4e} W go out"
    );
    if over(unsettled) {
        message += &format!(
            "; {:.2} percent are still on their way, which the residual res_T does not show: more iterations, a longer piece or \
             energy.relax nearer to 1 bring it down",
            100.0 * unsettled.abs()
        );
    }
    if over(by_flow) {
        message += &format!(
            "; {:.2} percent are lost or won because the two ends carry flows that differ by {:.1e} of the flow: more iterations do \
             not change that",
            100.0 * by_flow.abs(),
            heat.flow_gap.abs()
        );
    }
    Some(TimeNotice {
        key: "joined_heat",
        first_step: iteration,
        fields: json!({
            "heat_in": heat_in, "heat_out": heat_out, "unsettled": unsettled, "by_flow": by_flow, "flow_gap": heat.flow_gap,
            "message": message,
        }),
        message,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// ADR 1906, W3: the limit of each part, and which one is named.
    #[test]
    fn w3_one_percent() {
        let said = |unsettled: f64, by_flow: f64| {
            let heat = JoinedHeat {
                heat_in: 2.0,
                heat_out: 1.9,
                unsettled: 2.0 * unsettled,
                by_flow: 2.0 * by_flow,
                flow_gap: 1e-5,
            };
            notice(&heat, 1000.0, 7).map(|n| n.message)
        };
        for quiet in [(0.009, 0.0), (-0.009, 0.0), (0.0, 0.009), (0.0, -0.009), (0.009, 0.009)] {
            assert_eq!(said(quiet.0, quiet.1), None);
        }
        let (lag, flow) = ("still on their way", "flows that differ");
        for x in [0.011, -0.011, f64::NAN] {
            let m = said(x, 0.0).unwrap();
            assert!(m.contains(lag) && !m.contains(flow), "{m}");
            let m = said(0.0, x).unwrap();
            assert!(m.contains(flow) && !m.contains(lag), "{m}");
        }
        let m = said(0.45, 0.02).unwrap();
        for part in [
            "2.0000e3 W go in",
            "1.9000e3 W go out",
            "45.00 percent",
            "2.00 percent",
            lag,
            flow,
        ] {
            assert!(m.contains(part), "'{part}' is not in: {m}");
        }
    }
}
