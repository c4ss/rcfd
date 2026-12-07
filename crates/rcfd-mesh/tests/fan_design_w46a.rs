//! Wave 46A (ADR 0118): computer-fan parameter schema, constraint checker and manufacturing perturbations.

use rcfd_mesh::fan_cgrid::*;
use rcfd_mesh::fan_design::*;
use rcfd_mesh::fan_mesh::*;

// ---------------------------------------------------------------------------------------------------------------------
// Registered checks of ADR 0118.

fn find<'a>(v: &'a [Violation], code: Code, path: &str) -> Option<&'a Violation> {
    v.iter().find(|x| x.code == code && x.path == path)
}

/// NC1: the bounds-only checker (every scalar inside its `PARAMS` range).
fn in_bounds(f: &ComputerFan) -> bool {
    f.scalars().iter().all(|(_, key, x)| {
        let s = param_spec(key).unwrap();
        *x >= s.min && *x <= s.max
    })
}

/// Specimen of S3 / I4: blade-3 deviations only, plus a common stagger.
fn specimen_s3() -> ComputerFan {
    let mut d = Deviation {
        stagger_common_deg: 0.7,
        blades: vec![BladeDeviation::default(); 7],
        ..Deviation::default()
    };
    d.blades[3] = BladeDeviation {
        stagger_deg: -0.4,
        chord_rel: 0.03,
        thickness_rel: -0.05,
        mass_rel: 0.0,
        roughness_ks: 0.0,
    };
    ComputerFan {
        deviation: Some(d),
        ..ComputerFan::default()
    }
}

#[test]
fn s3_realisation_of_deviations() {
    let f0 = ComputerFan::default();
    let zero = ComputerFan {
        deviation: Some(Deviation {
            blades: vec![BladeDeviation::default(); 7],
            ..Deviation::default()
        }),
        ..f0.clone()
    };
    let nominal = f0.axial_fan(0, 0.03, 0.04);
    for k in 0..7 {
        assert_eq!(zero.axial_fan(k, 0.03, 0.04), nominal);
    }
    let mut s = specimen_s3();
    s.deviation.as_mut().unwrap().tip_gap_delta = -1.3e-4;
    let b = s.axial_fan(3, 0.03, 0.04);
    for (sn, sb) in nominal.stations.iter().zip(&b.stations) {
        assert!((sb.chord - sn.chord * 1.03).abs() <= 1e-15 * sn.chord);
        let (tn, tb) = (sn.chord * sn.thickness, sb.chord * sb.thickness);
        assert!((tb - tn * 0.95).abs() <= 1e-14 * tn, "{tb} {tn}");
        assert!((sb.stagger - (sn.stagger + 0.3f64.to_radians())).abs() <= 1e-15);
    }
    assert_eq!(b.tip_clearance, 0.001 + -1.3e-4);
}

fn smoke_specs() -> (SectorSpec, CGridSpec) {
    (
        SectorSpec {
            n_up: 8,
            n_chord: 16,
            n_down: 8,
            n_side: 10,
            n_mid: 2,
            n_span: 10,
            n_gap: 7,
            n_bl: 2,
            growth: 1.2,
            first_cell: FirstCell::Height(5e-5),
            trunc_le: 0.02,
            trunc_te: 0.01,
            include_blade: true,
        },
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
        },
    )
}

#[test]
fn s4_realised_default_meshes() {
    let af = ComputerFan::default().axial_fan(0, 0.03, 0.04);
    let (ss, cs) = smoke_specs();
    let h = build_sector_mesh(&af, &ss).expect("h_slit builds");
    println!("S4 h_slit: {} cells, {:?}", h.mesh.n_cells(), h.quality());
    let c = build_cgrid_mesh(
        &af,
        &cs,
        &CGridOptions {
            construction: Construction::CamberSeamH,
            ..CGridOptions::default()
        },
    )
    .expect("camber_seam_h builds");
    println!("S4 c_grid camber_seam_h: {} cells, {:?}", c.mesh.n_cells(), c.quality());
    match build_cgrid_mesh(&af, &cs, &CGridOptions::default()) {
        Ok(m) => println!("S4 c_grid pursuit (reported): {} cells", m.mesh.n_cells()),
        Err(e) => println!("S4 c_grid pursuit (reported): rejected {e:?}"),
    }
    assert!(h.mesh.n_cells() > 0 && c.mesh.n_cells() > 0);
}

#[test]
fn c1_default_fan_is_accepted() {
    let v = ComputerFan::default().check(&Limits::default());
    assert!(v.is_empty(), "{v:?}");
}

struct Bad {
    name: &'static str,
    fan: ComputerFan,
    lim: Limits,
    code: Code,
    path: &'static str,
    radius: Option<f64>,
}

fn bad_variants() -> Vec<Bad> {
    let f0 = ComputerFan::default();
    let l0 = Limits::default();
    let no_mould = Limits {
        axial_mould: false,
        ..l0
    };
    let edit = |g: &dyn Fn(&mut ComputerFan)| {
        let mut f = f0.clone();
        g(&mut f);
        f
    };
    let b = |name, fan, lim, code, path, radius| Bad {
        name,
        fan,
        lim,
        code,
        path,
        radius,
    };
    let rh = Some(f0.r_hub);
    vec![
        b(
            "thin tip",
            edit(&|f| f.stations[2].thickness = 0.015),
            l0,
            Code::MinThickness,
            "stations[2].thickness",
            None,
        ),
        b(
            "small gap",
            edit(&|f| f.tip_gap = 2e-4),
            l0,
            Code::TipGap,
            "tip_gap",
            None,
        ),
        b(
            "large gap",
            edit(&|f| {
                f.tip_gap = 3.5e-3;
                f.frame.side = 0.13
            }),
            l0,
            Code::TipGap,
            "tip_gap",
            None,
        ),
        b(
            "eccentric rub",
            edit(&|f| {
                f.deviation = Some(Deviation {
                    eccentricity: 1.2e-3,
                    ..Deviation::default()
                })
            }),
            l0,
            Code::TipRub,
            "deviation.eccentricity",
            None,
        ),
        b(
            "hub ratio",
            edit(&|f| f.r_hub = 0.042),
            l0,
            Code::HubTipRatio,
            "r_hub",
            None,
        ),
        b(
            "low tip solidity",
            edit(&|f| {
                f.stations[2].chord = 0.012;
                f.stations[2].thickness = 0.1
            }),
            l0,
            Code::Solidity,
            "stations[2].chord",
            None,
        ),
        b(
            "axial overlap",
            edit(&|f| {
                f.stations[0].chord = 0.026;
                f.stations[0].stagger_deg = 50.0
            }),
            l0,
            Code::AxialOverlap,
            "stations[0].chord",
            rh,
        ),
        b(
            "collision",
            edit(&|f| {
                f.n_blades = 11;
                f.stations[0].chord = 0.022;
                f.stations[0].stagger_deg = 60.0;
                f.stations[0].thickness = 0.35
            }),
            no_mould,
            Code::Collision,
            "stations[0].chord",
            None,
        ),
        b(
            "passage gap",
            edit(&|f| {
                f.n_blades = 11;
                f.stations[0].chord = 0.022;
                f.stations[0].stagger_deg = 60.0;
                f.stations[0].thickness = 0.30
            }),
            no_mould,
            Code::PassageGap,
            "stations[0].chord",
            None,
        ),
        b(
            "draft",
            edit(&|f| {
                f.stations[0].stagger_deg = 12.0;
                f.frame.depth = 0.03;
                f.hub.length = 0.028
            }),
            l0,
            Code::Draft,
            "stations[0].stagger_deg",
            rh,
        ),
        b(
            "undercut",
            edit(&|f| {
                f.stations[0].stagger_deg = 0.0;
                f.stations[0].camber = 0.12
            }),
            l0,
            Code::Undercut,
            "stations[0].stagger_deg",
            rh,
        ),
        b(
            "thin blade 3",
            edit(&|f| {
                let mut d = Deviation {
                    blades: vec![BladeDeviation::default(); 7],
                    ..Deviation::default()
                };
                d.blades[3].thickness_rel = -0.45;
                f.deviation = Some(d)
            }),
            l0,
            Code::MinThickness,
            "stations[0].thickness",
            rh,
        ),
        b(
            "frame wall",
            edit(&|f| f.frame.side = 0.119),
            l0,
            Code::FrameWall,
            "frame.side",
            None,
        ),
        b(
            "axial fit",
            edit(&|f| f.z_le_root = 0.006),
            l0,
            Code::AxialFit,
            "stations[0].sweep",
            None,
        ),
        b(
            "root off hub",
            edit(&|f| {
                f.hub.z_start = 0.004;
                f.hub.length = 0.02
            }),
            l0,
            Code::RootOffHub,
            "z_le_root",
            rh,
        ),
    ]
}

#[test]
fn c2_c3_constructed_violations_are_located() {
    for b in bad_variants() {
        assert!(in_bounds(&b.fan), "NC1: {} must be in bounds", b.name);
        let v = b.fan.check(&b.lim);
        assert!(v.iter().all(|x| x.code != Code::OutOfBounds), "{}: {v:?}", b.name);
        let hit =
            find(&v, b.code, b.path).unwrap_or_else(|| panic!("{}: no {:?} at {}: {v:?}", b.name, b.code, b.path));
        if let Some(r) = b.radius {
            assert_eq!(hit.radius, Some(r), "{}", b.name);
        }
        if b.name == "thin blade 3" {
            assert!(v.iter().all(|x| x.blade == Some(3)), "{v:?}");
        }
        println!(
            "C2 {}: {:?} {} value {:.4e} limit {:.4e} ({} violations)",
            b.name,
            hit.code,
            hit.path,
            hit.value,
            hit.limit,
            v.len()
        );
        if matches!(b.code, Code::AxialOverlap | Code::Draft | Code::Undercut) {
            let off = b.fan.check(&Limits {
                axial_mould: false,
                ..b.lim
            });
            assert!(off.iter().all(|x| x.code != b.code), "C3 {}: {off:?}", b.name);
        }
    }
}

#[test]
fn c4_structural_violations_are_located() {
    let f0 = ComputerFan::default();
    let l0 = Limits::default();
    let mut f = f0.clone();
    f.n_blades = 30;
    let v = f.check(&l0);
    let x = find(&v, Code::OutOfBounds, "n_blades").expect("n_blades");
    assert_eq!((x.value, x.limit), (30.0, 15.0));
    let mut f = f0.clone();
    f.deviation = Some(Deviation {
        blades: vec![BladeDeviation::default(); 3],
        ..Deviation::default()
    });
    assert!(find(&f.check(&l0), Code::Invalid, "deviation.blades").is_some());
    let mut f = f0.clone();
    f.stations[1].span = 0.0;
    assert!(
        find(&f.check(&l0), Code::Invalid, "stations[1].span").is_some(),
        "{:?}",
        f.check(&l0)
    );
    let mut f = f0.clone();
    f.deviation = Some(Deviation {
        tip_gap_delta: -1.1e-3,
        ..Deviation::default()
    });
    let v = f.check(&l0);
    assert!(find(&v, Code::Invalid, "tip_gap").is_some(), "{v:?}");
    assert!(
        v.iter().all(|x| matches!(x.code, Code::Invalid | Code::OutOfBounds)),
        "{v:?}"
    );
}

#[test]
fn c5_violations_serialise() {
    let mut f = ComputerFan::default();
    f.stations[2].thickness = 0.015;
    let v = f.check(&Limits::default());
    let js = serde_json::to_string(&v[0]).unwrap();
    assert!(js.contains("\"code\":\"min_thickness\""), "{js}");
    let back: Violation = serde_json::from_str(&js).unwrap();
    assert_eq!(back, v[0]);
}
