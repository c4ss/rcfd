//! ADR 1212, F-014: chunked storage and filters of the HDF5 reader (part B of ADR 1210).
//!
//! Rows B1, B2, B3, B4, B6, N3, N4 and S3 of the registration. The fixtures are written byte by byte by
//! `hdf5_support/chunked.rs` (on part A's `hdf5_support`) from the HDF5 File Format Specification Version 3.0, RFC 1950,
//! RFC 1951 and RFC 1146; the expected value of every data set is the whole array made here from its formula, not by the
//! reader. Each test prints its numbers and `met` or `MISSED` before its one assertion.

mod hdf5_support;

#[path = "hdf5_support/chunked.rs"]
mod chunked;

use chunked::{write, Built, Ix, Set, DEFLATE, FLETCHER32, SHUFFLE};
use hdf5_support::{lookup3, Dtype};
use rcfd_io::hdf5::File;
use std::panic::{catch_unwind, AssertUnwindSafe};

fn row(ok: bool) -> &'static str {
    if ok {
        "met"
    } else {
        "MISSED"
    }
}

/// `n` integers of `size` bytes from `f(k)`, two's complement, little- or big-endian.
fn ints(n: u64, size: usize, be: bool, f: impl Fn(i64) -> i64) -> Vec<u8> {
    let mut out = Vec::new();
    for k in 0..n as i64 {
        let b = f(k).to_le_bytes();
        let mut e = b[..size].to_vec();
        if be {
            e.reverse();
        }
        out.extend(e);
    }
    out
}

fn f64s(n: u64, f: impl Fn(f64) -> f64) -> Vec<u8> {
    (0..n).flat_map(|k| f(k as f64).to_le_bytes()).collect()
}

fn f32s(n: u64, f: impl Fn(f32) -> f32) -> Vec<u8> {
    (0..n).flat_map(|k| f(k as f32).to_le_bytes()).collect()
}

fn int(size: u32, signed: bool, be: bool) -> Dtype {
    Dtype::int(size, signed, be)
}

// ---------------------------------------------------------------------------------------------------------------------
// The fixtures.

/// K0: superblock 0, old-style root group, version 1 headers, layout versions 1 to 3 and the version 1 B-tree.
fn k0_sets() -> Vec<Set> {
    let a = Set::new(
        "a",
        int(4, true, false),
        &[5, 7],
        &[2, 3],
        ints(35, 4, false, |k| k * 37 - 500),
        Ix::V1 { layout: 3, per_leaf: 4 },
    );
    let b = Set::new(
        "b",
        Dtype::ieee(8, false),
        &[6],
        &[4],
        f64s(6, |k| k * 0.25 - 1.5),
        Ix::V1 { layout: 1, per_leaf: 4 },
    );
    let mut c = Set::new(
        "c",
        int(8, true, true),
        &[10],
        &[4],
        ints(10, 8, true, |k| k * 1_000_000_007 - 3),
        Ix::V1 { layout: 2, per_leaf: 4 },
    )
    .with_filters(1, &[SHUFFLE, DEFLATE, FLETCHER32]);
    c.masks = vec![(1, 0b010)];
    let mut d = Set::new(
        "d",
        int(2, false, false),
        &[3, 4],
        &[3, 4],
        ints(12, 2, false, |k| k * 1000 + 7),
        Ix::V1 { layout: 3, per_leaf: 4 },
    )
    .with_filters(1, &[DEFLATE]);
    d.hand = true;
    vec![a, b, c, d]
}

/// K2: superblock 2, new-style root group, version 2 headers, layout version 4 with every index.
fn k2_sets() -> Vec<Set> {
    let single = Set::new(
        "single",
        Dtype::ieee(4, false),
        &[3, 4],
        &[3, 4],
        f32s(12, |k| k * 0.5 - 2.0),
        Ix::Single,
    );
    let mut single_z = Set::new(
        "single_z",
        int(4, true, false),
        &[8],
        &[8],
        ints(8, 4, false, |k| k * k - 9),
        Ix::Single,
    )
    .with_filters(2, &[DEFLATE]);
    single_z.flags = 2;
    let implicit = Set::new(
        "implicit",
        int(1, false, false),
        &[5, 4],
        &[2, 4],
        ints(20, 1, false, |k| k * 3 + 1),
        Ix::Implicit,
    );
    let mut fixed = Set::new(
        "fixed",
        int(2, true, false),
        &[5, 3, 7],
        &[2, 2, 4],
        ints(105, 2, false, |k| k * 7 - 300),
        Ix::Fixed { page_bits: 10, w: 0 },
    );
    fixed.enc = 2;
    let fixed_z = Set::new(
        "fixed_z",
        Dtype::ieee(8, false),
        &[9],
        &[4],
        f64s(9, |k| k / 3.0),
        Ix::Fixed { page_bits: 10, w: 4 },
    )
    .with_filters(2, &[SHUFFLE, DEFLATE, FLETCHER32]);
    let mut fixed_edge = Set::new(
        "fixed_edge",
        int(4, false, false),
        &[10],
        &[4],
        ints(10, 4, false, |k| k * 123_456_789),
        Ix::Fixed { page_bits: 10, w: 2 },
    )
    .with_filters(2, &[DEFLATE, FLETCHER32]);
    fixed_edge.flags = 1;
    let earray = Set::new(
        "earray",
        int(4, true, false),
        &[3, 4],
        &[1, 4],
        ints(12, 4, false, |k| 1000 - k * 11),
        Ix::Extensible {
            elmts: 4,
            w: 0,
            spare: 3,
            data_blocks: 0,
        },
    );
    let earray_z = Set::new(
        "earray_z",
        int(1, false, false),
        &[2, 10],
        &[1, 10],
        ints(20, 1, false, |k| k * 11),
        Ix::Extensible {
            elmts: 4,
            w: 8,
            spare: 0,
            data_blocks: 0,
        },
    )
    .with_filters(2, &[DEFLATE]);
    let mut bt2 = Set::new(
        "bt2",
        int(4, false, false),
        &[6, 6],
        &[2, 2],
        ints(36, 4, false, |k| k * 65537),
        Ix::Bt2 {
            node: 64,
            w: 0,
            kind: 10,
        },
    );
    bt2.enc = 8;
    let bt2_z = Set::new(
        "bt2_z",
        int(2, true, false),
        &[4, 6],
        &[2, 2],
        ints(24, 2, false, |k| -1001 * k),
        Ix::Bt2 {
            node: 512,
            w: 4,
            kind: 11,
        },
    )
    .with_filters(2, &[DEFLATE, FLETCHER32]);
    vec![
        single, single_z, implicit, fixed, fixed_z, fixed_edge, earray, earray_z, bt2, bt2_z,
    ]
}

fn k0() -> Built {
    write(0, &k0_sets())
}

fn k2() -> Built {
    write(2, &k2_sets())
}

fn open(b: &[u8]) -> File {
    File::from_bytes(b.to_vec()).expect("the fixture opens")
}

/// `read()` of the named data sets of a fixture against their whole arrays: (data set, result).
fn compare(built: &Built, sets: &[Set], names: &[&str]) -> Vec<(String, String)> {
    let f = open(&built.bytes);
    let mut out = Vec::new();
    for x in sets.iter().filter(|x| names.contains(&x.name)) {
        let r = match f.object(&format!("/{}", x.name)).and_then(|o| o.read()) {
            Ok(v) if v.bytes() == x.full.as_slice() && v.shape() == x.shape.as_slice() => "equal".to_string(),
            Ok(v) => format!("DIFFERENT ({} bytes, shape {:?})", v.bytes().len(), v.shape()),
            Err(e) => format!("ERROR {e}"),
        };
        out.push((x.name.to_string(), r));
    }
    out
}

fn report(id: &str, rows: &[(String, String)], expected: usize) -> bool {
    for (n, r) in rows {
        println!("{id}: {n}: {r}");
    }
    let ok = rows.len() == expected && rows.iter().all(|r| r.1 == "equal");
    println!(
        "{id}: {} of {expected} data sets equal: {}",
        rows.iter().filter(|r| r.1 == "equal").count(),
        row(ok)
    );
    ok
}

// ---------------------------------------------------------------------------------------------------------------------
// B1 to B4.

#[test]
fn b1_layout_versions_1_to_3_with_the_version_1_btree() {
    let built = k0();
    let levels: Vec<u8> = built
        .sigs
        .iter()
        .filter(|s| s.1 == "a")
        .map(|s| built.bytes[s.2 + 5])
        .collect();
    println!("B1: the B-tree of a has nodes of levels {levels:?}");
    let ok = report("B1", &compare(&built, &k0_sets(), &["a", "b"]), 2) && levels.contains(&1);
    assert!(ok);
}

#[test]
fn b2_layout_version_4_every_index() {
    let built = k2();
    let sets = k2_sets();
    let rows = compare(&built, &sets, &["single", "implicit", "fixed", "earray", "bt2"]);
    let sig = |name: &str, s: &str| {
        built
            .sigs
            .iter()
            .any(|x| x.1 == name && x.0 == s && &built.bytes[x.2..x.2 + 4] == s.as_bytes())
    };
    let bthd = built
        .sigs
        .iter()
        .find(|x| x.1 == "bt2" && x.0 == "BTHD")
        .map(|x| x.2)
        .unwrap();
    let depth = u16::from_le_bytes([built.bytes[bthd + 12], built.bytes[bthd + 13]]);
    let found = sig("fixed", "FAHD") && sig("earray", "EAHD") && sig("bt2", "BTHD") && depth == 2;
    println!(
        "B2: FAHD, EAHD, BTHD at their addresses and the B-tree's depth {depth} (2 registered): {}",
        row(found)
    );
    let ok = report("B2", &rows, 5) && found;
    assert!(ok);
}

#[test]
fn b3_filters_deflate_shuffle_fletcher32() {
    let mut rows = compare(&k0(), &k0_sets(), &["c"]);
    rows.extend(compare(
        &k2(),
        &k2_sets(),
        &["single_z", "fixed_z", "fixed_edge", "earray_z", "bt2_z"],
    ));
    let ok = report("B3", &rows, 6);
    assert!(ok);
}

#[test]
fn b4_hand_written_deflate_stream() {
    let built = k0();
    println!(
        "B4: {} chunk(s) of d deflated by the hand-written stream",
        built.hand.len()
    );
    let ok = report("B4", &compare(&built, &k0_sets(), &["d"]), 1) && built.hand.len() == 1;
    assert!(ok);
}

// ---------------------------------------------------------------------------------------------------------------------
// B6: refusals.

fn refusal(id: &str, x: Set, words: &[&str]) -> bool {
    let name = x.name;
    let built = write(2, &[x]);
    let f = match File::from_bytes(built.bytes) {
        Ok(f) => f,
        Err(e) => {
            println!("B6: {id}: the file does not open: {e}: MISSED");
            return false;
        }
    };
    let o = match f.object(&format!("/{name}")) {
        Ok(o) => o,
        Err(e) => {
            println!("B6: {id}: the object does not open: {e}: MISSED");
            return false;
        }
    };
    match o.read() {
        Ok(_) => {
            println!("B6: {id}: read without an error: MISSED");
            false
        }
        Err(e) => {
            let t = e.to_string();
            let ok = words.iter().all(|w| t.contains(w));
            println!("B6: {id}: opened, object found, read refused: {t}: {}", row(ok));
            ok
        }
    }
}

#[test]
fn b6_refusals_at_the_point_they_happen() {
    let i4 = || int(4, true, false);
    let v = |n: u64| ints(n, 4, false, |k| k);
    let mut r = Vec::new();

    let mut x = Set::new("x", i4(), &[8], &[4], v(8), Ix::Fixed { page_bits: 10, w: 4 }).with_filters(2, &[32000]);
    x.undefined_index = true;
    r.push(refusal(
        "R1 filter 32000, no chunk allocated",
        x,
        &["filter 32000", "IV.A.2.l"],
    ));

    let mut x = Set::new(
        "x",
        i4(),
        &[8],
        &[4],
        v(8),
        Ix::Bt2 {
            node: 512,
            w: 4,
            kind: 11,
        },
    )
    .with_filters(1, &[4]);
    x.undefined_index = true;
    r.push(refusal("R2 szip (4)", x, &["filter 4 ", "IV.A.2.l"]));

    let mut x = Set::new("x", i4(), &[12], &[4], v(12), Ix::V1 { layout: 3, per_leaf: 4 });
    x.skip = vec![1];
    r.push(refusal("R3 an unallocated chunk", x, &["IV.A.2.f", "ADR 1212"]));

    let mut x = Set::new("x", i4(), &[8], &[4], v(8), Ix::Fixed { page_bits: 10, w: 4 }).with_filters(2, &[FLETCHER32]);
    x.bad_fletcher = true;
    r.push(refusal("R4 a Fletcher-32 mismatch", x, &["Fletcher-32", "IV.A.2.l"]));

    let mut x = Set::new("x", i4(), &[8], &[4], v(8), Ix::Implicit).with_filters(2, &[DEFLATE]);
    x.undefined_index = true;
    r.push(refusal("R5 a filtered implicit index", x, &["VII.B"]));

    let x = Set::new("x", i4(), &[12], &[4], v(12), Ix::Fixed { page_bits: 1, w: 0 });
    r.push(refusal("R6 a paged fixed array", x, &["VII.C", "paged"]));

    let x = Set::new(
        "x",
        i4(),
        &[8],
        &[4],
        v(8),
        Ix::Extensible {
            elmts: 4,
            w: 0,
            spare: 0,
            data_blocks: 1,
        },
    );
    r.push(refusal(
        "R7 an extensible array with a data block",
        x,
        &["VII.D", "data block"],
    ));

    let x = Set::new(
        "x",
        i4(),
        &[8],
        &[4],
        v(8),
        Ix::Bt2 {
            node: 512,
            w: 0,
            kind: 5,
        },
    );
    r.push(refusal("R8 a version 2 B-tree of type 5", x, &["III.A.2", "type 5"]));

    let mut x = Set::new("x", i4(), &[8], &[8], v(8), Ix::Single);
    x.bad_elem = true;
    r.push(refusal(
        "R9 the last layout size not the element size",
        x,
        &["IV.A.2.i", "element size"],
    ));

    let mut x = Set::new("x", i4(), &[8], &[8], v(8), Ix::Single).with_filters(2, &[DEFLATE]);
    x.flags = 2;
    x.bad_zlib = true;
    r.push(refusal("R10 a deflate stream failing FCHECK", x, &["RFC 1950"]));

    let n = r.iter().filter(|&&b| b).count();
    println!(
        "B6: {n} of 10 refusals at read with the named words (limit 10): {}",
        row(n == 10)
    );
    assert_eq!(n, 10);
}

// ---------------------------------------------------------------------------------------------------------------------
// N3, N4: truncation and corruption, the root header written early.

/// Open, walk the root group and read every data set.
fn walk(b: &[u8]) -> rcfd_core::Result<usize> {
    let f = File::from_bytes(b.to_vec())?;
    let root = f.root()?;
    let mut n = 0;
    for name in root.children()? {
        n += root.child(&name)?.read()?.bytes().len();
    }
    Ok(n)
}

fn guarded(b: &[u8]) -> Option<bool> {
    catch_unwind(AssertUnwindSafe(|| walk(b).is_ok())).ok()
}

/// A prefix whose end-of-file address says its length (as ADR 1211 Amendment 1): superblock 0 at byte 40; superblock 2
/// at byte 28 with the superblock's checksum at 44 written again.
fn with_eof(b: &[u8], len: usize, v2: bool) -> Vec<u8> {
    let mut p = b[..len].to_vec();
    let (at, end) = if v2 { (28, 48) } else { (40, 96) };
    if len >= end {
        p[at..at + 8].copy_from_slice(&(len as u64).to_le_bytes());
        if v2 {
            let sum = lookup3(&p[..44], 0);
            p[44..48].copy_from_slice(&sum.to_le_bytes());
        }
    }
    p
}

#[test]
fn n3_truncation_with_the_root_header_written_early() {
    let hook = std::panic::take_hook();
    std::panic::set_hook(Box::new(|_| {}));
    let mut facts = true;
    let (mut n, mut panics, mut oks) = (0, 0, 0);
    let (mut n_e, mut panics_e, mut oks_e) = (0, 0, 0);
    for (name, built, v2) in [("K0", k0(), false), ("K2", k2(), true)] {
        let b = &built.bytes;
        let f = built.root < built.first_chunk && b.len() - built.chunk_end < 8 && walk(b).is_ok();
        println!(
            "N3: {name}: {} bytes, root header at {}, chunks from {} to {}, reads whole: {}",
            b.len(),
            built.root,
            built.first_chunk,
            built.chunk_end,
            row(f)
        );
        facts &= f;
        for len in 0..b.len() {
            n += 1;
            match guarded(&b[..len]) {
                None => panics += 1,
                Some(true) => oks += 1,
                Some(false) => {}
            }
            n_e += 1;
            match guarded(&with_eof(b, len, v2)) {
                None => panics_e += 1,
                Some(true) if len < built.chunk_end => oks_e += 1,
                _ => {}
            }
        }
    }
    std::panic::set_hook(hook);
    let ok = facts && panics == 0 && oks == 0 && panics_e == 0 && oks_e == 0;
    println!(
        "N3: {n} prefixes, {panics} panics, {oks} read without an error (limits 0, 0); {n_e} with the end-of-file address \
         set, {panics_e} panics, {oks_e} shorter than the chunk data's end read without an error (limits 0, 0): {}",
        row(ok)
    );
    assert!(ok);
}

#[test]
fn n4_corruption_with_the_root_header_written_early() {
    let hook = std::panic::take_hook();
    std::panic::set_hook(Box::new(|_| {}));
    let (mut n, mut panics, mut guarded_n, mut missed) = (0, 0, 0, 0);
    for built in [k0(), k2()] {
        for i in 0..built.bytes.len() {
            let mut b = built.bytes.clone();
            b[i] ^= 0xff;
            n += 1;
            let r = guarded(&b);
            if r.is_none() {
                panics += 1;
            }
            let inside = |rs: &[(usize, usize)]| rs.iter().any(|&(s, e)| (s..e).contains(&i));
            if inside(&built.checksummed) || inside(&built.fletcher) {
                guarded_n += 1;
                if r != Some(false) {
                    missed += 1;
                }
            }
        }
    }
    std::panic::set_hook(hook);
    let ok = panics == 0 && missed == 0 && guarded_n > 0;
    println!(
        "N4: {n} corrupted files, {panics} panics (limit 0); {guarded_n} inversions inside checksummed blocks or \
         Fletcher-32 chunks, {missed} not an error (limit 0): {}",
        row(ok)
    );
    assert!(ok);
}

// ---------------------------------------------------------------------------------------------------------------------
// S3: the builder against the specifications' fixed values.

#[test]
fn s3_builder_bytes_match_the_specifications() {
    let mut fails = Vec::new();
    let (b0, b2) = (k0(), k2());
    for built in [&b0, &b2] {
        for (sig, set, at) in &built.sigs {
            if &built.bytes[*at..*at + 4] != sig.as_bytes() {
                fails.push(format!("{set}: {sig} not at {at}"));
            }
            if *sig == "TREE" && built.bytes[at + 4] != 1 {
                fails.push(format!("{set}: TREE node type {} (1)", built.bytes[at + 4]));
            }
        }
    }
    let mut kinds: Vec<&str> = b0.sigs.iter().chain(&b2.sigs).map(|s| s.0).collect();
    kinds.sort();
    kinds.dedup();
    if kinds != ["BTHD", "BTIN", "BTLF", "EAHD", "EAIB", "FADB", "FAHD", "TREE"] {
        fails.push(format!("signatures written {kinds:?}"));
    }
    let header_ok =
        |z: &[u8]| z[0] & 0x0f == 8 && z[0] >> 4 <= 7 && (u32::from(z[0]) * 256 + u32::from(z[1])) % 31 == 0;
    let original: Vec<u8> = k0_sets().into_iter().find(|x| x.name == "d").unwrap().full;
    for z in &b0.hand {
        let len = u16::from_le_bytes([z[3], z[4]]);
        let nlen = u16::from_le_bytes([z[5], z[6]]);
        let ok = z[0] == 0x78 && header_ok(z) && z[2] == 0x01 && nlen == !len && usize::from(len) == original.len();
        if !ok {
            fails.push(format!("hand stream header {:02x?}", &z[..7]));
        }
        match miniz_oxide::inflate::decompress_to_vec_zlib(z) {
            Ok(v) if v == original => {}
            other => fails.push(format!(
                "hand stream not decoded by the crate to the original: {:?}",
                other.map(|v| v.len())
            )),
        }
    }
    let made = b0.made.iter().chain(&b2.made).filter(|z| !header_ok(z)).count();
    if made > 0 {
        fails.push(format!("{made} crate-made streams fail the RFC 1950 header check"));
    }
    let n = b0.sigs.len() + b2.sigs.len() + b0.hand.len() + b0.made.len() + b2.made.len();
    for f in &fails {
        println!("S3: {f}");
    }
    println!(
        "S3: {n} structures and streams checked, {} differences (limit 0): {}",
        fails.len(),
        row(fails.is_empty())
    );
    assert!(fails.is_empty() && !b0.hand.is_empty());
}
