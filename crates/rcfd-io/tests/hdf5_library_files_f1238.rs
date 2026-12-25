//! ADR 1491, F-1238: unallocated storage in files that the HDF5 library wrote (rows L1 and L2).
//!
//! `data/hdf5_fill_oldest.h5` and `data/hdf5_fill_newest.h5` are written by `data/gen_hdf5_fill_samples.py` with h5py 3.16.0
//! and HDF5 2.0.0, in the oldest and the newest format it offers. The expected values are typed from the table of ADR 1491
//! D2, which the script sets; the reader takes no part in them.

use rcfd_io::hdf5::File;

const FILES: [(&str, &[u8]); 2] = [
    ("oldest", include_bytes!("data/hdf5_fill_oldest.h5")),
    ("newest", include_bytes!("data/hdf5_fill_newest.h5")),
];

/// The bytes and the shape of a data set, or the text of the error.
fn read(file: &[u8], name: &str) -> Result<(Vec<u8>, Vec<u64>), String> {
    let f = File::from_bytes(file.to_vec()).map_err(|e| e.to_string())?;
    let object = f.object(&format!("/{name}")).map_err(|e| e.to_string())?;
    let v = object.read().map_err(|e| e.to_string())?;
    Ok((v.bytes().to_vec(), v.shape().to_vec()))
}

fn i32s(v: &[i32]) -> Vec<u8> {
    v.iter().flat_map(|x| x.to_le_bytes()).collect()
}

#[test]
fn l1_the_fill_value_in_files_of_the_library() {
    let want: [(&str, Vec<u8>, &[u64]); 9] = [
        ("i32", i32s(&[-7; 35]), &[5, 7]),
        ("f64", 2.5f64.to_le_bytes().repeat(6), &[6]),
        ("i64be", (-2i64).to_be_bytes().repeat(10), &[10]),
        ("str3", b"abc".repeat(4), &[4]),
        ("scalar", 0.125f64.to_le_bytes().to_vec(), &[]),
        ("default", vec![0; 24], &[3, 4]),
        ("undefined", vec![0; 40], &[10]),
        ("written", i32s(&[1, 2, 3]), &[3]),
        ("chunked", i32s(&[1, 2, 3, 4, 9, 9, 9, 9]), &[8]),
    ];
    let mut met = 0;
    for (tag, file) in FILES {
        for (name, bytes, shape) in &want {
            let got = read(file, name);
            let ok = got.as_ref() == Ok(&(bytes.clone(), shape.to_vec()));
            met += usize::from(ok);
            println!(
                "L1 {tag} {name}: {}",
                if ok { "equal".into() } else { format!("{got:?}") }
            );
        }
    }
    assert_eq!(met, 18);
}

#[test]
fn l2_the_bound_in_files_of_the_library() {
    for (tag, file) in FILES {
        let e = read(file, "large").map(|_| ()).unwrap_err();
        println!("L2 {tag}: {e}");
        assert!(e.contains("IV.A.2.f") && e.contains("unallocated"), "{e}");
    }
}
