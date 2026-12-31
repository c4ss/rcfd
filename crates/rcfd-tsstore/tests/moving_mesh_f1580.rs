//! F-1580 (ADR 1666), checks P5 and P7 to P9: the store of a run whose mesh moves. A small box is stretched, then gets another
//! number of cells (the connectivity changes, a `NEXT` frame), then is stretched again.

use rcfd_mesh::gen::{box_mesh, Grading};
use rcfd_mesh::Mesh;
use rcfd_tsstore::*;
use std::path::{Path, PathBuf};

fn tmp(tag: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!("rcfd-tss-f1580-{}-{tag}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    d
}

/// The box of snapshot `i`: `nx` cells long, its points displaced by an amount that no two snapshots share.
fn mesh(i: usize) -> Mesh {
    let nx = if i < 3 { 12 } else { 11 };
    let m = box_mesh([nx, 8, 8], [1.0, 0.5, 0.5], [Grading::Uniform; 3]).unwrap();
    let mut t = m.topology().clone();
    for p in &mut t.points {
        p[0] += 0.01 * (i as f64 + 0.3) * (p[0] * 2.0 + p[1]).sin();
    }
    Mesh::from_topology(t).unwrap()
}

fn field(i: usize, n: usize) -> Vec<f64> {
    (0..n).map(|c| (c as f64 * 0.37 + i as f64).sin()).collect()
}

const N: usize = 6;

fn add(w: &mut Writer, i: usize) {
    let m = mesh(i);
    let mut s = w.snapshot(i as u64 + 1, 0.1 * i as f64).unwrap();
    s.mesh(&m).unwrap();
    s.field("p", "Pa", Location::Cell, &field(i, m.n_cells()), Precision::F32)
        .unwrap();
    s.field("T", "K", Location::Point, &field(i, m.n_points()), Precision::F64)
        .unwrap();
    s.commit().unwrap();
}

/// Values a block that no count of the meshes is a multiple of.
const OPTS: WriteOptions = WriteOptions {
    block_values: 1000,
    codec: Codec::Raw,
};

fn write(dir: &Path) -> Vec<u8> {
    let mut w = Writer::create_moving(dir, &mesh(0), OPTS).unwrap();
    for i in 0..N {
        add(&mut w, i);
    }
    w.finish().unwrap();
    std::fs::read(dir.join(STORE_FILE)).unwrap()
}

/// The points as bits, and the connectivity.
fn same(a: &Mesh, b: &Mesh) -> bool {
    let bits = |m: &Mesh| -> Vec<u64> { m.points().iter().flatten().map(|x| x.to_bits()).collect() };
    bits(a) == bits(b) && a.content_hash() == b.content_hash() && a.owner() == b.owner()
}

fn check(r: &mut Reader, at: usize, i: usize) {
    let m = mesh(i);
    assert!(same(&r.mesh_at(at).unwrap(), &m), "mesh of snapshot {at}");
    let t = r.read_field(at, "T").unwrap();
    assert!(t
        .iter()
        .zip(&field(i, m.n_points()))
        .all(|(a, b)| a.to_bits() == b.to_bits()));
    assert_eq!(
        (t.len(), r.read_field(at, "p").unwrap().len()),
        (m.n_points(), m.n_cells())
    );
}

/// The frames of a store file: kind, offset, bytes of the payload.
fn frames(b: &[u8]) -> Vec<(String, usize, usize)> {
    let (mut at, mut out) = (HEADER_LEN as usize, Vec::new());
    while at + (FRAME_HEAD_LEN as usize) < b.len() - TRAILER_LEN as usize {
        let len = u64::from_le_bytes(b[at + 4..at + 12].try_into().unwrap()) as usize;
        out.push((String::from_utf8(b[at..at + 4].to_vec()).unwrap(), at, len));
        at += FRAME_HEAD_LEN as usize + len;
    }
    out
}

#[test]
fn p5_a_jump_gives_what_reading_in_order_gives() {
    let dir = tmp("p5");
    write(&dir);
    let mut r = Reader::open(&dir).unwrap();
    assert_eq!(*r.index_source(), IndexSource::Footer);
    r.verify().unwrap();
    for i in 0..N {
        check(&mut r, i, i);
    }
    for i in [5, 4, 3, 2, 1, 0, 3, 0, 5, 2, 4, 1] {
        check(&mut Reader::open(&dir).unwrap(), i, i);
    }
    // between two meshes with the same cells the values are interpolated as before, across the change they are not
    assert!(r.field_at_time("p", 0.15, Mode::Linear).unwrap().interpolated);
    let e = r.field_at_time("p", 0.25, Mode::Linear).unwrap_err().to_string();
    assert!(e.contains("the mesh changes between"), "{e}");
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn p7_nothing_is_wrong_in_silence() {
    let dir = tmp("p7");
    let good = write(&dir);
    let mut r = Reader::open(&dir).unwrap();
    assert!(r.moves());
    assert!(r.mesh().unwrap_err().to_string().contains("mesh_at"));
    drop(r);
    let all = frames(&good);
    let kinds: Vec<&str> = all.iter().map(|f| f.0.as_str()).collect();
    assert_eq!(kinds[0], "MOVE", "a reader that knows only MESH refuses the file");
    assert_eq!(kinds.iter().filter(|k| **k == "NEXT").count(), 1, "{kinds:?}");
    // a changed byte: in the points of the first snapshot (its first block), in the later mesh, in a directory
    let first = |k: &str| all.iter().find(|f| f.0 == k).unwrap();
    for (kind, i) in [("DATA", 0), ("NEXT", 3), ("SNAP", 0)] {
        let (_, at, len) = first(kind);
        let mut b = good.clone();
        b[at + FRAME_HEAD_LEN as usize + len / 2] ^= 1;
        std::fs::write(dir.join(STORE_FILE), &b).unwrap();
        let e = Reader::open(&dir).unwrap().mesh_at(i).err();
        assert!(e.is_some_and(|e| e.to_string().contains("checksum")), "{kind}");
    }
    // the writer: no snapshot without its mesh, no mesh in a store of a mesh at rest
    let _ = std::fs::remove_dir_all(&dir);
    let mut w = Writer::create_moving(&dir, &mesh(0), OPTS).unwrap();
    assert!(w.snapshot(1, 0.0).unwrap().commit().is_err());
    let _ = std::fs::remove_dir_all(dir.join("rest"));
    let mut w = Writer::create(&dir.join("rest"), &mesh(0), OPTS).unwrap();
    assert!(w.snapshot(1, 0.0).unwrap().mesh(&mesh(0)).is_err());
    drop(w);
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn p8_a_cut_an_append_and_a_thinned_store_keep_their_meshes() {
    let dir = tmp("p8");
    let good = write(&dir);
    // cut in the middle of the last snapshot
    let snaps: Vec<usize> = frames(&good).iter().filter(|f| f.0 == "SNAP").map(|f| f.1).collect();
    std::fs::write(dir.join(STORE_FILE), &good[..snaps[N - 1] - 5]).unwrap();
    let mut r = Reader::open(&dir).unwrap();
    assert_eq!(r.snapshots().len(), N - 1);
    for i in 0..N - 1 {
        check(&mut r, i, i);
    }
    drop(r);
    // a continued run
    let mut w = Writer::open_append(&dir, OPTS).unwrap();
    assert!(w.moves());
    add(&mut w, N - 1);
    w.finish().unwrap();
    let mut r = Reader::open(&dir).unwrap();
    for i in 0..N {
        check(&mut r, i, i);
    }
    drop(r);
    // thinned: snapshots 0, 2, 4, 5, with the later mesh first needed at 4
    let thin = tmp("p8-thin");
    assert_eq!(retain_every(&dir, &thin, 2).unwrap().len(), 4);
    let mut r = Reader::open(&thin).unwrap();
    r.verify().unwrap();
    for (at, i) in [0, 2, 4, 5].into_iter().enumerate() {
        check(&mut r, at, i);
    }
    drop(r);
    let _ = std::fs::remove_dir_all(&dir);
    let _ = std::fs::remove_dir_all(&thin);
}

#[test]
fn p9_the_bytes_on_disk_are_within_the_registered_bound() {
    let dir = tmp("p9");
    let moving = write(&dir);
    // the same fields on a mesh at rest
    let rest = dir.join("rest");
    let m = mesh(0);
    let mut w = Writer::create(&rest, &m, OPTS).unwrap();
    for i in 0..2 {
        let mut s = w.snapshot(i as u64 + 1, 0.1 * i as f64).unwrap();
        s.field("p", "Pa", Location::Cell, &field(i, m.n_cells()), Precision::F32)
            .unwrap();
        s.field("T", "K", Location::Point, &field(i, m.n_points()), Precision::F64)
            .unwrap();
        s.commit().unwrap();
    }
    w.finish().unwrap();
    let still = std::fs::read(rest.join(STORE_FILE)).unwrap();
    // from the end of the first snapshot to the end of the second
    let one = |b: &[u8]| {
        let e: Vec<usize> = frames(b).iter().filter(|f| f.0 == "SNAP").map(|f| f.1 + f.2).collect();
        e[1] - e[0]
    };
    let (more, points) = (one(&moving) - one(&still), 24 * m.n_points());
    let blocks = (3 * m.n_points()).div_ceil(OPTS.block_values);
    println!("P9: {more} bytes more a snapshot, {points} of them points, {blocks} blocks");
    assert!(
        more >= points && more <= points + 28 * blocks + 1024 + 24 * blocks,
        "{more}"
    );
    // the later mesh against the same mesh as MESH holds it
    let whole = rcfd_io::container::mesh_to_bytes(&mesh(3)).len();
    let next = frames(&moving).iter().find(|f| f.0 == "NEXT").unwrap().2;
    println!("P9: a NEXT frame of {next} bytes for a mesh of {whole}");
    assert!(next * 2 <= whole, "{next} of {whole}");
    let _ = std::fs::remove_dir_all(&dir);
}
