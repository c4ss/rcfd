//! ADR 1306 B1 (F-1111, ADR 1266 question 1): the condition `mx_alg` of the feature `mixing_plane` fires exactly where
//! `mixing_run::check` refuses the algorithm, on the 36 cases of ADR 1238. No mesh is built.

use rcfd_api::case::Case;
use rcfd_api::features::FeatureRegistry;
use rcfd_core::settings::SettingsTree;
use serde_json::json;
use std::path::PathBuf;

#[test]
fn b1_mx_alg_fires_exactly_where_the_check_refuses() {
    let builtin = FeatureRegistry::builtin();
    let mut f = builtin.feature("mixing_plane").expect("mixing_plane").clone();
    f.conflicts.clear();
    // an entry of the feature itself takes no id; those of the lists have one
    f.requires.retain(|c| c.id.is_none());
    assert_eq!(f.requires.len(), 1, "B1: mx_alg is not in the registry");
    let reg = FeatureRegistry {
        features: vec![f],
        not_features: Vec::new(),
    };
    let (mut agree, mut fired, mut total) = (0, 0, 0);
    for key in [None, Some(false), Some(true)] {
        for algorithm in ["simple", "simplec", "coupled", "piso", "pimple", "compressible"] {
            for advance in ["iterative", "fractional_step"] {
                let mut plane = json!({"enabled": true});
                if let Some(k) = key {
                    plane["transient_coupled"] = json!(k);
                }
                let seed = json!({"solver": {"algorithm": algorithm, "time_advance": advance}, "mixing_plane": plane});
                let case = Case {
                    tree: SettingsTree::from_json(rcfd_api::schema::case_schema(), &seed).unwrap(),
                    base_dir: PathBuf::from("."),
                    sandbox: None,
                };
                let fires = !reg.violations(&case.tree.to_json(), None).is_empty();
                let refuses = rcfd_api::mixing_run::check(&case).iter().any(|d| {
                    d.path == "mixing_plane.enabled" && d.message.contains("steady simple and simplec algorithms")
                });
                total += 1;
                fired += usize::from(fires);
                agree += usize::from(fires == refuses);
                if fires != refuses {
                    println!("B1 {algorithm} {advance} {key:?}: registry {fires}, check {refuses} DIFFER");
                }
            }
        }
    }
    println!("B1: {agree} of {total} agree (limit 36 of 36), fires in {fired} (limit 18)");
    assert!(agree == 36 && total == 36 && fired == 18, "B1");
}
