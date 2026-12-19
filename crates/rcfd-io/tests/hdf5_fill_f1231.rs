//! ADR 1239, F-1231: the HDF5 reader gives the fill value of an unallocated chunk.
//!
//! Rows F1 to F5 and N5 of the registration. The fixtures are written by ADR 1212's builder `hdf5_support/chunked.rs`;
//! the fill value messages are written here byte by byte from the HDF5 File Format Specification Version 3.0, sections
//! IV.A.2.e and IV.A.2.f. The expected value of every data set is made here: the whole array from its formula, with
//! the elements of the chunks left out replaced by the fill value or by zeros, the chunk of an element found by the
//! chunk index of VII.B. The reader takes no part in it. Each test prints its numbers and `met` or `MISSED` before its
//! one assertion.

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
        let mut e = f(k).to_le_bytes()[..size].to_vec();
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

fn int(size: u32, signed: bool, be: bool) -> Dtype {
    Dtype::int(size, signed, be)
}

// ---------------------------------------------------------------------------------------------------------------------
// The fill value messages, from the specification.

/// A header message: its type and its data.
type Message = (u16, Vec<u8>);

/// "Size (4 bytes)" and the "Fill Value" (IV.A.2.e, IV.A.2.f); nothing where the fields are absent.
fn sized(v: Option<&[u8]>) -> Vec<u8> {
    v.map_or(Vec::new(), |v| [&(v.len() as u32).to_le_bytes()[..], v].concat())
}

/// The old fill value message (IV.A.2.e, type 0x0004): Size, the value.
fn old(v: &[u8]) -> Message {
    (0x04, sized(Some(v)))
}

/// The fill value message (IV.A.2.f, type 0x0005), versions 1 and 2: Version, Space Allocation Time (2, late), Fill
/// Value Write Time (0), Fill Value Defined; then Size and the value where `v` gives them.
fn new12(version: u8, defined: u8, v: Option<&[u8]>) -> Message {
    (0x05, [&[version, 2, 0, defined][..], &sized(v)[..]].concat())
}

/// The fill value message, version 3: Version, Flags (bits 0-1 the allocation time, 2-3 the write time, 4 undefined,
/// 5 defined); then Size and the value where `v` gives them.
fn new3(flags: u8, v: Option<&[u8]>) -> Message {
    (0x05, [&[3, flags][..], &sized(v)[..]].concat())
}

/// A data set, the chunks it leaves out, its extra header messages and the fill value its unallocated chunks read as
/// (None: zeros).
struct Case {
    set: Set,
    fill: Option<Vec<u8>>,
}

fn case(mut set: Set, skip: &[u64], extra: Vec<Message>, fill: Option<&[u8]>) -> Case {
    set.skip = skip.to_vec();
    set.extra = extra;
    Case {
        set,
        fill: fill.map(<[u8]>::to_vec),
    }
}

/// The same with the index address undefined: no chunk at all.
fn undefined(set: Set, extra: Vec<Message>, fill: Option<&[u8]>) -> Case {
    let mut c = case(set, &[], extra, fill);
    c.set.undefined_index = true;
    c
}

/// The whole array with every element of a chunk left out replaced by the fill value or zeros. The chunk index of an
/// element at coordinates c is that of VII.B over the scaled coordinates c[d] / chunk[d], the last dimension fastest.
fn expected(c: &Case) -> Vec<u8> {
    let x = &c.set;
    let e = x.dt.size();
    let rank = x.shape.len();
    let grid: Vec<u64> = (0..rank).map(|d| x.shape[d].div_ceil(x.chunk[d])).collect();
    let zeros = vec![0u8; e];
    let fill = c.fill.as_deref().unwrap_or(&zeros);
    let mut out = x.full.clone();
    for k in 0..x.shape.iter().product::<u64>() {
        let (mut r, mut index, mut scale) = (k, 0, 1);
        for d in (0..rank).rev() {
            index += (r % x.shape[d]) / x.chunk[d] * scale;
            scale *= grid[d];
            r /= x.shape[d];
        }
        if x.undefined_index || x.skip.contains(&index) {
            out[k as usize * e..][..e].copy_from_slice(fill);
        }
    }
    out
}

fn sets(cases: &[Case]) -> Vec<Set> {
    cases.iter().map(|c| c.set.clone()).collect()
}

/// `read()` of every data set of the cases against its expected array; prints each and gives the number equal.
fn compare(id: &str, built: &Built, cases: &[Case]) -> usize {
    let f = File::from_bytes(built.bytes.clone()).expect("the fixture opens");
    let mut equal = 0;
    for c in cases {
        let x = &c.set;
        let want = expected(c);
        let changed = want != x.full;
        let r = match f.object(&format!("/{}", x.name)).and_then(|o| o.read()) {
            Ok(v) if v.bytes() == want.as_slice() && v.shape() == x.shape.as_slice() => {
                equal += 1;
                "equal".to_string()
            }
            Ok(v) => format!("DIFFERENT ({} bytes, shape {:?})", v.bytes().len(), v.shape()),
            Err(e) => format!("ERROR {e}"),
        };
        println!(
            "{id}: {}: {r} (the expected array differs from the whole one: {changed})",
            x.name
        );
    }
    println!(
        "{id}: {equal} of {} data sets equal: {}",
        cases.len(),
        row(equal == cases.len())
    );
    equal
}

// ---------------------------------------------------------------------------------------------------------------------
// The fixtures.

/// F0: superblock 0, version 1 headers, layout versions 1 to 3 and the version 1 B-tree.
fn f0() -> Vec<Case> {
    let v1 = |layout| Ix::V1 { layout, per_leaf: 4 };
    let a = (-7i32).to_le_bytes();
    let b = 2.5f64.to_le_bytes();
    let c = (-2i64).to_be_bytes();
    vec![
        case(
            Set::new(
                "v1a",
                int(4, true, false),
                &[5, 7],
                &[2, 3],
                ints(35, 4, false, |k| k * 37 - 500),
                v1(3),
            ),
            &[1, 4, 8],
            vec![new12(2, 1, Some(&a))],
            Some(&a),
        ),
        case(
            Set::new(
                "v1b",
                Dtype::ieee(8, false),
                &[6],
                &[4],
                f64s(6, |k| k * 0.25 - 1.5),
                v1(1),
            ),
            &[0],
            vec![old(&b)],
            Some(&b),
        ),
        case(
            Set::new(
                "v1c",
                int(8, true, true),
                &[10],
                &[4],
                ints(10, 8, true, |k| k * 1_000_000_007 - 3),
                v1(2),
            )
            .with_filters(1, &[SHUFFLE, DEFLATE, FLETCHER32]),
            &[1],
            vec![new12(1, 1, Some(&c))],
            Some(&c),
        ),
        case(
            Set::new(
                "v1none",
                int(2, false, false),
                &[3, 4],
                &[3, 4],
                ints(12, 2, false, |k| k * 1000 + 7),
                v1(3),
            ),
            &[0],
            vec![],
            None,
        ),
        // the data set of ADR 1212's refusal R3
        case(
            Set::new("r3", int(4, true, false), &[12], &[4], ints(12, 4, false, |k| k), v1(3)),
            &[1],
            vec![],
            None,
        ),
    ]
}

/// F2: superblock 2, version 2 headers, layout version 4 with every index.
fn f2() -> Vec<Case> {
    let d3 = |v: &[u8]| vec![new3(0x22, Some(v))];
    let fixed = |w| Ix::Fixed { page_bits: 10, w };
    let earray = Ix::Extensible {
        elmts: 4,
        w: 0,
        spare: 3,
        data_blocks: 0,
    };
    let bt2 = |node, w, kind| Ix::Bt2 { node, w, kind };
    let u32s = |n| ints(n, 4, false, |k| k * 65537);

    let v = 1.5f32.to_le_bytes();
    let single = Set::new(
        "single",
        Dtype::ieee(4, false),
        &[3, 4],
        &[3, 4],
        (0..12).flat_map(|k| (k as f32 * 0.5 - 2.0).to_le_bytes()).collect(),
        Ix::Single,
    );
    let mut out = vec![case(single, &[0], d3(&v), Some(&v))];

    let v = 77i32.to_le_bytes();
    let mut x = Set::new(
        "single_z",
        int(4, true, false),
        &[8],
        &[8],
        ints(8, 4, false, |k| k * k - 9),
        Ix::Single,
    )
    .with_filters(2, &[DEFLATE]);
    x.flags = 2;
    out.push(case(x, &[0], d3(&v), Some(&v)));

    let x = Set::new(
        "implicit",
        int(1, false, false),
        &[5, 4],
        &[2, 4],
        ints(20, 1, false, |k| k * 3 + 1),
        Ix::Implicit,
    );
    out.push(undefined(x, d3(&[0xAB]), Some(&[0xAB])));

    let v = (-3i16).to_le_bytes();
    let mut x = Set::new(
        "fixed",
        int(2, true, false),
        &[5, 3, 7],
        &[2, 2, 4],
        ints(105, 2, false, |k| k * 7 - 300),
        fixed(0),
    );
    x.enc = 2;
    out.push(case(x, &[0, 5, 11], vec![new12(2, 1, Some(&v))], Some(&v)));

    let v = 0.125f64.to_le_bytes();
    let x = Set::new(
        "fixed_z",
        Dtype::ieee(8, false),
        &[9],
        &[4],
        f64s(9, |k| k / 3.0),
        fixed(4),
    )
    .with_filters(2, &[SHUFFLE, DEFLATE, FLETCHER32]);
    out.push(case(x, &[2], d3(&v), Some(&v)));

    let v = 0xDEAD_BEEF_u32.to_le_bytes();
    let x = Set::new("fixed_undef", int(4, false, false), &[10], &[4], u32s(10), fixed(0));
    out.push(undefined(x, d3(&v), Some(&v)));

    let v = 9i32.to_le_bytes();
    let x = Set::new(
        "earray",
        int(4, true, false),
        &[3, 4],
        &[1, 4],
        ints(12, 4, false, |k| 1000 - k * 11),
        earray.clone(),
    );
    out.push(case(x, &[1], d3(&v), Some(&v)));

    let x = Set::new(
        "earray_undef",
        int(1, false, false),
        &[2, 10],
        &[1, 10],
        ints(20, 1, false, |k| k * 11),
        earray,
    );
    out.push(undefined(x, vec![], None));

    let v = 0x0102_0304_u32.to_le_bytes();
    let mut x = Set::new("bt2", int(4, false, false), &[6, 6], &[2, 2], u32s(36), bt2(64, 0, 10));
    x.enc = 8;
    out.push(case(x, &[0, 4, 8], d3(&v), Some(&v)));

    let v = (-1i16).to_le_bytes();
    let x = Set::new(
        "bt2_z",
        int(2, true, false),
        &[4, 6],
        &[2, 2],
        ints(24, 2, false, |k| -1001 * k),
        bt2(512, 4, 11),
    )
    .with_filters(2, &[DEFLATE, FLETCHER32]);
    out.push(case(x, &[3], d3(&v), Some(&v)));

    let x = Set::new(
        "bt2_undef",
        int(4, false, false),
        &[6, 6],
        &[2, 2],
        u32s(36),
        bt2(64, 0, 10),
    );
    out.push(undefined(x, vec![new12(2, 0, None)], None));
    out
}

/// An i32 data set of shape [8] in two chunks under an unpaged fixed array.
fn small(name: &'static str) -> Set {
    Set::new(
        name,
        int(4, true, false),
        &[8],
        &[4],
        ints(8, 4, false, |k| k * 3 + 1),
        Ix::Fixed { page_bits: 10, w: 0 },
    )
}

/// FM: every form of the fill value message, the second chunk left out.
fn fm() -> Vec<Case> {
    let v = &0x1122_3344_u32.to_le_bytes()[..];
    let w = &0x5566_7788_u32.to_le_bytes()[..];
    let m = |name, extra, fill| case(small(name), &[1], extra, fill);
    vec![
        m("m_none", vec![], None),
        m("m_v1", vec![new12(1, 1, Some(v))], Some(v)),
        m("m_v1_size0", vec![new12(1, 1, Some(&[]))], None),
        m("m_v1_undef", vec![new12(1, 0, Some(v))], None),
        m("m_v2", vec![new12(2, 1, Some(v))], Some(v)),
        m("m_v2_undef", vec![new12(2, 0, None)], None),
        m("m_v3", vec![new3(0x22, Some(v))], Some(v)),
        m("m_v3_undef", vec![new3(0x12, None)], None),
        m("m_v3_default", vec![new3(0x02, None)], None),
        m("m_old", vec![old(v)], Some(v)),
        m("m_old_size0", vec![old(&[])], None),
        m("m_both", vec![old(w), new3(0x22, Some(v))], Some(v)),
        m("m_both_undef", vec![old(w), new12(2, 0, None)], None),
    ]
}

// ---------------------------------------------------------------------------------------------------------------------
// F1 to F3: the fill value under every index and in every form of the message.

#[test]
fn f1_version_1_btree_layouts_1_to_3() {
    let cases = f0();
    let built = write(0, &sets(&cases));
    let levels: Vec<u8> = built
        .sigs
        .iter()
        .filter(|s| s.1 == "v1a")
        .map(|s| built.bytes[s.2 + 5])
        .collect();
    println!("F1: the B-tree of v1a has nodes of levels {levels:?}");
    let ok = compare("F1", &built, &cases) == 5 && levels.contains(&1);
    assert!(ok);
}

#[test]
fn f2_layout_version_4_every_index() {
    let cases = f2();
    assert_eq!(compare("F2", &write(2, &sets(&cases)), &cases), 11);
}

#[test]
fn f3_every_form_of_the_fill_value_message() {
    let cases = fm();
    assert_eq!(compare("F3", &write(2, &sets(&cases)), &cases), 13);
}

// ---------------------------------------------------------------------------------------------------------------------
// F4, F5: refusals, and the message left unread where no chunk is missing.

fn refusal(id: &str, x: Set, words: &[&str]) -> bool {
    let name = x.name;
    let built = write(2, &[x]);
    let f = match File::from_bytes(built.bytes) {
        Ok(f) => f,
        Err(e) => {
            println!("F4: {id}: the file does not open: {e}: MISSED");
            return false;
        }
    };
    let o = match f.object(&format!("/{name}")) {
        Ok(o) => o,
        Err(e) => {
            println!("F4: {id}: the object does not open: {e}: MISSED");
            return false;
        }
    };
    match o.read() {
        Ok(_) => {
            println!("F4: {id}: read without an error: MISSED");
            false
        }
        Err(e) => {
            let t = e.to_string();
            let ok = words.iter().all(|w| t.contains(w));
            println!("F4: {id}: opened, object found, read refused: {t}: {}", row(ok));
            ok
        }
    }
}

#[test]
fn f4_refusals_at_the_point_they_happen() {
    let v = &0x1122_3344_u32.to_le_bytes()[..];
    let x = |extra| case(small("x"), &[1], extra, None).set;
    let mut r = vec![
        refusal(
            "X1 a fill value of 2 bytes for elements of 4",
            x(vec![new3(0x22, Some(&v[..2]))]),
            &["IV.A.2.f", "fill value of 2 bytes"],
        ),
        refusal(
            "X2 an old fill value of 8 bytes",
            x(vec![old(&[v, v].concat())]),
            &["IV.A.2.e", "fill value of 8 bytes"],
        ),
        refusal(
            "X3 version 0",
            x(vec![new12(0, 1, Some(v))]),
            &["IV.A.2.f", "version 0"],
        ),
        refusal(
            "X4 version 4",
            x(vec![new12(4, 1, Some(v))]),
            &["IV.A.2.f", "version 4"],
        ),
        refusal(
            "X5 flag bits 4 and 5",
            x(vec![new3(0x32, Some(v))]),
            &["IV.A.2.f", "both"],
        ),
        refusal(
            "X6 Fill Value Defined 2",
            x(vec![new12(2, 2, Some(v))]),
            &["IV.A.2.f", "Fill Value Defined 2"],
        ),
    ];
    // Size 4 and two bytes of value
    let short = (0x05, [&[3, 0x22][..], &4u32.to_le_bytes()[..], &v[..2]].concat());
    r.push(refusal(
        "X7 a message that ends inside its value",
        x(vec![short]),
        &["IV.A.2.f", "runs past its end"],
    ));
    let big = Set::new(
        "x",
        int(1, false, false),
        &[(1 << 30) + 1],
        &[1 << 20],
        Vec::new(),
        Ix::V1 { layout: 3, per_leaf: 4 },
    );
    r.push(refusal(
        "X8 2^30 + 1 bytes with no chunk",
        undefined(big, vec![], None).set,
        &["IV.A.2.f", "ADR 1239", "unallocated"],
    ));
    let n = r.iter().filter(|&&b| b).count();
    println!(
        "F4: {n} of 8 refusals at read with the named words (limit 8): {}",
        row(n == 8)
    );
    assert_eq!(n, 8);
}

#[test]
fn f5_the_message_is_not_read_when_every_chunk_is_allocated() {
    let v = &0x1122_3344_u32.to_le_bytes()[..];
    let cases = [case(small("x"), &[], vec![new12(4, 1, Some(v))], None)];
    assert_eq!(compare("F5", &write(2, &sets(&cases)), &cases), 1);
}

// ---------------------------------------------------------------------------------------------------------------------
// N5: truncation and corruption, as N3 and N4 of ADR 1212.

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
fn n5_truncation_and_corruption() {
    let hook = std::panic::take_hook();
    std::panic::set_hook(Box::new(|_| {}));
    let mut whole = true;
    let (mut n, mut panics, mut oks, mut oks_e) = (0, 0, 0, 0);
    let (mut inverted, mut guarded_n, mut missed) = (0, 0, 0);
    for (name, built, v2) in [
        ("F0", write(0, &sets(&f0())), false),
        ("F2", write(2, &sets(&f2())), true),
        ("FM", write(2, &sets(&fm())), true),
    ] {
        let b = &built.bytes;
        let w = walk(b).is_ok() && b.len() - built.chunk_end < 8;
        println!(
            "N5: {name}: {} bytes, chunks to {}, reads whole and ends with its chunks: {}",
            b.len(),
            built.chunk_end,
            row(w)
        );
        whole &= w;
        for len in 0..b.len() {
            n += 1;
            match guarded(&b[..len]) {
                None => panics += 1,
                Some(true) => oks += 1,
                Some(false) => {}
            }
            match guarded(&with_eof(b, len, v2)) {
                None => panics += 1,
                Some(true) if len < built.chunk_end => oks_e += 1,
                _ => {}
            }
        }
        for i in 0..b.len() {
            let mut c = b.clone();
            c[i] ^= 0xff;
            inverted += 1;
            let r = guarded(&c);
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
    let ok = whole && panics == 0 && oks == 0 && oks_e == 0 && missed == 0 && guarded_n > 0;
    println!(
        "N5: {n} prefixes twice (plain, end-of-file address set) and {inverted} inversions: {panics} panics (limit 0); \
         {oks} plain prefixes and {oks_e} end-of-file prefixes shorter than the chunks' end read without an error \
         (limits 0, 0); {guarded_n} inversions inside checksummed blocks or Fletcher-32 chunks, {missed} not an error \
         (limit 0): {}",
        row(ok)
    );
    assert!(ok);
}
