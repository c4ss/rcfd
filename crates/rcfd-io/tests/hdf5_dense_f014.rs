//! ADR 1213, F-014: HDF5 dense groups and attributes (part C of ADR 1210).
//!
//! Rows C1 to C5, N1, N2 and S1 of the registration. The dense fixtures are written byte by byte by
//! `hdf5_support/dense.rs` (on part A's builder) from the HDF5 File Format Specification Version 3.0; each is compared
//! with its compact twin written by part A's `write_tree`. No file here was written by the HDF5 library. Each test
//! prints its numbers and `met` or `MISSED` before its one assertion.

#[path = "hdf5_support/dense.rs"]
mod dense_support;
mod hdf5_support;

use dense_support::{resum, write_dense_tree, Dense, HeapParams, Index, Report, Stored};
use hdf5_support::{lookup3, write_tree, Attr, Data, Dtype, Group, Node, Place, Sizes, Style};
use rcfd_io::hdf5::File;
use std::fmt::Write as _;
use std::panic::{catch_unwind, AssertUnwindSafe};

const S8: Sizes = Sizes { offsets: 8, lengths: 8 };
const S2: Sizes = Sizes { offsets: 2, lengths: 2 };

fn row(ok: bool) -> &'static str {
    if ok {
        "met"
    } else {
        "MISSED"
    }
}

// ---------------------------------------------------------------------------------------------------------------------
// The trees.

fn f64s(v: &[f64]) -> Vec<u8> {
    v.iter().flat_map(|x| x.to_le_bytes()).collect()
}

fn data(dt: Dtype, shape: Vec<u64>, raw: Vec<u8>) -> Data {
    Data::new(dt, shape, raw, Place::Compact)
}

fn attr(name: &str, dt: Dtype, shape: Vec<u64>, raw: Vec<u8>) -> Attr {
    Attr {
        name: name.to_string(),
        dt,
        shape,
        raw,
    }
}

fn some_attr(name: &str, k: usize) -> Attr {
    match k % 3 {
        0 => attr(
            name,
            Dtype::int(4, true, false),
            vec![],
            (k as i32 * -37).to_le_bytes().to_vec(),
        ),
        1 => {
            let v: Vec<f64> = (0..k + 1).map(|i| i as f64 * 0.25 - k as f64).collect();
            attr(name, Dtype::ieee(8, false), vec![v.len() as u64], f64s(&v))
        }
        _ => {
            let mut s = format!("s{k}").into_bytes();
            s.resize(8, 0);
            attr(
                name,
                Dtype::Str {
                    size: 8,
                    pad: 1,
                    utf8: false,
                },
                vec![],
                s,
            )
        }
    }
}

/// D1's tree: 12 links (10 data sets, one of a 300-character name, and a subgroup), 11 root attributes (one of 512
/// bytes of data), and 9 attributes on `d00`.
fn d1_tree() -> Group {
    let mut kids = Vec::new();
    for k in (0..10).rev() {
        let name = if k == 7 { "L".repeat(300) } else { format!("d{k:02}") };
        let mut d = match k % 3 {
            0 => {
                let v: Vec<f64> = (0..=k).map(|i| 1.5 * i as f64 - k as f64).collect();
                data(Dtype::ieee(8, false), vec![v.len() as u64], f64s(&v))
            }
            1 => {
                let v: Vec<u8> = (0..=k).flat_map(|i: i32| (i * i - 9).to_le_bytes()).collect();
                data(Dtype::int(4, true, false), vec![k as u64 + 1], v)
            }
            _ => data(
                Dtype::int(8, false, true),
                vec![],
                (k as u64 * 1000).to_be_bytes().to_vec(),
            ),
        };
        if k == 0 {
            d.attrs = (0..9).rev().map(|i| some_attr(&format!("q{i}"), i)).collect();
        }
        kids.push((name, Node::Data(d)));
        if k == 5 {
            let x = data(
                Dtype::ieee(4, true),
                vec![2],
                [1.0f32, -0.5].iter().flat_map(|x| x.to_be_bytes()).collect(),
            );
            let sub = Group {
                children: vec![("x".to_string(), Node::Data(x))],
                ..Group::default()
            };
            kids.push(("sub".to_string(), Node::Group(sub)));
        }
    }
    let mut attrs: Vec<Attr> = (0..10).map(|i| some_attr(&format!("attr_{}", 9 - i), i)).collect();
    let big: Vec<f64> = (0..64).map(|i| i as f64 / 3.0).collect();
    attrs.insert(4, attr("big", Dtype::ieee(8, false), vec![64], f64s(&big)));
    Group {
        attrs,
        children: kids,
        ..Group::default()
    }
}

fn d1_dense(path: &str, hash_init: u32) -> Dense {
    let links = Index {
        heap: HeapParams {
            width: 4,
            start: 1024,
            max_direct: 4096,
            bits: 32,
            max_managed: 1024,
            id_len: 7,
            checksum_blocks: true,
        },
        order: true,
        name_node: 512,
        order_node: 512,
        hash_init,
    };
    let attrs = Index {
        heap: HeapParams {
            width: 4,
            start: 2048,
            max_direct: 4096,
            bits: 32,
            max_managed: 256,
            id_len: 8,
            checksum_blocks: true,
        },
        ..links
    };
    match path {
        "/" => Dense {
            links: Some(links),
            attrs: Some(Index { hash_init: 0, ..attrs }),
        },
        "/d00" => Dense {
            links: None,
            attrs: Some(Index {
                order: false,
                hash_init: 0,
                ..attrs
            }),
        },
        _ => Dense::default(),
    }
}

fn d1(hash_init: u32) -> (Vec<u8>, Report) {
    let (w, r) = write_dense_tree(&d1_tree(), 2, S8, &|p| d1_dense(p, hash_init));
    (w.bytes, r)
}

fn d1c() -> Vec<u8> {
    write_tree(&d1_tree(), &Style::new(2, S8)).bytes
}

/// D2's tree: 200 links, each to a scalar i64 data set of value 7i - 300.
fn d2_tree() -> Group {
    let children = (0..200i64)
        .map(|i| {
            let name = format!("member_{i:03}{}", "x".repeat((i % 7) as usize));
            let d = data(Dtype::int(8, true, false), vec![], (7 * i - 300).to_le_bytes().to_vec());
            (name, Node::Data(d))
        })
        .collect();
    Group {
        children,
        ..Group::default()
    }
}

fn d2() -> (Vec<u8>, Report) {
    let ix = Index {
        heap: HeapParams {
            width: 2,
            start: 256,
            max_direct: 512,
            bits: 32,
            max_managed: 512,
            id_len: 7,
            checksum_blocks: true,
        },
        order: true,
        name_node: 64,
        order_node: 128,
        hash_init: 0,
    };
    let (w, r) = write_dense_tree(&d2_tree(), 2, S8, &|p| Dense {
        links: (p == "/").then_some(ix),
        attrs: None,
    });
    (w.bytes, r)
}

fn d2c() -> Vec<u8> {
    write_tree(&d2_tree(), &Style::new(2, S8)).bytes
}

/// D3's tree: links `a`, `b`, `ccc`, `dddd` to scalar i32 data sets; attributes `n` (scalar) and `w` (16 f64).
fn d3_tree() -> Group {
    let children = ["a", "b", "ccc", "dddd"]
        .iter()
        .enumerate()
        .map(|(i, n)| {
            let d = data(
                Dtype::int(4, true, false),
                vec![],
                (i as i32 * 11 - 4).to_le_bytes().to_vec(),
            );
            (n.to_string(), Node::Data(d))
        })
        .collect();
    let w: Vec<f64> = (0..16).map(|i| (i as f64).sqrt()).collect();
    Group {
        attrs: vec![
            attr("n", Dtype::int(4, true, false), vec![], 42i32.to_le_bytes().to_vec()),
            attr("w", Dtype::ieee(8, false), vec![16], f64s(&w)),
        ],
        children,
        ..Group::default()
    }
}

fn d3() -> (Vec<u8>, Report) {
    let heap = HeapParams {
        width: 4,
        start: 256,
        max_direct: 256,
        bits: 16,
        max_managed: 64,
        id_len: 7,
        checksum_blocks: false,
    };
    let links = Index {
        heap,
        order: false,
        name_node: 128,
        order_node: 128,
        hash_init: 0,
    };
    let attrs = Index {
        heap: HeapParams {
            max_managed: 32,
            id_len: 8,
            ..heap
        },
        ..links
    };
    let (w, r) = write_dense_tree(&d3_tree(), 3, S2, &|p| {
        if p == "/" {
            Dense {
                links: Some(links),
                attrs: Some(attrs),
            }
        } else {
            Dense::default()
        }
    });
    (w.bytes, r)
}

fn d3c() -> Vec<u8> {
    write_tree(&d3_tree(), &Style::new(3, S2)).bytes
}

// ---------------------------------------------------------------------------------------------------------------------
// Reading.

fn hex(b: &[u8]) -> String {
    b.iter().fold(String::new(), |mut s, x| {
        let _ = write!(s, "{x:02x}");
        s
    })
}

fn child_path(path: &str, name: &str) -> String {
    if path == "/" {
        format!("/{name}")
    } else {
        format!("{path}/{name}")
    }
}

/// Every path, its children in order, its attributes (name, datatype, shape, bytes) in order and its data; the lists of
/// the paths in `unordered` sorted by name.
fn dump(f: &File, path: &str, unordered: &[&str], out: &mut String) -> rcfd_core::Result<()> {
    let o = f.object(path)?;
    let sorted = unordered.contains(&path);
    let _ = writeln!(out, "{path} group={} data={}", o.is_group(), o.is_dataset());
    let mut names = o.attribute_names()?;
    if sorted {
        names.sort();
    }
    for n in names {
        let v = o.attribute(&n)?;
        let _ = writeln!(out, "  @{n} {:?} {:?} {}", v.dtype, v.shape(), hex(v.bytes()));
    }
    if o.is_dataset() {
        let v = o.read()?;
        let _ = writeln!(out, "  = {:?} {:?} {}", v.dtype, v.shape(), hex(v.bytes()));
    }
    if o.is_group() {
        let mut kids = o.children()?;
        if sorted {
            kids.sort();
        }
        for k in kids {
            dump(f, &child_path(path, &k), unordered, out)?;
        }
    }
    Ok(())
}

fn dump_bytes(b: &[u8], unordered: &[&str]) -> rcfd_core::Result<String> {
    let f = File::from_bytes(b.to_vec())?;
    let mut s = String::new();
    dump(&f, "/", unordered, &mut s)?;
    Ok(s)
}

/// The root's links and attribute names only (D2's walk in N1 and N2).
fn light(b: &[u8]) -> rcfd_core::Result<usize> {
    let f = File::from_bytes(b.to_vec())?;
    let r = f.root()?;
    Ok(r.children()?.len() + r.attribute_names()?.len())
}

// ---------------------------------------------------------------------------------------------------------------------
// C1 to C5.

#[test]
fn c1_dense_links_and_attributes_read_as_their_compact_form() {
    let (b, rep) = d1(0);
    let dense = dump_bytes(&b, &["/d00"]);
    let compact = dump_bytes(&d1c(), &["/d00"]);
    let ok = matches!((&dense, &compact), (Ok(a), Ok(c)) if a == c);
    println!(
        "C1: D1 {} bytes, links heap root rows {}, root attributes stored {:?}; dense {} lines, compact {} lines; equal {ok}: {}",
        b.len(),
        rep.heap("/:links:heap").root_rows,
        rep.heap("/:attrs:heap").stored,
        dense.as_ref().map_or(0, |s| s.lines().count()),
        compact.as_ref().map_or(0, |s| s.lines().count()),
        row(ok)
    );
    if !ok {
        println!("dense: {dense:?}\ncompact: {compact:?}");
    }
    assert!(ok);
}

#[test]
fn c2_indirect_blocks_and_deep_btrees() {
    let (b, rep) = d2();
    let dense = dump_bytes(&b, &[]);
    let compact = dump_bytes(&d2c(), &[]);
    let equal = matches!((&dense, &compact), (Ok(a), Ok(c)) if a == c);
    let h = rep.heap("/:links:heap");
    let depth = rep.tree("/:links:name").depth;
    let ok = equal && h.child_indirect >= 1 && depth >= 2;
    println!(
        "C2: D2 {} bytes; root rows {}, child indirect blocks {}, direct blocks {}; name index depth {depth}, creation \
         order index depth {}; dense {} lines; equal {equal}: {}",
        b.len(),
        h.root_rows,
        h.child_indirect,
        h.direct.len(),
        rep.tree("/:links:order").depth,
        dense.as_ref().map_or(0, |s| s.lines().count()),
        row(ok)
    );
    if !equal {
        println!(
            "dense: {:?}",
            dense.as_ref().map(|s| s.lines().take(8).collect::<Vec<_>>())
        );
    }
    assert!(ok);
}

#[test]
fn c3_tiny_and_directly_accessed_huge_objects() {
    let (b, rep) = d3();
    let dense = dump_bytes(&b, &["/"]);
    let compact = dump_bytes(&d3c(), &["/"]);
    let equal = matches!((&dense, &compact), (Ok(a), Ok(c)) if a == c);
    let links = &rep.heap("/:links:heap").stored;
    let attrs = &rep.heap("/:attrs:heap").stored;
    let ok = equal && links.contains(&Stored::Tiny) && attrs.contains(&Stored::HugeDirect);
    println!(
        "C3: D3 {} bytes; links {links:?}; attributes {attrs:?}; equal {equal}: {}",
        b.len(),
        row(ok)
    );
    if !equal {
        println!("dense: {dense:?}\ncompact: {compact:?}");
    }
    assert!(ok);
}

/// Add 1 to the u32 at `at` (wrapping).
fn bump(b: &mut [u8], at: usize) {
    let v = u32::from_le_bytes([b[at], b[at + 1], b[at + 2], b[at + 3]]).wrapping_add(1);
    b[at..at + 4].copy_from_slice(&v.to_le_bytes());
}

fn refused(r: rcfd_core::Result<Vec<String>>, sec: &str) -> bool {
    matches!(r, Err(e) if e.to_string().contains(&format!("section {sec})")))
}

#[test]
#[ignore = "ADR 1213 Amendment 1: set-up defect (the record index assumed 12 links, D1 has 11); kept as a record, corrected by c4b"]
fn c4_name_hashes_are_checked() {
    let (base, rep) = d1(0);
    let mut out = Vec::new();
    // the last type 5 record of the root's name index, its hash plus 1
    let leaf = rep.tree("/:links:name").leaves[0];
    let mut b = base.clone();
    bump(&mut b, leaf.0 + 6 + 11 * 11);
    resum(&mut b, leaf);
    out.push(refused(
        File::from_bytes(b).and_then(|f| f.root()?.children()),
        "III.A.2",
    ));
    // the last type 8 record of the root's attribute name index, its hash (bytes 13 to 16) plus 1
    let leaf = rep.tree("/:attrs:name").leaves[0];
    let mut b = base.clone();
    bump(&mut b, leaf.0 + 6 + 17 * 10 + 13);
    resum(&mut b, leaf);
    out.push(refused(
        File::from_bytes(b).and_then(|f| f.root()?.attribute_names()),
        "III.A.2",
    ));
    // every type 5 hash with initial value 1
    let (b, _) = d1(1);
    out.push(refused(
        File::from_bytes(b).and_then(|f| f.root()?.children()),
        "III.A.2",
    ));
    let n = out.iter().filter(|&&x| x).count();
    let ok = n == 3;
    println!("C4: {out:?}; {n} of 3 refused naming III.A.2: {}", row(ok));
    assert!(ok);
}

/// Row C4b of ADR 1213 Amendment 1: C4's three cases, the first on the last record of the name index as D1's tree
/// gives it.
#[test]
fn c4b_name_hashes_are_checked_corrected() {
    let (base, rep) = d1(0);
    let links = d1_tree().children.len();
    let attrs = d1_tree().attrs.len();
    let mut out = Vec::new();
    let leaf = rep.tree("/:links:name").leaves[0];
    let mut b = base.clone();
    bump(&mut b, leaf.0 + 6 + 11 * (links - 1));
    resum(&mut b, leaf);
    out.push(refused(
        File::from_bytes(b).and_then(|f| f.root()?.children()),
        "III.A.2",
    ));
    let leaf = rep.tree("/:attrs:name").leaves[0];
    let mut b = base.clone();
    bump(&mut b, leaf.0 + 6 + 17 * (attrs - 1) + 13);
    resum(&mut b, leaf);
    out.push(refused(
        File::from_bytes(b).and_then(|f| f.root()?.attribute_names()),
        "III.A.2",
    ));
    let (b, _) = d1(1);
    out.push(refused(
        File::from_bytes(b).and_then(|f| f.root()?.children()),
        "III.A.2",
    ));
    let n = out.iter().filter(|&&x| x).count();
    let ok = n == 3;
    println!(
        "C4b: {links} links, {attrs} attributes; {out:?}; {n} of 3 refused naming III.A.2: {}",
        row(ok)
    );
    assert!(ok);
}

#[test]
fn c5_refusals_where_dense_storage_is_parsed() {
    let (base, rep) = d1(0);
    let heap = rep.heap("/:links:heap").header;
    let names = rep.tree("/:links:name");
    let attrs = rep.tree("/:attrs:name");
    type Edit = Box<dyn Fn(&mut Vec<u8>)>;
    let cases: Vec<(&str, bool, &str, Edit)> = vec![
        (
            "filtered heap",
            true,
            "III.G",
            Box::new(move |b| {
                b[heap.0 + 7] = 8;
                resum(b, heap);
            }),
        ),
        (
            "heap version 1",
            true,
            "III.G",
            Box::new(move |b| {
                b[heap.0 + 4] = 1;
                resum(b, heap);
            }),
        ),
        (
            "heap ID type 3",
            true,
            "III.G",
            Box::new({
                let leaf = names.leaves[0];
                move |b| {
                    b[leaf.0 + 6 + 4] = 0x30;
                    resum(b, leaf);
                }
            }),
        ),
        (
            "B-tree type 8 where 5 is expected",
            true,
            "III.A.2",
            Box::new({
                let h = names.header;
                move |b| {
                    b[h.0 + 5] = 8;
                    resum(b, h);
                }
            }),
        ),
        (
            "B-tree total one too many",
            true,
            "III.A.2",
            Box::new({
                let h = names.header;
                move |b| {
                    b[h.0 + 26] += 1;
                    resum(b, h);
                }
            }),
        ),
        (
            "shared attribute message",
            false,
            "IV.A.2",
            Box::new({
                let leaf = attrs.leaves[0];
                move |b| {
                    b[leaf.0 + 6 + 8] |= 2;
                    resum(b, leaf);
                }
            }),
        ),
        (
            "leaf node version 1",
            true,
            "III.A.2",
            Box::new({
                let leaf = names.leaves[0];
                move |b| {
                    b[leaf.0 + 4] = 1;
                    resum(b, leaf);
                }
            }),
        ),
    ];
    let mut n = 0;
    for (what, links, sec, edit) in &cases {
        let mut b = base.clone();
        edit(&mut b);
        let (opened, r) = match File::from_bytes(b) {
            Ok(f) => {
                let r = f
                    .root()
                    .and_then(|o| if *links { o.children() } else { o.attribute_names() });
                (true, r)
            }
            Err(e) => (false, Err(e)),
        };
        let r = r.map_err(|e| {
            println!("  {what}: {e}");
            e
        });
        let good = opened && refused(r, sec);
        n += usize::from(good);
        println!("  {what}: opened {opened}, refused naming {sec}: {good}");
    }
    let ok = n == cases.len();
    println!("C5: {n} of {} refusals where parsed: {}", cases.len(), row(ok));
    assert!(ok);
}

// ---------------------------------------------------------------------------------------------------------------------
// N1, N2.

/// The full walk (D1, D3) or the light one (D2), under `catch_unwind`: None for a panic, else whether it gave an error.
fn walk(b: &[u8], full: Option<&[&str]>) -> Option<bool> {
    catch_unwind(AssertUnwindSafe(|| match full {
        Some(u) => dump_bytes(b, u).is_err(),
        None => light(b).is_err(),
    }))
    .ok()
}

/// A prefix of `full` with its end-of-file address set to its length and the superblock checksum written again
/// (superblock 2 or 3: end of file at 12 + 2 O, checksum at 12 + 4 O).
fn patched(full: &[u8], n: usize, so: usize) -> Vec<u8> {
    let mut b = full[..n].to_vec();
    let (eof, ck) = (12 + 2 * so, 12 + 4 * so);
    if n >= ck + 4 {
        b[eof..eof + so].copy_from_slice(&(n as u64).to_le_bytes()[..so]);
        let s = lookup3(&b[..ck], 0);
        b[ck..ck + 4].copy_from_slice(&s.to_le_bytes());
    }
    b
}

/// A fixture of N1: name, bytes, size of offsets, the paths of the full walk (None: the light walk).
type Truncated<'a> = (&'a str, Vec<u8>, usize, Option<&'a [&'a str]>);
/// A fixture of N2: name, bytes, the builder's report, the paths of the full walk.
type Corrupted<'a> = (&'a str, &'a Vec<u8>, &'a Report, Option<&'a [&'a str]>);

#[test]
fn n1_every_truncation_is_an_error_without_a_panic() {
    let files: [Truncated; 3] = [
        ("D1", d1(0).0, 8, Some(&["/d00"])),
        ("D2", d2().0, 8, None),
        ("D3", d3().0, 2, Some(&["/"])),
    ];
    let (mut panics, mut plain_ok, mut tried) = (0, 0, 0);
    for (name, b, so, full) in &files {
        let mut p = 0;
        for n in 0..b.len() {
            if *name != "D2" {
                match walk(&b[..n], *full) {
                    None => p += 1,
                    Some(false) => plain_ok += 1,
                    Some(true) => {}
                }
            }
            if walk(&patched(b, n, *so), *full).is_none() {
                p += 1;
            }
            tried += 1;
        }
        println!("  {name}: {} prefixes, {p} panics", b.len());
        panics += p;
    }
    let ok = panics == 0 && plain_ok == 0;
    println!(
        "N1: {tried} prefixes, {panics} panics, {plain_ok} plain prefixes read without an error: {}",
        row(ok)
    );
    assert!(ok);
}

#[test]
fn n2_every_corrupted_byte_is_handled() {
    let (b1, r1) = d1(0);
    let (b2, r2) = d2();
    let (b3, r3) = d3();
    let files: [Corrupted; 3] = [
        ("D1", &b1, &r1, Some(&["/d00"])),
        ("D2", &b2, &r2, None),
        ("D3", &b3, &r3, Some(&["/"])),
    ];
    let (mut panics, mut missed, mut covered) = (0, 0, 0);
    for (name, b, rep, full) in &files {
        let ranges = rep.ranges();
        let (mut p, mut m, mut c) = (0, 0, 0);
        for i in 0..b.len() {
            let mut x = b.to_vec();
            x[i] ^= 0xff;
            let r = walk(&x, *full);
            let inside = ranges.iter().any(|&(a, e)| (a..e).contains(&i));
            match r {
                None => p += 1,
                Some(false) if inside => m += 1,
                _ => {}
            }
            c += usize::from(inside);
        }
        println!("  {name}: {} bytes, {c} in checksummed ranges of this part, {p} panics, {m} such bytes read without an error", b.len());
        panics += p;
        missed += m;
        covered += c;
    }
    let ok = panics == 0 && missed == 0;
    println!(
        "N2: {covered} checksummed bytes, {panics} panics, {missed} read without an error: {}",
        row(ok)
    );
    assert!(ok);
}

// ---------------------------------------------------------------------------------------------------------------------
// S1.

#[test]
fn s1_dense_builder_bytes_match_the_specification() {
    let (b1, r1) = d1(0);
    let (b2, r2) = d2();
    let (_, r3) = d3();
    let mut bad = Vec::new();
    let mut check = |what: String, ok: bool| {
        if !ok {
            bad.push(what);
        }
    };
    let at = |b: &[u8], i: usize, sig: &[u8]| b[i..i + 4] == *sig && b[i + 4] == 0;
    let h = r1.heap("/:links:heap");
    check("FRHP".into(), at(&b1, h.header.0, b"FRHP"));
    check("FHDB".into(), at(&b1, h.direct[0].0, b"FHDB"));
    for (label, t) in [
        ("/:links:name", 5),
        ("/:links:order", 6),
        ("/:attrs:name", 8),
        ("/:attrs:order", 9),
        ("/:attrs:heap:huge", 1),
    ] {
        let tr = r1.tree(label);
        check(
            format!("BTHD {label}"),
            at(&b1, tr.header.0, b"BTHD") && b1[tr.header.0 + 5] == t,
        );
        check(format!("BTLF {label}"), at(&b1, tr.leaves[0].0, b"BTLF"));
    }
    let h2 = r2.heap("/:links:heap");
    check("FHIB".into(), at(&b2, h2.indirect[0].0, b"FHIB"));
    check("BTIN".into(), at(&b2, r2.tree("/:links:name").internals[0].0, b"BTIN"));
    // heap ID first bytes: managed 0x00, huge 0x10, tiny 0x2N
    let ha = r1.heap("/:attrs:heap");
    for (id, s) in ha.ids.iter().zip(&ha.stored) {
        check(
            format!("ID {s:?}"),
            id[0] == if *s == Stored::Managed { 0 } else { 0x10 },
        );
    }
    let hl = r3.heap("/:links:heap");
    for (id, s) in hl.ids.iter().zip(&hl.stored) {
        if *s == Stored::Tiny {
            // the link message of a one-character name with 2-byte offsets: 6 bytes
            check(format!("tiny ID {:02x}", id[0]), id[0] == 0x25);
        }
    }
    // each type 5 record's hash in D1 is lookup3 of the name, initial value 0
    let leaf = r1.tree("/:links:name").leaves[0];
    let tree = d1_tree();
    let mut hashes: Vec<u32> = tree.children.iter().map(|(n, _)| lookup3(n.as_bytes(), 0)).collect();
    hashes.sort();
    for (i, want) in hashes.iter().enumerate() {
        let p = leaf.0 + 6 + 11 * i;
        let got = u32::from_le_bytes([b1[p], b1[p + 1], b1[p + 2], b1[p + 3]]);
        check(format!("hash {i}"), got == *want);
    }
    let ok = bad.is_empty();
    println!("S1: mismatches {bad:?}: {}", row(ok));
    assert!(ok);
}
