//! ADR 1345, F-1238: the HDF5 reader gives the fill value of unallocated contiguous storage.
//!
//! Rows C1 to C3, R1, A1 and N1 of the registration and Z1 of its amendment 1. The fixtures are written by ADR 1211's
//! builder `hdf5_support/mod.rs`;
//! the fill value messages are written here byte by byte from the HDF5 File Format Specification Version 3.0, sections
//! IV.A.2.e and IV.A.2.f. The expected array of a data set is the value's bytes once per element, or zeros, made here
//! without the reader. Each test prints its numbers and `met` or `MISSED` before its one assertion.

mod hdf5_support;

use hdf5_support::{lookup3, msg, write_tree, Data, Dtype, Group, Message, Node, Place, Sizes, Style, Written};
use rcfd_io::hdf5::File;
use std::panic::{catch_unwind, AssertUnwindSafe};

const S88: Sizes = Sizes { offsets: 8, lengths: 8 };
const S44: Sizes = Sizes { offsets: 4, lengths: 4 };

fn row(ok: bool) -> &'static str {
    if ok {
        "met"
    } else {
        "MISSED"
    }
}

// ---------------------------------------------------------------------------------------------------------------------
// The fill value messages, from the specification.

/// "Size (4 bytes)" and the "Fill Value" (IV.A.2.e, IV.A.2.f); nothing where the fields are absent.
fn sized(v: Option<&[u8]>) -> Vec<u8> {
    v.map_or(Vec::new(), |v| [&(v.len() as u32).to_le_bytes()[..], v].concat())
}

/// The old message (IV.A.2.e, type 0x0004): Size, the value.
fn old(v: &[u8]) -> Message {
    msg(0x04, sized(Some(v)))
}

/// The message (IV.A.2.f, type 0x0005), versions 1 and 2: Version, Space Allocation Time (2, late), Fill Value Write Time
/// (0), Fill Value Defined; then Size and the value where `v` gives them.
fn new12(version: u8, defined: u8, v: Option<&[u8]>) -> Message {
    msg(0x05, [&[version, 2, 0, defined][..], &sized(v)[..]].concat())
}

/// The message, version 3: Version, Flags (bits 0-1 the allocation time, 2-3 the write time, 4 undefined, 5 defined); then
/// Size and the value where `v` gives them.
fn new3(flags: u8, v: Option<&[u8]>) -> Message {
    msg(0x05, [&[3, flags][..], &sized(v)[..]].concat())
}

// ---------------------------------------------------------------------------------------------------------------------
// The fixtures.

/// A data set and the bytes it reads as.
struct Case {
    name: &'static str,
    data: Data,
    want: Vec<u8>,
}

/// A contiguous data set with an undefined address, which reads as `value` in every element (None: zeros). The builder
/// writes the full size into the layout message (versions 3 and 4) from bytes it stores nowhere.
fn unallocated(name: &'static str, dt: Dtype, shape: &[u64], extra: Vec<Message>, value: Option<&[u8]>) -> Case {
    let n = shape.iter().product::<u64>() as usize;
    let zeros = vec![0; dt.size()];
    let want = value.unwrap_or(&zeros).repeat(n);
    let mut data = Data::new(dt, shape.to_vec(), vec![0x5A; want.len()], Place::Unallocated);
    data.extra = extra;
    Case { name, data, want }
}

fn file(cases: &[Case], mut style: Style, layouts: &[u8]) -> Written {
    style.layouts = layouts.to_vec();
    let root = Group {
        children: cases
            .iter()
            .map(|c| (c.name.to_string(), Node::Data(c.data.clone())))
            .collect(),
        ..Group::default()
    };
    write_tree(&root, &style)
}

fn i32le() -> Dtype {
    Dtype::int(4, true, false)
}

/// G0: superblock 0, version 1 headers, layout version 2.
fn g0() -> (Vec<Case>, Written) {
    let a = (-7i32).to_le_bytes();
    let b = 2.5f64.to_le_bytes();
    let c = (-2i64).to_be_bytes();
    let s = 0.125f64.to_le_bytes();
    let stored: Vec<u8> = [5i16, -6, 7].iter().flat_map(|x| x.to_le_bytes()).collect();
    let cases = vec![
        unallocated("a", i32le(), &[5, 7], vec![new12(2, 1, Some(&a))], Some(&a)),
        unallocated("b", Dtype::ieee(8, false), &[6], vec![old(&b)], Some(&b)),
        unallocated(
            "c",
            Dtype::int(8, true, true),
            &[10],
            vec![new12(1, 1, Some(&c))],
            Some(&c),
        ),
        Case {
            name: "full",
            data: Data::new(Dtype::int(2, true, false), vec![3], stored.clone(), Place::Contiguous),
            want: stored,
        },
        unallocated("none", Dtype::int(2, false, false), &[3, 4], vec![], None),
        unallocated(
            "scalar",
            Dtype::ieee(8, false),
            &[],
            vec![new3(0x22, Some(&s))],
            Some(&s),
        ),
    ];
    let w = file(&cases, Style::old(0, S88), &[2]);
    (cases, w)
}

/// G2: superblock 2, version 2 headers, layout versions 3 and 4 in turn.
fn g2() -> (Vec<Case>, Written) {
    let d3 = |v: &[u8]| vec![new3(0x22, Some(v))];
    let f = 1.5f32.to_le_bytes();
    let nine = 9i32.to_le_bytes();
    let five = 5i32.to_le_bytes();
    let string = Dtype::Str {
        size: 3,
        pad: 1,
        utf8: false,
    };
    let mut size0 = unallocated("size0", i32le(), &[8], d3(&nine), Some(&nine));
    size0.data.raw.clear();
    let cases = vec![
        unallocated("f3", Dtype::ieee(4, false), &[3, 4], d3(&f), Some(&f)),
        unallocated("b4", Dtype::int(1, false, false), &[5, 4], d3(&[0xAB]), Some(&[0xAB])),
        unallocated("s3", string, &[4], d3(b"abc"), Some(b"abc")),
        unallocated("u4", Dtype::int(4, false, false), &[10], vec![new12(2, 0, None)], None),
        size0,
        unallocated("zero", i32le(), &[0, 3], d3(&five), Some(&five)),
    ];
    let w = file(&cases, Style::new(2, S88), &[3, 4]);
    (cases, w)
}

/// G4: superblock 2, offsets and lengths of 4 bytes (the undefined address is 0xffffffff).
fn g4() -> (Vec<Case>, Written) {
    let h = (-3i16).to_le_bytes();
    let d = 1.25f64.to_be_bytes();
    let cases = vec![
        unallocated(
            "h3",
            Dtype::int(2, true, false),
            &[2, 3],
            vec![new3(0x22, Some(&h))],
            Some(&h),
        ),
        unallocated("d4", Dtype::ieee(8, true), &[3], vec![old(&d)], Some(&d)),
    ];
    let w = file(&cases, Style::new(2, S44), &[3, 4]);
    (cases, w)
}

/// GM: every form of the fill value message (the thirteen of ADR 1239's FM), layout version 4.
fn gm() -> (Vec<Case>, Written) {
    let v = &0x1122_3344_u32.to_le_bytes()[..];
    let w = &0x5566_7788_u32.to_le_bytes()[..];
    let m = |name, extra, value| unallocated(name, i32le(), &[8], extra, value);
    let cases = vec![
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
    ];
    let file = file(&cases, Style::new(2, S88), &[4]);
    (cases, file)
}

/// `read()` of every data set against its expected bytes and shape; prints each and gives the number equal.
fn compare(id: &str, (cases, built): &(Vec<Case>, Written)) -> usize {
    let f = File::from_bytes(built.bytes.clone()).expect("the fixture opens");
    let mut equal = 0;
    for c in cases {
        let r = match f.object(&format!("/{}", c.name)).and_then(|o| o.read()) {
            Ok(v) if v.bytes() == c.want.as_slice() && v.shape() == c.data.shape.as_slice() => {
                equal += 1;
                "equal".to_string()
            }
            Ok(v) => format!("DIFFERENT ({} bytes, shape {:?})", v.bytes().len(), v.shape()),
            Err(e) => format!("ERROR {e}"),
        };
        println!("{id}: {}: {r} ({} bytes expected)", c.name, c.want.len());
    }
    equal
}

// ---------------------------------------------------------------------------------------------------------------------
// C1 to C3.

#[test]
fn c1_layouts_2_to_4_and_both_address_sizes() {
    let n = compare("C1 G0", &g0()) + compare("C1 G2", &g2()) + compare("C1 G4", &g4());
    println!("C1: {n} of 14 data sets equal (limit 14): {}", row(n == 14));
    assert_eq!(n, 14);
}

#[test]
fn c2_every_form_of_the_message() {
    let n = compare("C2", &gm());
    println!("C2: {n} of 13 data sets equal (limit 13): {}", row(n == 13));
    assert_eq!(n, 13);
}

/// A u8 data set of `n` elements without storage; the layout message says size 0, so that the fixture holds no array.
fn bytes_of(n: u64, extra: Vec<Message>) -> Data {
    let mut d = Data::new(Dtype::int(1, false, false), vec![n], Vec::new(), Place::Unallocated);
    d.extra = extra;
    d
}

#[test]
fn c3_the_bound_is_inclusive() {
    let r = read(bytes_of(1 << 30, vec![]), Style::new(2, S88), 4);
    let got = r.map(|b| (b.len(), b[0], b[b.len() / 2], b[b.len() - 1]));
    let ok = got == Ok((1 << 30, 0, 0, 0));
    println!(
        "C3: length, first, middle and last byte {got:?} (limit 2^30, 0, 0, 0): {}",
        row(ok)
    );
    assert!(ok);
}

// ---------------------------------------------------------------------------------------------------------------------
// R1, A1: the negative controls.

/// The bytes of the one data set `d` of a file of this style, or the text of the error of its `read()`.
fn read(d: Data, mut style: Style, layout: u8) -> Result<Vec<u8>, String> {
    style.layouts = vec![layout];
    let root = Group {
        children: vec![("d".into(), Node::Data(d))],
        ..Group::default()
    };
    let f = File::from_bytes(write_tree(&root, &style).bytes).expect("the fixture opens");
    let o = f.object("/d").expect("the object is found");
    o.read().map(|v| v.bytes().to_vec()).map_err(|e| e.to_string())
}

#[test]
fn r1_refusals_at_the_point_they_happen() {
    let v = &0x1122_3344_u32.to_le_bytes()[..];
    let x = |extra| unallocated("d", i32le(), &[8], extra, None).data;
    let new = |d| read(d, Style::new(2, S88), 3);
    let rows = [
        (
            "X1 a value of 2 bytes for elements of 4",
            new(x(vec![new3(0x22, Some(&v[..2]))])),
            vec!["IV.A.2.f", "fill value of 2 bytes"],
        ),
        (
            "X2 an old value of 8 bytes",
            new(x(vec![old(&[v, v].concat())])),
            vec!["IV.A.2.e", "fill value of 8 bytes"],
        ),
        (
            "X3 message version 4",
            new(x(vec![new12(4, 1, Some(v))])),
            vec!["IV.A.2.f", "version 4"],
        ),
        (
            "X4 2^30 + 1 bytes",
            new(bytes_of((1 << 30) + 1, vec![new12(4, 1, Some(v))])),
            vec!["IV.A.2.f", "ADR 1239", "unallocated"],
        ),
        (
            "X5 layout version 1",
            read(x(vec![new12(2, 1, Some(v))]), Style::old(0, S88), 1),
            vec!["IV.A.2.i", "version 1"],
        ),
        (
            "X6 external files",
            new(x(vec![msg(0x07, vec![1, 0, 0, 0])])),
            vec!["IV.A.2.h"],
        ),
    ];
    let mut n = 0;
    for (what, r, words) in &rows {
        let ok = r.as_ref().is_err_and(|e| words.iter().all(|w| e.contains(w)));
        n += usize::from(ok);
        println!(
            "R1: {what}: {}: {}",
            r.as_ref().err().map_or("read without an error", String::as_str),
            row(ok)
        );
    }
    println!("R1: {n} of 6 refused with the named words (limit 6): {}", row(n == 6));
    assert_eq!(n, 6);
}

#[test]
fn a1_allocated_storage_does_not_read_the_message() {
    let stored: Vec<u8> = (0..8i32).flat_map(|k| (k * 3 + 1).to_le_bytes()).collect();
    let bad = || vec![new12(4, 1, Some(&stored[..4]))];
    let mut equal = 0;
    for (layout, place) in [
        (1, Place::Contiguous),
        (2, Place::Contiguous),
        (3, Place::Contiguous),
        (4, Place::Contiguous),
        (3, Place::Compact),
    ] {
        let mut d = Data::new(i32le(), vec![8], stored.clone(), place);
        d.extra = bad();
        let style = if layout < 3 {
            Style::old(0, S88)
        } else {
            Style::new(2, S88)
        };
        let r = read(d, style, layout);
        let ok = r.as_ref() == Ok(&stored);
        equal += usize::from(ok);
        println!(
            "A1: layout {layout}, {place:?}: {}: {}",
            r.err().unwrap_or_else(|| "read".into()),
            row(ok)
        );
    }
    let short = Data::new(i32le(), vec![8], stored[..28].to_vec(), Place::Contiguous);
    let e = read(short, Style::new(2, S88), 3).err().unwrap_or_default();
    let refused = e.contains("holds fewer");
    println!("A1: allocated storage of 28 bytes for 32: {e:?}: {}", row(refused));
    println!(
        "A1: {equal} of 5 equal (limit 5), the short one refused: {}",
        row(equal == 5 && refused)
    );
    assert!(equal == 5 && refused);
}

#[test]
fn z1_a_datatype_of_size_0_is_refused() {
    let string = Dtype::Str {
        size: 0,
        pad: 0,
        utf8: false,
    };
    let (mut refused, mut panics) = (0, 0);
    for (what, dt) in [
        ("fixed-point", Dtype::int(0, true, false)),
        ("floating-point", Dtype::ieee(0, false)),
        ("string", string),
    ] {
        for value in [&[][..], &[1, 2, 3, 4]] {
            let mut d = Data::new(dt.clone(), vec![8], Vec::new(), Place::Unallocated);
            d.extra = vec![new3(0x22, Some(value))];
            let r = catch_unwind(AssertUnwindSafe(|| read(d, Style::new(2, S88), 3)));
            panics += usize::from(r.is_err());
            let ok = matches!(&r, Ok(Err(e)) if e.contains("IV.A.2.d"));
            refused += usize::from(ok);
            println!("Z1: {what}, a value of {} bytes: {r:?}: {}", value.len(), row(ok));
        }
    }
    println!(
        "Z1: {refused} of 6 refused (limit 6), {panics} panics (limit 0): {}",
        row(refused == 6 && panics == 0)
    );
    assert!(refused == 6 && panics == 0);
}

// ---------------------------------------------------------------------------------------------------------------------
// N1: truncation and corruption, as N5 of ADR 1239.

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

/// A prefix whose end-of-file address says its length: superblock 0 at byte 40; superblock 2 at byte 28 with the
/// superblock's checksum at 44 written again.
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
fn n1_truncation_and_corruption() {
    let hook = std::panic::take_hook();
    std::panic::set_hook(Box::new(|_| {}));
    let mut whole = true;
    let (mut n, mut panics, mut oks, mut oks_e) = (0, 0, 0, 0);
    let (mut inverted, mut checked, mut missed) = (0, 0, 0);
    for (name, built, v2) in [("G0", g0().1, false), ("G2", g2().1, true), ("GM", gm().1, true)] {
        let b = &built.bytes;
        let w = walk(b).is_ok();
        println!("N1: {name}: {} bytes, reads whole: {}", b.len(), row(w));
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
                Some(true) if len + 8 <= b.len() => oks_e += 1,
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
            if built.checksummed.iter().any(|&(s, e)| (s..e).contains(&i)) {
                checked += 1;
                if r != Some(false) {
                    missed += 1;
                }
            }
        }
    }
    std::panic::set_hook(hook);
    let ok = whole && panics == 0 && oks == 0 && oks_e == 0 && missed == 0 && checked > 0;
    println!(
        "N1: {n} prefixes twice (plain, end-of-file address set) and {inverted} inversions: {panics} panics (limit 0); \
         {oks} plain prefixes and {oks_e} end-of-file prefixes at least 8 bytes short read without an error (limits 0, \
         0); {checked} inversions inside checksummed blocks, {missed} not an error (limit 0): {}",
        row(ok)
    );
    assert!(ok);
}
