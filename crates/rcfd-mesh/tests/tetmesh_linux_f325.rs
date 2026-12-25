//! ADR 1458 (F-325): L1, the 111 fold-free inputs of the F-306 sweep (N1 of ADR 0228) against the record of the
//! platform the test runs on: on x86_64 Linux the record below, made by the rule of ADR 0137; on Windows the record of
//! `tetmesh_fold_f306.rs`, read from the text of that file, which shows that the inputs and options here are the same. Any other
//! platform fails after printing its lines. Inputs, options (`limit_face_angle` off) and helpers are copied from that file.

use rcfd_core::vec3::{cross, dot, sub};
use rcfd_mesh::predicates::orient3d;
use rcfd_mesh::surface::{box_surface, cube, cylinder, diagnose, icosphere, torus, DiagOptions, TriSurface};
use rcfd_mesh::tetmesh::{tetrahedralize, TetMesh, TetOptions};
use std::collections::BTreeMap;
use std::panic::{catch_unwind, AssertUnwindSafe};

/// The x86_64 Linux record: the lines printed by N1 in the registered environment (glibc 2.39), equal at
/// fb62d0c31 and at 28609cfaf.
const LINUX_X86_64: &str = r#"
    ("box [1.0, 0.1, 0.1] [10, 1, 1] size none sweeps 0", 252, 102, 0x4a39c977075663bb),
    ("box [1.0, 0.1, 0.1] [10, 1, 1] size none sweeps 1", 252, 102, 0x0483b3b5e445a41c),
    ("box [1.0, 0.1, 0.1] [10, 1, 1] size none sweeps 2", 252, 102, 0x0483b3b5e445a41c),
    ("box [1.0, 0.1, 0.1] [10, 1, 1] size none sweeps 3", 252, 102, 0x0483b3b5e445a41c),
    ("box [1.0, 0.1, 0.1] [10, 1, 1] size 0.035 sweeps 0", 1055, 249, 0x96d84c78f1a7a492),
    ("box [1.0, 0.1, 0.1] [10, 1, 1] size 0.05 sweeps 0", 342, 117, 0xb00ea04e8b6866a4),
    ("box [1.0, 0.1, 0.1] [10, 1, 1] size 0.05 sweeps 1", 376, 124, 0xcbb07c13d0215c88),
    ("box [1.0, 0.1, 0.1] [10, 1, 1] size 0.05 sweeps 2", 397, 128, 0x25f3fdd940e4a460),
    ("box [1.0, 0.1, 0.1] [10, 1, 1] size 0.05 sweeps 3", 434, 135, 0xa9771b600592fec9),
    ("box [1.0, 0.1, 0.1] [20, 2, 2] size none sweeps 0", 1151, 441, 0x5b88f2064e5c5503),
    ("box [1.0, 0.1, 0.1] [20, 2, 2] size none sweeps 1", 1118, 441, 0xb9aa2b7fd142dfda),
    ("box [1.0, 0.1, 0.1] [20, 2, 2] size none sweeps 2", 1118, 441, 0xc56133d27c1e785f),
    ("box [1.0, 0.1, 0.1] [20, 2, 2] size none sweeps 3", 1118, 441, 0xc56133d27c1e785f),
    ("box [1.0, 0.1, 0.1] [20, 2, 2] size 0.025 sweeps 0", 3095, 733, 0x85ba723997a844b9),
    ("box [1.0, 0.1, 0.1] [20, 2, 2] size 0.025 sweeps 1", 3018, 742, 0x0494c153bd1655cc),
    ("box [1.0, 0.1, 0.1] [20, 2, 2] size 0.025 sweeps 2", 3259, 783, 0xbff0efc36ee3040a),
    ("box [1.0, 0.1, 0.1] [20, 2, 2] size 0.025 sweeps 3", 3381, 805, 0x95bfbecd9b8cdd4b),
    ("box [1.0, 0.1, 0.1] [20, 2, 2] size 0.0333 sweeps 0", 1760, 524, 0xe56509647fc34278),
    ("box [1.0, 0.1, 0.1] [20, 2, 2] size 0.0333 sweeps 1", 1734, 525, 0xc9fb5072aa1081b9),
    ("box [1.0, 0.1, 0.1] [20, 2, 2] size 0.0333 sweeps 2", 1773, 532, 0xe097076571ea9f7b),
    ("box [1.0, 0.1, 0.1] [20, 2, 2] size 0.0333 sweeps 3", 1773, 532, 0x61ea4427de85f890),
    ("box [1.0, 0.1, 0.1] [20, 2, 2] size 0.035 sweeps 0", 1667, 511, 0x3ba4653b0e8a3234),
    ("box [1.0, 0.1, 0.1] [20, 2, 2] size 0.035 sweeps 1", 1643, 511, 0x2ac72d31bac14b25),
    ("box [1.0, 0.1, 0.1] [20, 2, 2] size 0.035 sweeps 2", 1707, 521, 0x58c0cfaff10d0f69),
    ("box [1.0, 0.1, 0.1] [20, 2, 2] size 0.035 sweeps 3", 1711, 522, 0x6431fe29df465167),
    ("box [1.0, 0.1, 0.1] [20, 2, 2] size 0.05 sweeps 0", 1238, 450, 0xf2e180be8cd8b5a7),
    ("box [1.0, 0.1, 0.1] [20, 2, 2] size 0.05 sweeps 1", 1219, 450, 0xee1ec90ab42ad73b),
    ("box [1.0, 0.1, 0.1] [20, 2, 2] size 0.05 sweeps 2", 1219, 450, 0xa2059030a8dc16ec),
    ("box [1.0, 0.1, 0.1] [20, 2, 2] size 0.05 sweeps 3", 1219, 450, 0xcea79a9263b38d6a),
    ("box [1.0, 0.1, 0.1] [30, 3, 3] size none sweeps 0", 2921, 1049, 0xb39539510a77e35b),
    ("box [1.0, 0.1, 0.1] [30, 3, 3] size none sweeps 1", 2864, 1052, 0x197257fa1c629439),
    ("box [1.0, 0.1, 0.1] [30, 3, 3] size none sweeps 2", 2869, 1054, 0x7f67c8070e334dd0),
    ("box [1.0, 0.1, 0.1] [30, 3, 3] size none sweeps 3", 2884, 1056, 0xbe7485ba234b5329),
    ("box [1.0, 0.1, 0.1] [30, 3, 3] size 0.025 sweeps 0", 4377, 1247, 0x940dbc953c1e2ebb),
    ("box [1.0, 0.1, 0.1] [30, 3, 3] size 0.025 sweeps 1", 4278, 1251, 0x1cfc7bbc9177dbea),
    ("box [1.0, 0.1, 0.1] [30, 3, 3] size 0.025 sweeps 2", 4384, 1268, 0x30e6b98cfed2e675),
    ("box [1.0, 0.1, 0.1] [30, 3, 3] size 0.025 sweeps 3", 4446, 1278, 0xb4e8a9f22c858afc),
    ("box [1.0, 0.1, 0.1] [30, 3, 3] size 0.0333 sweeps 0", 3266, 1084, 0xf97afee4108f4c64),
    ("box [1.0, 0.1, 0.1] [30, 3, 3] size 0.0333 sweeps 1", 3268, 1094, 0x829dab863a8aaa6b),
    ("box [1.0, 0.1, 0.1] [30, 3, 3] size 0.0333 sweeps 2", 3448, 1118, 0xdec1fc1547d9fdb6),
    ("box [1.0, 0.1, 0.1] [30, 3, 3] size 0.0333 sweeps 3", 3474, 1124, 0x182e217dd336d68f),
    ("box [1.0, 0.1, 0.1] [30, 3, 3] size 0.035 sweeps 0", 3127, 1070, 0xf57179c4e6c0d497),
    ("box [1.0, 0.1, 0.1] [30, 3, 3] size 0.035 sweeps 1", 3172, 1085, 0x4473d1837e1ef106),
    ("box [1.0, 0.1, 0.1] [30, 3, 3] size 0.035 sweeps 2", 3283, 1099, 0xc1a8b9da85f30839),
    ("box [1.0, 0.1, 0.1] [30, 3, 3] size 0.035 sweeps 3", 3304, 1103, 0x553d9b9cea87cde0),
    ("box [1.0, 0.1, 0.1] [30, 3, 3] size 0.05 sweeps 0", 2944, 1051, 0xeaba9bf9b5ac87b5),
    ("box [1.0, 0.1, 0.1] [30, 3, 3] size 0.05 sweeps 1", 2869, 1052, 0x033aad8465d9289a),
    ("box [1.0, 0.1, 0.1] [30, 3, 3] size 0.05 sweeps 2", 2878, 1054, 0x5402184f6d2f42bc),
    ("box [1.0, 0.1, 0.1] [30, 3, 3] size 0.05 sweeps 3", 2886, 1055, 0x761f98d370469e4d),
    ("box [1.0, 0.1, 0.1] [40, 4, 4] size none sweeps 0", 6399, 2139, 0x593577a88adbfb1a),
    ("box [1.0, 0.1, 0.1] [40, 4, 4] size none sweeps 1", 6352, 2158, 0x0f367d5247dd9893),
    ("box [1.0, 0.1, 0.1] [40, 4, 4] size none sweeps 2", 6400, 2167, 0x72117a9f07846ee1),
    ("box [1.0, 0.1, 0.1] [40, 4, 4] size none sweeps 3", 6414, 2169, 0x3b0abef34c2590dc),
    ("box [1.0, 0.1, 0.1] [40, 4, 4] size 0.025 sweeps 0", 6819, 2189, 0x3b15e2afbd5580ea),
    ("box [1.0, 0.1, 0.1] [40, 4, 4] size 0.025 sweeps 1", 6729, 2203, 0xedbe9028a50f1ca8),
    ("box [1.0, 0.1, 0.1] [40, 4, 4] size 0.025 sweeps 2", 7016, 2246, 0x7aa0d5928993272d),
    ("box [1.0, 0.1, 0.1] [40, 4, 4] size 0.025 sweeps 3", 7141, 2267, 0x4f1262b1d900ae63),
    ("box [1.0, 0.1, 0.1] [40, 4, 4] size 0.0333 sweeps 0", 6535, 2155, 0x9883c460a212b04a),
    ("box [1.0, 0.1, 0.1] [40, 4, 4] size 0.0333 sweeps 1", 6413, 2165, 0x13c990ae7c5b26d8),
    ("box [1.0, 0.1, 0.1] [40, 4, 4] size 0.0333 sweeps 2", 6469, 2176, 0x074a0c012527f5c4),
    ("box [1.0, 0.1, 0.1] [40, 4, 4] size 0.0333 sweeps 3", 6474, 2178, 0xddfaf7bf0f6c63b6),
    ("box [1.0, 0.1, 0.1] [40, 4, 4] size 0.035 sweeps 0", 6429, 2141, 0x049ba1bdd395a843),
    ("box [1.0, 0.1, 0.1] [40, 4, 4] size 0.035 sweeps 1", 6340, 2154, 0x4299a33fa9071c02),
    ("box [1.0, 0.1, 0.1] [40, 4, 4] size 0.035 sweeps 2", 6393, 2164, 0xba5b7fc941238a90),
    ("box [1.0, 0.1, 0.1] [40, 4, 4] size 0.035 sweeps 3", 6416, 2168, 0x346643d6038119fc),
    ("box [1.0, 0.1, 0.1] [40, 4, 4] size 0.05 sweeps 0", 6429, 2141, 0x049ba1bdd395a843),
    ("box [1.0, 0.1, 0.1] [40, 4, 4] size 0.05 sweeps 1", 6340, 2154, 0x4299a33fa9071c02),
    ("box [1.0, 0.1, 0.1] [40, 4, 4] size 0.05 sweeps 2", 6374, 2160, 0x8855301e9da9769d),
    ("box [1.0, 0.1, 0.1] [40, 4, 4] size 0.05 sweeps 3", 6384, 2162, 0xcc0f81c5cc5db5c7),
    ("box [0.5, 0.12, 0.08] [10, 3, 2] size none sweeps 0", 837, 302, 0x1319f11701718633),
    ("box [0.5, 0.12, 0.08] [10, 3, 2] size none sweeps 3", 816, 302, 0x84f02010cee88632),
    ("box [0.5, 0.12, 0.08] [10, 3, 2] size 0.035 sweeps 0", 913, 315, 0xb5fa8a7d7f6a7df2),
    ("box [0.5, 0.12, 0.08] [10, 3, 2] size 0.035 sweeps 3", 924, 320, 0xa52d572aeb29c871),
    ("box [0.5, 0.12, 0.08] [10, 3, 2] size 0.05 sweeps 0", 837, 302, 0x1319f11701718633),
    ("box [0.5, 0.12, 0.08] [10, 3, 2] size 0.05 sweeps 3", 816, 302, 0x84f02010cee88632),
    ("box [0.8, 0.1, 0.12] [16, 2, 3] size none sweeps 0", 1336, 469, 0x814a89ac053a5cf5),
    ("box [0.8, 0.1, 0.12] [16, 2, 3] size none sweeps 3", 1324, 472, 0xdfbd7cdf24a8504c),
    ("box [0.8, 0.1, 0.12] [16, 2, 3] size 0.035 sweeps 0", 1685, 519, 0x4d4937865e342bd6),
    ("box [0.8, 0.1, 0.12] [16, 2, 3] size 0.035 sweeps 3", 1742, 538, 0xba8272a0c9b8f3c1),
    ("box [0.8, 0.1, 0.12] [16, 2, 3] size 0.05 sweeps 0", 1323, 467, 0x906f53b20a86c579),
    ("box [0.8, 0.1, 0.12] [16, 2, 3] size 0.05 sweeps 3", 1315, 471, 0xbb10d6be048b1b07),
    ("box [0.3, 0.1, 0.1] [6, 2, 2] size none sweeps 0", 363, 147, 0x5a2e81ecb9d814c6),
    ("box [0.3, 0.1, 0.1] [6, 2, 2] size none sweeps 3", 360, 147, 0x1d46878ac371f5e7),
    ("box [0.3, 0.1, 0.1] [6, 2, 2] size 0.035 sweeps 0", 511, 166, 0xe34eb4a1fdd7476e),
    ("box [0.3, 0.1, 0.1] [6, 2, 2] size 0.035 sweeps 3", 542, 172, 0x467d7d216badf48e),
    ("box [0.3, 0.1, 0.1] [6, 2, 2] size 0.05 sweeps 0", 404, 150, 0x111f7e4dc0119829),
    ("box [0.3, 0.1, 0.1] [6, 2, 2] size 0.05 sweeps 3", 398, 150, 0x5832efe60bf923a4),
    ("box [1.0, 0.05, 0.05] [20, 1, 1] size none sweeps 0", 500, 198, 0xb57e5509a91a165b),
    ("box [1.0, 0.05, 0.05] [20, 1, 1] size none sweeps 3", 500, 198, 0xf4cf0984069a6bf4),
    ("box [1.0, 0.05, 0.05] [20, 1, 1] size 0.035 sweeps 0", 544, 209, 0x0a6cb064015f38da),
    ("box [1.0, 0.05, 0.05] [20, 1, 1] size 0.035 sweeps 3", 544, 209, 0x16c000006b6a286d),
    ("box [1.0, 0.05, 0.05] [20, 1, 1] size 0.05 sweeps 0", 500, 198, 0xb57e5509a91a165b),
    ("box [1.0, 0.05, 0.05] [20, 1, 1] size 0.05 sweeps 3", 500, 198, 0xf4cf0984069a6bf4),
    ("box [1.0, 1.0, 0.1] [10, 10, 1] size none sweeps 0", 1808, 626, 0xfd820f3bd91309c0),
    ("box [1.0, 1.0, 0.1] [10, 10, 1] size none sweeps 3", 1768, 626, 0xffafca827f83c306),
    ("box [1.0, 1.0, 0.1] [10, 10, 1] size 0.05 sweeps 0", 3915, 975, 0x2915bd53402bf241),
    ("box [1.0, 1.0, 0.1] [10, 10, 1] size 0.05 sweeps 3", 4644, 1116, 0xf244ebae45f44cae),
    ("cube(2, 2) size none sweeps 0", 108, 50, 0x74f754fa29f615a6),
    ("cube(2, 2) size none sweeps 1", 108, 50, 0x74f754fa29f615a6),
    ("cube(2, 2) size none sweeps 3", 108, 50, 0x74f754fa29f615a6),
    ("icosphere(1, 2) size none sweeps 0", 320, 163, 0xded84bdaf9aeb558),
    ("icosphere(1, 2) size none sweeps 1", 320, 163, 0xded84bdaf9aeb558),
    ("icosphere(1, 2) size none sweeps 3", 320, 163, 0xded84bdaf9aeb558),
    ("torus(2, 0.5, 24, 12) size none sweeps 0", 910, 335, 0x8dba46e003d5b5a7),
    ("torus(2, 0.5, 24, 12) size none sweeps 1", 936, 348, 0x49e7ef6518b4b82b),
    ("torus(2, 0.5, 24, 12) size none sweeps 3", 936, 348, 0x06177621bd8092bd),
    ("cylinder(0.5, 1, 16, 4) size none sweeps 0", 224, 115, 0xbf4347521024ca10),
    ("cylinder(0.5, 1, 16, 4) size none sweeps 1", 224, 115, 0x681fff874bfc1cd1),
    ("cylinder(0.5, 1, 16, 4) size none sweeps 3", 224, 115, 0x6a2ea870ebda79b7),
    ("icosphere(1, 2) size 0.25 sweeps 0", 1277, 299, 0x6e38d607b666baa2),
    ("cube(2, 4) size 0.5 sweeps 0", 597, 208, 0x25cdcce0d5813cbf),
"#;

/// The F-306 test file, whose `RECORD` block is the Windows record.
const F306: &str = include_str!("tetmesh_fold_f306.rs");

struct Input {
    name: String,
    s: TriSurface,
    o: TetOptions,
}

fn input(name: String, s: TriSurface, size: Option<f64>, quality_sweeps: usize) -> Input {
    let o = TetOptions {
        size,
        quality_sweeps,
        limit_face_angle: false,
        ..TetOptions::default()
    };
    Input { name, s, o }
}

const SIZES_A: [Option<f64>; 5] = [None, Some(0.025), Some(0.0333), Some(0.035), Some(0.05)];
const SIZES_B: [Option<f64>; 3] = [None, Some(0.035), Some(0.05)];

fn size_text(size: Option<f64>) -> String {
    size.map_or("none".to_string(), |h| h.to_string())
}

fn box_input(hi: [f64; 3], n: [usize; 3], size: Option<f64>, sweeps: usize) -> Input {
    let name = format!("box {hi:?} {n:?} size {} sweeps {sweeps}", size_text(size));
    input(name, box_surface([0.0; 3], hi, n), size, sweeps)
}

/// N-A, N-B and N-C of ADR 0228 in sweep order (80 + 30 + 14 inputs).
fn sweep() -> Vec<Input> {
    let mut v = Vec::new();
    for n in [[10, 1, 1], [20, 2, 2], [30, 3, 3], [40, 4, 4]] {
        for size in SIZES_A {
            for sweeps in 0..4 {
                v.push(box_input([1.0, 0.1, 0.1], n, size, sweeps));
            }
        }
    }
    for (hi, n) in [
        ([0.5, 0.12, 0.08], [10, 3, 2]),
        ([0.8, 0.1, 0.12], [16, 2, 3]),
        ([0.3, 0.1, 0.1], [6, 2, 2]),
        ([1.0, 0.05, 0.05], [20, 1, 1]),
        ([1.0, 1.0, 0.1], [10, 10, 1]),
    ] {
        for size in SIZES_B {
            for sweeps in [0, 3] {
                v.push(box_input(hi, n, size, sweeps));
            }
        }
    }
    type Shape = (&'static str, fn() -> TriSurface);
    let shapes: [Shape; 4] = [
        ("cube(2, 2)", || cube(2.0, 2)),
        ("icosphere(1, 2)", || icosphere(1.0, 2)),
        ("torus(2, 0.5, 24, 12)", || torus(2.0, 0.5, 24, 12)),
        ("cylinder(0.5, 1, 16, 4)", || cylinder(0.5, 1.0, 16, 4)),
    ];
    for (name, f) in shapes {
        for sweeps in [0, 1, 3] {
            v.push(input(format!("{name} size none sweeps {sweeps}"), f(), None, sweeps));
        }
    }
    v.push(input(
        "icosphere(1, 2) size 0.25 sweeps 0".into(),
        icosphere(1.0, 2),
        Some(0.25),
        0,
    ));
    v.push(input("cube(2, 4) size 0.5 sweeps 0".into(), cube(2.0, 4), Some(0.5), 0));
    v
}

/// The names of F1 to F13 of ADR 0228, the folded inputs of N-A and N-B.
fn folded_names() -> Vec<String> {
    let (t, p) = ([1.0, 0.1, 0.1], [1.0, 1.0, 0.1]);
    [
        (t, [10, 1, 1], 0.025, 0),
        (t, [10, 1, 1], 0.025, 1),
        (t, [10, 1, 1], 0.025, 2),
        (t, [10, 1, 1], 0.025, 3),
        (t, [10, 1, 1], 0.0333, 0),
        (t, [10, 1, 1], 0.0333, 1),
        (t, [10, 1, 1], 0.0333, 2),
        (t, [10, 1, 1], 0.0333, 3),
        (t, [10, 1, 1], 0.035, 1),
        (t, [10, 1, 1], 0.035, 2),
        (t, [10, 1, 1], 0.035, 3),
        (p, [10, 10, 1], 0.035, 0),
        (p, [10, 10, 1], 0.035, 3),
    ]
    .into_iter()
    .map(|(hi, n, h, k)| format!("box {hi:?} {n:?} size {} sweeps {k}", size_text(Some(h))))
    .collect()
}

enum Outcome {
    Mesh(TetMesh),
    Error(String),
    Panic(String),
}

fn run(x: &Input) -> Outcome {
    match catch_unwind(AssertUnwindSafe(|| tetrahedralize(&x.s, &x.o))) {
        Ok(Ok(m)) => Outcome::Mesh(m),
        Ok(Err(e)) => Outcome::Error(e.to_string()),
        Err(p) => Outcome::Panic(
            p.downcast_ref::<&str>()
                .map(|s| s.to_string())
                .or_else(|| p.downcast_ref::<String>().cloned())
                .unwrap_or_default(),
        ),
    }
}

/// V of ADR 0228.
fn validity(s: &TriSurface, m: &TetMesh) -> Result<(), String> {
    let mut vol = 0.0;
    for (i, c) in m.cells.iter().enumerate() {
        let p = c.map(|v| m.points[v]);
        if orient3d(p[0], p[1], p[2], p[3]) <= 0 {
            return Err(format!("V(a): cell {i} is not positively oriented"));
        }
        vol += dot(cross(sub(p[1], p[0]), sub(p[2], p[0])), sub(p[3], p[0])) / 6.0;
    }
    let e = diagnose(s, &DiagOptions::default()).enclosed_volume;
    let rel = (vol - e).abs() / e;
    if rel.is_nan() || rel > 1e-12 {
        return Err(format!(
            "V(b): cell volume {vol:.15e} against enclosed {e:.15e}, relative {rel:.3e}"
        ));
    }
    m.to_mesh(&BTreeMap::new()).map_err(|x| format!("V(c): to_mesh: {x}"))?;
    Ok(())
}

/// The fingerprint of ADR 0228.
fn fingerprint(m: &TetMesh) -> (usize, usize, u64) {
    let mut h: u64 = 0xcbf29ce484222325;
    let mut eat = |x: u64| {
        for b in x.to_le_bytes() {
            h ^= u64::from(b);
            h = h.wrapping_mul(0x100000001b3);
        }
    };
    for p in &m.points {
        for c in p {
            eat(c.to_bits());
        }
    }
    for c in &m.cells {
        for &v in c {
            eat(v as u64);
        }
    }
    for t in &m.surface.tris {
        for &v in t {
            eat(v as u64);
        }
    }
    for &g in &m.surface.tags {
        eat(u64::from(g));
    }
    let r = &m.report;
    for x in [
        r.input_points,
        r.steiner_surface,
        r.steiner_interior,
        r.rounds,
        r.bad_left,
        r.flips,
        r.flat_split,
        r.moves,
    ] {
        eat(x as u64);
    }
    (m.cells.len(), m.points.len(), h)
}

/// A record without white space and without a comma before a closing bracket, so rustfmt's layout does not count.
fn norm(s: &str) -> String {
    s.chars()
        .filter(|c| !c.is_whitespace())
        .collect::<String>()
        .replace(",)", ")")
}

/// The text of the `RECORD` block of a test file (between its opening line and the next `];`).
fn record_block(file: &str, start: &str) -> String {
    let from = file.find(start).expect("record block") + start.len();
    file[from..from + file[from..].find("\n];").expect("end of the record block")].to_string()
}

/// The record of this platform: (which, text), or `None` where no record is kept.
fn platform_record() -> Option<(&'static str, String)> {
    if cfg!(windows) {
        let start = "const RECORD: &[(&str, usize, usize, u64)] = &[";
        Some((
            "Windows, the N1 record of tetmesh_fold_f306.rs",
            record_block(F306, start),
        ))
    } else if cfg!(all(target_os = "linux", target_arch = "x86_64")) {
        Some(("Linux x86_64, LINUX_X86_64 of ADR 1458", LINUX_X86_64.to_string()))
    } else {
        None
    }
}

/// The failures of `lines` (one record line per input) against `record`: a line not in it, or a record with another
/// number of entries (one `0x` or one `Err(` each).
fn compare(lines: &[String], record: &str) -> Vec<String> {
    let r = norm(record);
    if r.is_empty() {
        return vec!["the record is empty".to_string()];
    }
    let mut bad: Vec<String> = lines
        .iter()
        .filter(|l| !r.contains(&norm(l.trim_end_matches(','))))
        .map(|l| format!("not in the record: {}", l.trim()))
        .collect();
    let entries = r.matches("0x").count() + r.matches("Err(").count();
    if entries != lines.len() {
        bad.push(format!("the record has {entries} entries for {} inputs", lines.len()));
    }
    bad
}

/// L1 (ADR 1458): every fold-free input of N1 passes V and gives the fingerprint of this platform's record.
#[test]
fn l1_n1_fold_free_fingerprints_against_the_platform_record() {
    let folded = folded_names();
    let inputs: Vec<Input> = sweep().into_iter().filter(|x| !folded.contains(&x.name)).collect();
    assert_eq!(inputs.len(), 111, "N1 has 111 fold-free inputs");
    let mut bad = Vec::new();
    let mut lines = Vec::new();
    for x in &inputs {
        match run(x) {
            Outcome::Mesh(m) => {
                if let Err(e) = validity(&x.s, &m) {
                    bad.push(format!("{}: {e}", x.name));
                }
                let (c, p, h) = fingerprint(&m);
                lines.push(format!("    (\"{}\", {c}, {p}, 0x{h:016x}),", x.name));
            }
            Outcome::Error(e) => bad.push(format!("{}: error {e}", x.name)),
            Outcome::Panic(p) => bad.push(format!("{}: panic {p}", x.name)),
        }
    }
    let which = match platform_record() {
        Some((which, record)) => {
            bad.extend(compare(&lines, &record));
            which
        }
        None => {
            bad.push("no recorded fingerprints for this platform".to_string());
            "no record"
        }
    };
    eprintln!("L1 ({which}):\n{}", lines.join("\n"));
    assert!(
        bad.is_empty(),
        "L1 ({which}): {} failures:\n{}\nthe computed record lines:\n{}",
        bad.len(),
        bad.join("\n"),
        lines.join("\n")
    );
}
