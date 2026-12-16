//! ADR 1211, F-014: the read-only HDF5 reader, core (part A of ADR 1210).
//!
//! Rows C1 to C8, N1, N2 and S1 of the registration (S2 is the unit test `hdf5::tests::lookup3_self_test`). The fixtures
//! are written byte by byte by `hdf5_support` from the HDF5 File Format Specification Version 3.0; the expected results
//! are printed from the fixtures' descriptions here, not from the reader. Each test prints its numbers and `met` or
//! `MISSED` before its one assertion.

mod hdf5_support;

use hdf5_support::{
    lookup3, write_tree, Attr, Data, Dtype, Group, Message, Node, Place, Sizes, Style, Written, SIGNATURE, V2,
};
use rcfd_io::hdf5::{Datatype, File, Object, Value};
use std::fmt::Write as _;
use std::panic::{catch_unwind, AssertUnwindSafe};

fn row(ok: bool) -> &'static str {
    if ok {
        "met"
    } else {
        "MISSED"
    }
}

// ---------------------------------------------------------------------------------------------------------------------
// The tree T: its description, with the values every element must read as.

#[derive(Clone)]
enum Vals {
    /// Integers; a value outside i64 makes the whole data set's `to_i64` an error.
    I(Vec<i128>),
    F(Vec<f64>),
    S(Vec<&'static str>),
}

#[derive(Clone)]
struct TA {
    name: &'static str,
    dt: Dtype,
    shape: Vec<u64>,
    raw: Vec<u8>,
    vals: Vals,
}

#[derive(Clone)]
enum T {
    G {
        attrs: Vec<TA>,
        kids: Vec<(&'static str, T)>,
        soft: Vec<(&'static str, &'static str)>,
        split: Option<usize>,
    },
    D {
        v: TA,
        place: Place,
        attrs: Vec<TA>,
    },
}

/// Little- or big-endian bytes of integers of `size` bytes (two's complement, the low bytes).
fn int_raw(vals: &[i128], size: usize, be: bool) -> Vec<u8> {
    vals.iter()
        .flat_map(|&v| {
            let mut b = (v as u128).to_le_bytes()[..size].to_vec();
            if be {
                b.reverse();
            }
            b
        })
        .collect()
}

fn ints(name: &'static str, size: u32, signed: bool, be: bool, shape: Vec<u64>, vals: Vec<i128>) -> TA {
    let raw = int_raw(&vals, size as usize, be);
    TA {
        name,
        dt: Dtype::int(size, signed, be),
        shape,
        raw,
        vals: Vals::I(vals),
    }
}

/// Floats of a format given by raw element bits (in the element's own byte order as integers of `size` bytes).
fn floats_bits(name: &'static str, dt: Dtype, bits: &[u64], vals: Vec<f64>) -> TA {
    let (size, be) = match dt {
        Dtype::Float { size, be, .. } => (size as usize, be),
        _ => unreachable!(),
    };
    let raw = int_raw(&bits.iter().map(|&b| i128::from(b)).collect::<Vec<_>>(), size, be);
    TA {
        name,
        shape: vec![bits.len() as u64],
        dt,
        raw,
        vals: Vals::F(vals),
    }
}

fn f32s(name: &'static str, be: bool, v: &[f32]) -> TA {
    let bits: Vec<u64> = v.iter().map(|x| u64::from(x.to_bits())).collect();
    floats_bits(
        name,
        Dtype::ieee(4, be),
        &bits,
        v.iter().map(|&x| f64::from(x)).collect(),
    )
}

fn f64s(name: &'static str, be: bool, v: &[f64]) -> TA {
    let bits: Vec<u64> = v.iter().map(|x| x.to_bits()).collect();
    floats_bits(name, Dtype::ieee(8, be), &bits, v.to_vec())
}

fn strs(name: &'static str, size: u32, pad: u8, utf8: bool, raw: &[&[u8]], vals: Vec<&'static str>) -> TA {
    TA {
        name,
        dt: Dtype::Str { size, pad, utf8 },
        shape: vec![raw.len() as u64],
        raw: raw.concat(),
        vals: Vals::S(vals),
    }
}

fn str_attr(name: &'static str, size: u32, pad: u8, text: &'static str) -> TA {
    let mut b = text.as_bytes().to_vec();
    b.resize(size as usize, if pad == 2 { b' ' } else { 0 });
    TA {
        name,
        dt: Dtype::Str { size, pad, utf8: false },
        shape: vec![],
        raw: b,
        vals: Vals::S(vec![text]),
    }
}

fn data(v: TA, place: Place) -> T {
    T::D {
        v,
        place,
        attrs: vec![],
    }
}

/// The 1-byte float format of T: sign at bit 7, exponent at bit 3 of 4 bits, mantissa at bit 0 of 3 bits, bias 7.
fn f8() -> Dtype {
    Dtype::Float {
        size: 1,
        be: false,
        sign: 7,
        exponent: (3, 4),
        mantissa: (0, 3),
        bias: 7,
    }
}

/// The tree T of the registration (fixtures X0 to X3).
fn tree() -> T {
    let mut x = data(f64s("x", false, &[0.5]), Place::Contiguous);
    if let T::D { v, attrs, .. } = &mut x {
        v.shape = vec![];
        attrs.push(str_attr("units", 8, 2, "m"));
    }
    let g2 = T::G {
        attrs: vec![],
        kids: vec![("x", x)],
        soft: vec![],
        split: None,
    };
    let mut g1_ints = data(
        ints(
            "ints",
            4,
            true,
            false,
            vec![2, 3],
            vec![-3, -2, -1, 0, 1, 2_147_483_647],
        ),
        Place::Contiguous,
    );
    if let T::D { attrs, .. } = &mut g1_ints {
        attrs.push(ints("scale", 8, true, true, vec![2], vec![-7, 1 << 40]));
    }
    let g1 = T::G {
        attrs: vec![
            str_attr("name", 33, 0, "Zone one"),
            ints("flags", 4, true, false, vec![1], vec![1]),
        ],
        kids: vec![("g2", g2), ("ints", g1_ints)],
        soft: vec![],
        split: None,
    };
    let i16off = {
        // fixed-point with bit offset 4 and precision 8 in 2 bytes: the value v is stored as (v & 0xff) << 4
        let vals: Vec<i128> = vec![-1, 100, -128];
        let raw = int_raw(&vals.iter().map(|v| (v & 0xff) << 4).collect::<Vec<_>>(), 2, false);
        TA {
            name: "i16off",
            dt: Dtype::Int {
                size: 2,
                signed: true,
                be: false,
                offset: 4,
                precision: 8,
            },
            shape: vec![3],
            raw,
            vals: Vals::I(vals),
        }
    };
    let cube: Vec<f64> = (0..8).map(|i| f64::from(i) * 0.25 - 1.0).collect();
    let mut cube = f64s("cube", true, &cube);
    cube.shape = vec![2, 2, 2];
    let mut scalar = ints("scalar_i", 4, true, false, vec![], vec![42]);
    scalar.shape = vec![];
    let kids: Vec<(&'static str, T)> = vec![
        ("g1", g1),
        (
            "i8",
            data(
                ints("i8", 1, true, false, vec![4], vec![-128, -1, 0, 127]),
                Place::Compact,
            ),
        ),
        (
            "u8",
            data(
                ints("u8", 1, false, false, vec![3], vec![0, 200, 255]),
                Place::Contiguous,
            ),
        ),
        (
            "i16be",
            data(
                ints("i16be", 2, true, true, vec![3], vec![-32768, 1, 32767]),
                Place::Compact,
            ),
        ),
        (
            "u16le",
            data(
                ints("u16le", 2, false, false, vec![2], vec![65535, 7]),
                Place::Contiguous,
            ),
        ),
        (
            "i32be",
            data(
                ints("i32be", 4, true, true, vec![2], vec![-2_147_483_648, 123_456]),
                Place::Compact,
            ),
        ),
        (
            "u32le",
            data(
                ints("u32le", 4, false, false, vec![2], vec![4_294_967_295, 0]),
                Place::Contiguous,
            ),
        ),
        (
            "i64le",
            data(
                ints(
                    "i64le",
                    8,
                    true,
                    false,
                    vec![3],
                    vec![i128::from(i64::MIN), -1, i128::from(i64::MAX)],
                ),
                Place::Contiguous,
            ),
        ),
        (
            "u64be",
            data(
                ints("u64be", 8, false, true, vec![2], vec![0, (1 << 53) + 1]),
                Place::Compact,
            ),
        ),
        (
            "u64big",
            data(
                ints("u64big", 8, false, true, vec![2], vec![5, (1 << 63) + 5]),
                Place::Contiguous,
            ),
        ),
        ("i16off", data(i16off, Place::Compact)),
        (
            "f8",
            data(
                floats_bits(
                    "f8",
                    f8(),
                    &[0x38, 0xC2, 0x01, 0x77, 0x78, 0x80],
                    vec![1.0, -2.5, 2f64.powi(-9), 240.0, f64::INFINITY, -0.0],
                ),
                Place::Compact,
            ),
        ),
        (
            "f16le",
            data(
                floats_bits(
                    "f16le",
                    Dtype::ieee(2, false),
                    &[0x3C00, 0xC000, 0x7BFF, 0x0001, 0x3555, 0x7E00],
                    vec![1.0, -2.0, 65504.0, 2f64.powi(-24), 0.333_251_953_125, f64::NAN],
                ),
                Place::Contiguous,
            ),
        ),
        (
            "f16be",
            data(
                floats_bits(
                    "f16be",
                    Dtype::ieee(2, true),
                    &[0x3C00, 0xC000, 0x7BFF, 0x0001, 0x3555],
                    vec![1.0, -2.0, 65504.0, 2f64.powi(-24), 0.333_251_953_125],
                ),
                Place::Compact,
            ),
        ),
        (
            "f32le",
            data(
                f32s(
                    "f32le",
                    false,
                    &[1.5, -0.0, f32::from_bits(1), f32::MAX, f32::INFINITY, f32::NAN],
                ),
                Place::Contiguous,
            ),
        ),
        (
            "f32be",
            data(
                f32s(
                    "f32be",
                    true,
                    &[1.5, -0.0, f32::from_bits(1), f32::MAX, f32::NEG_INFINITY],
                ),
                Place::Compact,
            ),
        ),
        (
            "f64le",
            data(
                f64s("f64le", false, &[0.1, -1e300, 5e-324, f64::MAX, f64::NEG_INFINITY]),
                Place::Contiguous,
            ),
        ),
        (
            "f64be",
            data(
                f64s("f64be", true, &[0.1, -1e300, 5e-324, f64::MAX, f64::INFINITY]),
                Place::Compact,
            ),
        ),
        (
            "s0",
            data(
                strs("s0", 6, 0, false, &[b"ab\0\0\0\0", b"hello\0"], vec!["ab", "hello"]),
                Place::Compact,
            ),
        ),
        (
            "s1",
            data(
                strs("s1", 4, 1, false, &[b"abcd", b"x\0\0\0"], vec!["abcd", "x"]),
                Place::Contiguous,
            ),
        ),
        (
            "s2",
            data(
                strs(
                    "s2",
                    5,
                    2,
                    true,
                    &[b"a b  ", "\u{e9}   ".as_bytes()],
                    vec!["a b", "\u{e9}"],
                ),
                Place::Compact,
            ),
        ),
        ("cube", data(cube, Place::Contiguous)),
        ("scalar_i", data(scalar, Place::Compact)),
    ];
    T::G {
        attrs: vec![
            str_attr("title", 16, 0, "rcfd hdf5"),
            ints("version", 2, false, false, vec![2], vec![1, 2]),
        ],
        kids,
        soft: vec![],
        split: Some(1),
    }
}

/// T with a soft link in its root (new style only).
fn tree_with_soft() -> T {
    let mut t = tree();
    if let T::G { soft, .. } = &mut t {
        soft.push(("alias", "/g1/g2/x"));
    }
    t
}

fn to_attr(a: &TA) -> Attr {
    Attr {
        name: a.name.to_string(),
        dt: a.dt.clone(),
        shape: a.shape.clone(),
        raw: a.raw.clone(),
    }
}

fn to_group(t: &T, new_style: bool) -> Group {
    let T::G {
        attrs,
        kids,
        soft,
        split,
    } = t
    else {
        unreachable!()
    };
    let mut g = Group {
        attrs: attrs.iter().map(to_attr).collect(),
        ..Group::default()
    };
    for (name, k) in kids {
        let node = match k {
            T::G { .. } => Node::Group(to_group(k, new_style)),
            T::D { v, place, attrs } => {
                let mut d = Data::new(v.dt.clone(), v.shape.clone(), v.raw.clone(), *place);
                d.attrs = attrs.iter().map(to_attr).collect();
                Node::Data(d)
            }
        };
        g.children.push((name.to_string(), node));
    }
    g.soft = soft.iter().map(|(a, b)| (a.to_string(), b.to_string())).collect();
    // old style: the root's symbol table message follows its attributes, so a split after the first message puts it in
    // the continuation; new style: split after the link info, group info and five links
    g.split = split.map(|s| if new_style { 2 + 5 } else { s });
    g
}

// ---------------------------------------------------------------------------------------------------------------------
// The fixtures.

const S88: Sizes = Sizes { offsets: 8, lengths: 8 };

fn style(name: &str) -> Style {
    match name {
        "X0" | "X0u" => {
            let mut s = Style::old(0, S88);
            if name == "X0u" {
                s.userblock = 512;
            }
            s
        }
        "X1" => {
            let mut s = Style::old(1, Sizes { offsets: 4, lengths: 4 });
            s.attribute = 2;
            s
        }
        "X2" => {
            let mut s = Style::new(2, S88);
            s.v2 = V2 {
                order: true,
                phase: Some((8, 6)),
                times: Some([1, 2, 3, 4]),
                width: None,
                gap: 5,
            };
            s
        }
        "X3" => {
            let mut s = Style::new(3, Sizes { offsets: 4, lengths: 8 });
            s.v2 = V2 {
                order: false,
                phase: None,
                times: None,
                width: Some(3),
                gap: 2,
            };
            s
        }
        _ => unreachable!(),
    }
}

fn fixture_tree(name: &str) -> T {
    if name == "X2" || name == "X3" {
        tree_with_soft()
    } else {
        tree()
    }
}

fn fixture(name: &str) -> Written {
    let st = style(name);
    write_tree(&to_group(&fixture_tree(name), st.superblock >= 2), &st)
}

fn open(b: &[u8]) -> File {
    File::from_bytes(b.to_vec()).unwrap_or_else(|e| panic!("open: {e}"))
}

// ---------------------------------------------------------------------------------------------------------------------
// Printing a tree: from the description and from the reader, in one form.

fn fmt_f64(v: f64) -> String {
    if v.is_nan() {
        "nan".into()
    } else {
        format!("{:016x}", v.to_bits())
    }
}

fn fmt_expected(a: &TA) -> String {
    let vals = match &a.vals {
        Vals::I(v) => {
            if v.iter().all(|&x| i64::try_from(x).is_ok()) {
                format!("{v:?}")
            } else {
                "refused".into()
            }
        }
        Vals::F(v) => v.iter().map(|&x| fmt_f64(x)).collect::<Vec<_>>().join(","),
        Vals::S(v) => format!("{v:?}"),
    };
    format!("{:?} {vals} raw={}", a.shape, hex(&a.raw))
}

fn fmt_value(v: &Value) -> String {
    let vals = match v.dtype {
        Datatype::Integer { .. } => v.to_i64().map_or("refused".into(), |x| format!("{x:?}")),
        Datatype::Float { .. } => match v.to_f64() {
            Ok(x) => x.iter().map(|&y| fmt_f64(y)).collect::<Vec<_>>().join(","),
            Err(e) => format!("error {e}"),
        },
        Datatype::String { .. } => match v.to_strings() {
            Ok(x) => format!("{x:?}"),
            Err(e) => format!("error {e}"),
        },
    };
    format!("{:?} {vals} raw={}", v.shape(), hex(v.bytes()))
}

fn hex(b: &[u8]) -> String {
    b.iter().fold(String::new(), |mut s, x| {
        let _ = write!(s, "{x:02x}");
        s
    })
}

fn expected_dump(t: &T, path: &str, out: &mut String) {
    let _ = writeln!(out, "{path}");
    let (attrs, own) = match t {
        T::G { attrs, .. } => (attrs, None),
        T::D { v, attrs, .. } => (attrs, Some(v)),
    };
    let mut a: Vec<&TA> = attrs.iter().collect();
    a.sort_by_key(|x| x.name);
    for x in a {
        let _ = writeln!(out, "  @{} {}", x.name, fmt_expected(x));
    }
    if let Some(v) = own {
        let _ = writeln!(out, "  = {}", fmt_expected(v));
    }
    if let T::G { kids, soft, .. } = t {
        let mut names: Vec<(&str, Option<&T>)> = kids.iter().map(|(n, k)| (*n, Some(k))).collect();
        names.extend(soft.iter().map(|(n, _)| (*n, None)));
        names.sort_by_key(|x| x.0);
        for (n, k) in names {
            let p = if path == "/" {
                format!("/{n}")
            } else {
                format!("{path}/{n}")
            };
            match k {
                Some(k) => expected_dump(k, &p, out),
                None => {
                    let _ = writeln!(out, "{p} soft link refused");
                }
            }
        }
    }
}

fn dump_object(o: &Object, out: &mut String, depth: usize) -> rcfd_core::Result<()> {
    if depth > 8 {
        return Err(rcfd_core::Error::Io("dump: deeper than 8".into()));
    }
    let _ = writeln!(out, "{}", o.path());
    let mut names = o.attribute_names()?;
    names.sort();
    for n in names {
        let _ = writeln!(out, "  @{n} {}", fmt_value(&o.attribute(&n)?));
    }
    if o.is_dataset() {
        let _ = writeln!(out, "  = {}", fmt_value(&o.read()?));
    }
    if o.is_group() {
        let mut kids = o.children()?;
        kids.sort();
        for k in kids {
            match o.child(&k) {
                Ok(c) => dump_object(&c, out, depth + 1)?,
                Err(e) if e.to_string().contains("soft link") => {
                    let p = if o.path() == "/" {
                        format!("/{k}")
                    } else {
                        format!("{}/{k}", o.path())
                    };
                    let _ = writeln!(out, "{p} soft link refused");
                }
                Err(e) => return Err(e),
            }
        }
    }
    Ok(())
}

fn dump_file(f: &File) -> rcfd_core::Result<String> {
    let mut out = String::new();
    dump_object(&f.root()?, &mut out, 0)?;
    Ok(out)
}

fn walk(b: &[u8]) -> rcfd_core::Result<String> {
    dump_file(&File::from_bytes(b.to_vec())?)
}

// ---------------------------------------------------------------------------------------------------------------------
// C1 to C8.

#[test]
fn c1_every_fixture_reads_to_the_written_tree() {
    let mut fails = Vec::new();
    for name in ["X0", "X1", "X2", "X3", "X0u"] {
        let w = fixture(name);
        let mut want = String::new();
        expected_dump(&fixture_tree(name), "/", &mut want);
        let got = walk(&w.bytes).unwrap_or_else(|e| format!("error: {e}"));
        let ok = got == want;
        println!(
            "C1 {name}: {} bytes, {} lines expected, {} lines read: {}",
            w.bytes.len(),
            want.lines().count(),
            got.lines().count(),
            row(ok)
        );
        if !ok {
            for (a, b) in want.lines().zip(got.lines()).filter(|(a, b)| a != b).take(3) {
                println!("  expected {a}\n  read     {b}");
            }
            fails.push(name);
        }
    }
    println!("C1: {} of 5 fixtures equal: {}", 5 - fails.len(), row(fails.is_empty()));
    assert!(fails.is_empty(), "C1 missed for {fails:?}");
}

/// The level, entries used and child addresses of the B-tree node at `at` (III.A.1), read by hand with offsets 8.
fn tree_node(b: &[u8], at: usize) -> (u8, u16, Vec<usize>) {
    assert_eq!(&b[at..at + 4], b"TREE");
    let level = b[at + 5];
    let n = u16::from_le_bytes([b[at + 6], b[at + 7]]);
    let first = at + 8 + 16; // signature, type, level, entries used, two siblings
    let kids = (0..n as usize)
        .map(|i| u64_at(b, first + 8 + 16 * i) as usize)
        .collect();
    (level, n, kids)
}

fn u64_at(b: &[u8], at: usize) -> u64 {
    u64::from_le_bytes(b[at..at + 8].try_into().unwrap())
}

#[test]
fn c2_old_style_group_two_level_btree_and_continuation() {
    let w = fixture("X0");
    let b = &w.bytes;
    // the shape of the root's B-tree, read by hand from the root entry's scratch-pad (byte 80, III.C)
    let (level, n, leaves) = tree_node(b, u64_at(b, 80) as usize);
    let snods: usize = leaves.iter().map(|&l| tree_node(b, l).1 as usize).sum();
    let shape_ok = level == 1 && n == 2 && snods == 3;
    println!(
        "C2 root B-tree: level {level}, {n} children, {snods} symbol table nodes below (expected 1, 2, 3): {}",
        row(shape_ok)
    );
    let f = open(b);
    let root = f.root().unwrap();
    let got = root.children().unwrap();
    let T::G { kids, .. } = tree() else { unreachable!() };
    let mut want: Vec<String> = kids.iter().map(|(n, _)| n.to_string()).collect();
    want.sort();
    let order_ok = got == want;
    println!(
        "C2 children in B-tree order: {} of {} names, equal: {}",
        got.len(),
        want.len(),
        row(order_ok)
    );
    // the symbol table message is in the continuation block (the root's header holds one attribute before it)
    let cont_ok = root
        .child("g1")
        .and_then(|g| g.child("g2"))
        .and_then(|g| g.child("x"))
        .and_then(|x| x.read())
        .ok()
        .and_then(|v| v.to_f64().ok())
        == Some(vec![0.5])
        && root.attribute("version").ok().and_then(|v| v.to_i64().ok()) == Some(vec![1, 2]);
    println!("C2 member reached through the continuation block: {}", row(cont_ok));
    assert!(shape_ok && order_ok && cont_ok);
}

#[test]
fn c3_new_style_compact_group_v2_headers_and_ochk() {
    let w = fixture("X2");
    let f = open(&w.bytes);
    let root = f.root().unwrap();
    let T::G { kids, .. } = tree() else { unreachable!() };
    let mut want: Vec<String> = kids.iter().map(|(n, _)| n.to_string()).collect();
    want.push("alias".into());
    let got = root.children().unwrap();
    let order_ok = got == want;
    println!(
        "C3 links in message order: {} of {}: {}",
        got.len(),
        want.len(),
        row(order_ok)
    );
    // links 6 on are in the OCHK block: the last link and an attribute stored after it are reached
    let after_ok = root
        .child("scalar_i")
        .and_then(|o| o.read())
        .ok()
        .and_then(|v| v.to_i64().ok())
        == Some(vec![42])
        && root.attribute("title").ok().and_then(|v| v.to_strings().ok()) == Some(vec!["rcfd hdf5".to_string()]);
    println!("C3 link and attribute after the OCHK continuation: {}", row(after_ok));
    let ochk = w.bytes.windows(4).filter(|x| x == b"OCHK").count();
    println!("C3 OCHK blocks in the file: {ochk} (expected 1): {}", row(ochk == 1));
    let soft = root.child("alias").err().map(|e| e.to_string()).unwrap_or_default();
    let soft_ok = soft.contains("section IV.A.2.g)");
    println!("C3 soft link refused when followed: {soft}: {}", row(soft_ok));
    assert!(order_ok && after_ok && ochk == 1 && soft_ok);
}

/// Every data set of a fixture, by path, with its description.
fn datasets(t: &T, path: &str, out: &mut Vec<(String, TA)>) {
    if let T::G { kids, .. } = t {
        for (n, k) in kids {
            let p = format!("{path}/{n}");
            match k {
                T::G { .. } => datasets(k, &p, out),
                T::D { v, .. } => out.push((p, v.clone())),
            }
        }
    }
}

#[test]
fn c4_datatypes_every_width_and_byte_order() {
    let mut checked = 0;
    let mut fails = Vec::new();
    for name in ["X0", "X2"] {
        let f = open(&fixture(name).bytes);
        let mut all = Vec::new();
        datasets(&tree(), "", &mut all);
        for (p, d) in all {
            let v = f
                .object(&p)
                .and_then(|o| o.read())
                .unwrap_or_else(|e| panic!("{name} {p}: {e}"));
            let ok = match (&d.vals, &d.dt) {
                (Vals::I(want), _) => match v.to_i64() {
                    Ok(got) => {
                        want.iter().map(|&x| x as i64).collect::<Vec<_>>() == got
                            && want.iter().all(|&x| i64::try_from(x).is_ok())
                    }
                    Err(_) => want.iter().any(|&x| i64::try_from(x).is_err()),
                },
                (Vals::F(want), dt) => {
                    let got = v.to_f64().unwrap();
                    let same = |a: f64, b: f64| a.to_bits() == b.to_bits() || (a.is_nan() && b.is_nan());
                    let mut ok = got.len() == want.len() && got.iter().zip(want).all(|(&a, &b)| same(a, b));
                    // 4- and 8-byte values against the standard library's decoding of the same bits
                    if let Dtype::Float {
                        size: s @ (4 | 8), be, ..
                    } = dt
                    {
                        let s = *s as usize;
                        for (i, e) in d.raw.chunks(s).enumerate() {
                            let mut b = e.to_vec();
                            if *be {
                                b.reverse();
                            }
                            let lib = if s == 4 {
                                f64::from(f32::from_le_bytes(b[..4].try_into().unwrap()))
                            } else {
                                f64::from_le_bytes(b[..8].try_into().unwrap())
                            };
                            ok &= same(lib, got[i]);
                        }
                    }
                    ok
                }
                (Vals::S(want), _) => v.to_strings().unwrap() == *want,
            };
            checked += 1;
            if !ok {
                fails.push(format!("{name} {p}"));
            }
        }
    }
    println!(
        "C4: {checked} data sets checked, {} differ {fails:?}: {}",
        fails.len(),
        row(fails.is_empty())
    );
    assert!(fails.is_empty());
}

#[test]
fn c5_layout_versions_1_to_4_compact_and_contiguous() {
    let mut fails = Vec::new();
    let mut n = 0;
    for name in ["X0", "X1", "X2", "X3"] {
        let f = open(&fixture(name).bytes);
        let mut all = Vec::new();
        datasets(&tree(), "", &mut all);
        for (p, d) in all {
            n += 1;
            let got = f
                .object(&p)
                .and_then(|o| o.read())
                .map(|v| (v.bytes().to_vec(), v.shape().to_vec()));
            if got.as_ref().ok() != Some(&(d.raw.clone(), d.shape.clone())) {
                fails.push(format!("{name} {p}"));
            }
        }
    }
    println!(
        "C5: {n} reads (layout versions 1, 2 in X0, X1; 3, 4 in X2, X3), {} differ {fails:?}: {}",
        fails.len(),
        row(fails.is_empty())
    );
    assert!(fails.is_empty());
}

/// Every attribute of a tree, by object path.
fn attributes(t: &T, path: &str, out: &mut Vec<(String, TA)>) {
    let p = if path.is_empty() {
        "/".to_string()
    } else {
        path.to_string()
    };
    match t {
        T::G { attrs, kids, .. } => {
            out.extend(attrs.iter().map(|a| (p.clone(), a.clone())));
            for (n, k) in kids {
                attributes(k, &format!("{path}/{n}"), out);
            }
        }
        T::D { attrs, .. } => out.extend(attrs.iter().map(|a| (p.clone(), a.clone()))),
    }
}

#[test]
fn c6_attribute_messages_versions_1_to_3() {
    let mut fails = Vec::new();
    let mut n = 0;
    for (name, version) in [("X0", 1), ("X1", 2), ("X2", 3)] {
        assert_eq!(style(name).attribute, version);
        let f = open(&fixture(name).bytes);
        let mut all = Vec::new();
        attributes(&tree(), "", &mut all);
        for (p, a) in all {
            n += 1;
            let got = f.object(&p).and_then(|o| o.attribute(a.name)).map(|v| fmt_value(&v));
            if got.as_deref().ok() != Some(fmt_expected(&a).as_str()) {
                fails.push(format!("{name} {p} @{}", a.name));
            }
        }
    }
    println!(
        "C6: {n} attributes of versions 1, 2, 3, {} differ {fails:?}: {}",
        fails.len(),
        row(fails.is_empty())
    );
    assert!(fails.is_empty());
}

#[test]
fn c7_path_api() {
    let w = fixture("X2");
    let path = std::env::temp_dir().join(format!("rcfd_hdf5_core_f014_{}.h5", std::process::id()));
    std::fs::write(&path, &w.bytes).unwrap();
    let from_path = File::open(&path).and_then(|f| dump_file(&f));
    let _ = std::fs::remove_file(&path);
    let f = open(&w.bytes);
    let mut ok = Vec::new();
    ok.push((
        "open from a path equals from bytes",
        from_path.ok() == dump_file(&f).ok(),
    ));
    ok.push(("superblock version 2", f.superblock_version() == 2));
    let x = f.object("/g1/g2/x").unwrap();
    let v = x.read().unwrap();
    ok.push((
        "/g1/g2/x is 0.5, scalar",
        v.to_f64().ok() == Some(vec![0.5]) && v.shape().is_empty() && x.is_dataset() && !x.is_group(),
    ));
    let g1 = f.object("g1").unwrap();
    ok.push((
        "children of /g1",
        g1.children().ok() == Some(vec!["g2".into(), "ints".into()]),
    ));
    ok.push((
        "attribute names of /g1",
        g1.attribute_names().ok() == Some(vec!["name".into(), "flags".into()]),
    ));
    ok.push((
        "attribute name of /g1",
        g1.attribute("name").and_then(|a| a.to_strings()).ok() == Some(vec!["Zone one".into()]),
    ));
    let ints = f.object("/g1/ints").unwrap().read().unwrap();
    ok.push((
        "/g1/ints shape and values",
        ints.shape() == [2, 3] && ints.to_f64().ok() == Some(vec![-3.0, -2.0, -1.0, 0.0, 1.0, 2_147_483_647.0]),
    ));
    ok.push((
        "raw bytes of u16le",
        f.object("/u16le").unwrap().read().unwrap().bytes() == [0xff, 0xff, 7, 0],
    ));
    ok.push((
        "i64 of a float refused",
        (f.object("/f64le").unwrap().read().unwrap().to_i64().is_err()),
    ));
    ok.push((
        "i64 of a u64 above i64::MAX refused",
        (f.object("/u64big").unwrap().read().unwrap().to_i64().is_err()),
    ));
    ok.push((
        "f64 of an i64 above 2^53 refused",
        (f.object("/i64le").unwrap().read().unwrap().to_f64().is_err()),
    ));
    ok.push(("strings of a number refused", (ints.to_strings().is_err())));
    ok.push((
        "a missing name refused",
        (f.object("/g1/nope").is_err() && g1.attribute("nope").is_err()),
    ));
    for (what, k) in &ok {
        println!("C7 {what}: {}", row(*k));
    }
    let all = ok.iter().all(|x| x.1);
    println!("C7: {} of {} met", ok.iter().filter(|x| x.1).count(), ok.len());
    assert!(all);
}

/// A new-style (or old-style) file whose root holds one data set `d` or is the group `g`.
fn small(d: Option<Data>, g: Option<Group>, old: bool) -> Vec<u8> {
    let mut root = g.unwrap_or_default();
    if let Some(d) = d {
        root.children.push(("d".into(), Node::Data(d)));
    }
    let st = if old { Style::old(0, S88) } else { Style::new(2, S88) };
    write_tree(&root, &st).bytes
}

fn f64_data(place: Place) -> Data {
    Data::new(
        Dtype::ieee(8, false),
        vec![2],
        [1.0f64, 2.0].iter().flat_map(|x| x.to_le_bytes()).collect(),
        place,
    )
}

fn raw_dtype(class: u8, size: u32) -> Dtype {
    let mut b = vec![1 << 4 | class, 0, 0, 0];
    b.extend(size.to_le_bytes());
    b.extend([0u8; 8]);
    Dtype::Raw(b)
}

#[test]
fn c8_unsupported_features_are_errors_naming_the_section() {
    let read_d = |b: &[u8]| {
        File::from_bytes(b.to_vec())
            .and_then(|f| f.object("/d")?.read())
            .err()
            .map(|e| e.to_string())
    };
    let mut cases: Vec<(&str, Option<String>, Vec<&str>)> = Vec::new();
    cases.push((
        "chunked layout",
        read_d(&small(Some(f64_data(Place::Chunked)), None, false)),
        vec!["section IV.A.2.i)", "ADR 1212"],
    ));
    let dense = Group {
        dense_links: Some(8),
        ..Group::default()
    };
    let b = small(None, Some(dense), false);
    cases.push((
        "dense links",
        File::from_bytes(b)
            .and_then(|f| f.root()?.children())
            .err()
            .map(|e| e.to_string()),
        vec!["section IV.A.2.c)", "ADR 1213"],
    ));
    let dense = Group {
        dense_attrs: Some(8),
        ..Group::default()
    };
    let b = small(None, Some(dense), false);
    cases.push((
        "dense attributes",
        File::from_bytes(b)
            .and_then(|f| f.root()?.attribute_names())
            .err()
            .map(|e| e.to_string()),
        vec!["section IV.A.2.v)", "ADR 1213"],
    ));
    let mut d = f64_data(Place::Compact);
    d.dt = raw_dtype(9, 16);
    d.raw = vec![0; 32];
    cases.push((
        "variable-length string",
        read_d(&small(Some(d), None, false)),
        vec!["section IV.A.2.d)", "variable-length"],
    ));
    let mut d = f64_data(Place::Compact);
    d.dt = raw_dtype(6, 8);
    cases.push((
        "compound",
        read_d(&small(Some(d), None, false)),
        vec!["section IV.A.2.d)", "compound"],
    ));
    let vax = |bits0: u8| {
        let mut b = hdf5_support::datatype(&Dtype::ieee(8, false), 1);
        b[1] = bits0;
        Dtype::Raw(b)
    };
    let mut d = f64_data(Place::Compact);
    d.dt = vax(0x41 | 0x20);
    cases.push((
        "VAX byte order",
        read_d(&small(Some(d), None, false)),
        vec!["section IV.A.2.d)", "VAX"],
    ));
    let mut d = f64_data(Place::Compact);
    d.dt = vax(0x10);
    cases.push((
        "mantissa normalization 1",
        read_d(&small(Some(d), None, false)),
        vec!["section IV.A.2.d)", "normalization 1"],
    ));
    let mut d = f64_data(Place::Compact);
    d.dt_flags = 2;
    cases.push((
        "shared datatype message",
        read_d(&small(Some(d), None, false)),
        vec!["section IV.A.2)", "shared"],
    ));
    let mut d = f64_data(Place::Contiguous);
    d.extra.push(Message {
        kind: 0x07,
        flags: 0,
        data: vec![1, 0, 0, 0],
    });
    cases.push((
        "external data files",
        read_d(&small(Some(d), None, false)),
        vec!["section IV.A.2.h)"],
    ));
    let mut d = f64_data(Place::Compact);
    d.extra.push(Message {
        kind: 0x30,
        flags: 0x80,
        data: vec![0; 4],
    });
    cases.push((
        "unknown message, fail flag",
        read_d(&small(Some(d), None, false)),
        vec!["section IV.A.1.a)", "0x0030"],
    ));
    let mut b = small(Some(f64_data(Place::Compact)), None, false);
    b[8] = 4;
    cases.push((
        "superblock version 4",
        File::from_bytes(b).err().map(|e| e.to_string()),
        vec!["section II.A)", "version 4"],
    ));
    let mut d = f64_data(Place::Compact);
    let mut space = hdf5_support::dataspace_v1(S88, &[2], None);
    space[2] = 2;
    space.extend([0u8; 8]);
    d.space = Some(space);
    cases.push((
        "permutation index",
        read_d(&small(Some(d), None, true)),
        vec!["section IV.A.2.b)", "permutation"],
    ));
    cases.push((
        "unallocated contiguous storage",
        read_d(&small(Some(f64_data(Place::Unallocated)), None, false)),
        vec!["section IV.A.2.i)", "IV.A.2.f"],
    ));
    let mut met = 0;
    for (what, e, want) in &cases {
        let ok = e.as_ref().is_some_and(|e| want.iter().all(|w| e.contains(w)));
        met += usize::from(ok);
        println!("C8 {what}: {}: {}", e.as_deref().unwrap_or("no error"), row(ok));
    }
    println!(
        "C8: {met} of {} errors name their section: {}",
        cases.len(),
        row(met == cases.len())
    );
    assert_eq!(met, cases.len());
}

// ---------------------------------------------------------------------------------------------------------------------
// N1, N2: truncated and corrupted files.

/// Open and walk under `catch_unwind`: Some(true) for Ok, Some(false) for Err, None for a panic.
fn guarded(b: &[u8]) -> Option<bool> {
    catch_unwind(AssertUnwindSafe(|| walk(b).is_ok())).ok()
}

/// A prefix of a fixture whose end-of-file address says the prefix's length (II.A), so that the reader passes its
/// end-of-file check and reaches the bounds checks behind it (Amendment 1 of ADR 1211): X0 at byte 40; X2 at byte 28
/// with the superblock's checksum at 44 written again.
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
fn n1_every_truncation_is_an_error_without_a_panic() {
    let hook = std::panic::take_hook();
    std::panic::set_hook(Box::new(|_| {}));
    let (mut panics, mut oks, mut n) = (0, 0, 0);
    let (mut panics_e, mut n_e) = (0, 0);
    for name in ["X0", "X2"] {
        let b = fixture(name).bytes;
        assert!(walk(&b).is_ok(), "{name} reads whole");
        for len in 0..b.len() {
            n += 1;
            match guarded(&b[..len]) {
                None => panics += 1,
                Some(true) => oks += 1,
                Some(false) => {}
            }
            n_e += 1;
            if guarded(&with_eof(&b, len, name == "X2")).is_none() {
                panics_e += 1;
            }
        }
    }
    std::panic::set_hook(hook);
    let ok = panics == 0 && oks == 0 && panics_e == 0;
    println!("N1: {n} truncated files, {panics} panics, {oks} read without an error (limits 0 and 0); {n_e} with the end-of-file address set to the length, {panics_e} panics (limit 0): {}", row(ok));
    assert!(ok);
}

#[test]
fn n2_every_corrupted_byte_is_handled() {
    let hook = std::panic::take_hook();
    std::panic::set_hook(Box::new(|_| {}));
    let (mut panics, mut n, mut summed, mut summed_ok) = (0, 0, 0, 0);
    for name in ["X0", "X2"] {
        let w = fixture(name);
        for i in 0..w.bytes.len() {
            let mut b = w.bytes.clone();
            b[i] ^= 0xff;
            n += 1;
            let r = guarded(&b);
            if r.is_none() {
                panics += 1;
            }
            if name == "X2" && w.checksummed.iter().any(|&(s, e)| (s..e).contains(&i)) {
                summed += 1;
                if r != Some(false) {
                    summed_ok += 1;
                }
            }
        }
    }
    std::panic::set_hook(hook);
    println!("N2: {n} corrupted files, {panics} panics (limit 0); {summed} inversions inside checksummed bytes of X2, {summed_ok} not an error (limit 0): {}", row(panics == 0 && summed_ok == 0 && summed > 0));
    assert!(panics == 0 && summed_ok == 0 && summed > 0);
}

// ---------------------------------------------------------------------------------------------------------------------
// S1: the builder against the specification's own byte values.

#[test]
fn s1_builder_bytes_match_the_specification() {
    let x0 = fixture("X0").bytes;
    let x0u = fixture("X0u").bytes;
    let x2 = fixture("X2").bytes;
    let ff = |b: &[u8]| b.iter().all(|&x| x == 0xff);
    let at = |b: &[u8], i: usize| u64_at(b, i) as usize;
    let mut ok = Vec::new();
    // II.A: the signature table, hexadecimal row
    let sig = [0x89, 0x48, 0x44, 0x46, 0x0d, 0x0a, 0x1a, 0x0a];
    ok.push((
        "signature of X0, X2 at 0 and of X0u at 512",
        x0[..8] == sig && x2[..8] == sig && x0u[512..520] == sig && SIGNATURE == sig,
    ));
    ok.push((
        "X0u: a zero user block before the superblock",
        x0u[..512].iter().all(|&x| x == 0),
    ));
    // II.A, superblock version 0 with offsets and lengths of 8 bytes: version at 8, sizes at 13 and 14, free-space
    // address at 32, end of file at 40, driver block at 48, root entry at 56 (III.C: name offset, header at 64, cache
    // type at 72, scratch-pad at 80: B-tree, then heap at 88)
    ok.push(("X0 version 0, sizes 8 and 8", x0[8] == 0 && x0[13] == 8 && x0[14] == 8));
    ok.push((
        "X0 free-space and driver addresses undefined (V)",
        ff(&x0[32..40]) && ff(&x0[48..56]),
    ));
    ok.push(("X0 end of file", u64_at(&x0, 40) == x0.len() as u64));
    ok.push(("X0 root entry cache type 1", x0[72..76] == [1, 0, 0, 0]));
    ok.push((
        "X0 TREE at the root's B-tree (III.A.1)",
        &x0[at(&x0, 80)..at(&x0, 80) + 4] == b"TREE",
    ));
    ok.push((
        "X0 HEAP at the root's heap (III.D)",
        &x0[at(&x0, 88)..at(&x0, 88) + 4] == b"HEAP",
    ));
    ok.push(("X0 root header version 1 (IV.A.1.a)", x0[at(&x0, 64)] == 1));
    let snod = tree_node(&x0, tree_node(&x0, at(&x0, 80)).2[0]).2[0];
    ok.push((
        "X0 SNOD under the first leaf (III.B)",
        &x0[snod..snod + 4] == b"SNOD" && x0[snod + 4] == 1,
    ));
    // II.A, superblock version 2: version at 8, sizes at 9 and 10, extension address at 20, end of file at 28, root
    // header at 36, checksum at 44
    ok.push(("X2 version 2, sizes 8 and 8", x2[8] == 2 && x2[9] == 8 && x2[10] == 8));
    ok.push(("X2 extension address undefined", ff(&x2[20..28])));
    ok.push(("X2 end of file", u64_at(&x2, 28) == x2.len() as u64));
    ok.push((
        "X2 OHDR version 2 at the root (IV.A.1.b)",
        &x2[at(&x2, 36)..at(&x2, 36) + 4] == b"OHDR" && x2[at(&x2, 36) + 4] == 2,
    ));
    // lookup3.c lines 973 to 987
    let key = b"Four score and seven years ago";
    ok.push((
        "lookup3 self-test values",
        lookup3(key, 0) == 0x1777_0551 && lookup3(key, 1) == 0xcd62_8161 && lookup3(b"", 0) == 0xdead_beef,
    ));
    for (what, k) in &ok {
        println!("S1 {what}: {}", row(*k));
    }
    let met = ok.iter().filter(|x| x.1).count();
    println!("S1: {met} of {} met", ok.len());
    assert_eq!(met, ok.len());
}
