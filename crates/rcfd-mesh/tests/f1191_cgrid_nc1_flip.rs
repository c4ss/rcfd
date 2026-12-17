//! F-1191 (ADR 1143, C-f726): the refusal of NC1 of F-726 (`f726_cgrid_staggered.rs`, ADR 0692) printed on any platform,
//! and the same call under four perturbations of one unit in the last place each (`front_gap` and the first station's
//! stagger, up and down). It prints and asserts only that each call refuses or builds; the existing test is not edited.

use rcfd_mesh::fan::*;
use rcfd_mesh::fan_cgrid::*;
use rcfd_mesh::fan_design::*;
use rcfd_mesh::fan_mesh::*;

/// The CGridSpec of the s4 smoke specs of `fan_design_w46a.rs` (ADR 0118), as `f726_cgrid_staggered.rs` copies them.
fn smoke_spec() -> CGridSpec {
    CGridSpec {
        n_up: 8,
        n_chord: 24,
        n_down: 8,
        n_side: 10,
        n_nose: 6,
        n_core: 2,
        n_span: 10,
        n_gap: 7,
        n_bl: 2,
        growth: 1.2,
        first_cell: FirstCell::Height(5e-5),
        front_gap: 0.3,
        include_blade: true,
    }
}

fn reference() -> AxialFan {
    ComputerFan::rom_reference().axial_fan(0, 0.03, 0.04)
}

/// The outcome of construction H on a fan and spec: the refusal text, or the cell count.
fn outcome(fan: &AxialFan, spec: &CGridSpec) -> String {
    match build_cgrid_mesh_with(fan, spec, &CGridOptions::camber_seam_h_construction()) {
        Ok(m) => format!("builds, {} cells", m.mesh.n_cells()),
        Err(e) => e
            .iter()
            .map(|x| format!("{}: {}", x.path, x.message))
            .collect::<Vec<_>>()
            .join("; "),
    }
}

#[test]
fn nc1_and_four_last_place_perturbations_printed() {
    let base = outcome(&reference(), &smoke_spec());
    println!("C-f726 unperturbed: {base}");
    let mut rows = Vec::new();
    for (tag, up) in [("front_gap next_up", true), ("front_gap next_down", false)] {
        let mut s = smoke_spec();
        s.front_gap = if up {
            s.front_gap.next_up()
        } else {
            s.front_gap.next_down()
        };
        rows.push((
            format!("{tag} ({:e}, bits {:#018x})", s.front_gap, s.front_gap.to_bits()),
            outcome(&reference(), &s),
        ));
    }
    for (tag, up) in [
        ("stations[0].stagger next_up", true),
        ("stations[0].stagger next_down", false),
    ] {
        let mut f = reference();
        let a = f.stations[0].stagger;
        f.stations[0].stagger = if up { a.next_up() } else { a.next_down() };
        rows.push((
            format!(
                "{tag} ({:e} from {a:e}, bits {:#018x})",
                f.stations[0].stagger,
                f.stations[0].stagger.to_bits()
            ),
            outcome(&f, &smoke_spec()),
        ));
    }
    let mut flips = 0;
    for (tag, o) in &rows {
        let flip = *o != base;
        flips += flip as usize;
        println!("C-f726 {tag}: {o} ({})", if flip { "FLIPS" } else { "same" });
    }
    println!("C-f726 flips {flips} of 4");
    assert!(!base.is_empty() && rows.iter().all(|(_, o)| !o.is_empty()));
}
