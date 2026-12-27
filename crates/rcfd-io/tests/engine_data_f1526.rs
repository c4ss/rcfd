//! ADR 1632 (F-1526): the EPA test data package of the Honda L15B7 engine and the TCC-III record. The tests `a1` and `q1` to
//! `q5` need the fetched package and skip with a line that says so when it is absent (`RCFD_DATA_REQUIRE=1` makes them fail
//! instead); the others are offline, on the manifest and on a workbook made here with numbers of its own.

use rcfd_io::datapack::{sha256_hex, Manifest};
use rcfd_io::engine_data::{
    EnginePackage, EngineRow, Quantity, Sheet, L15B7_DISPLACEMENT_M3, L15B7_FUEL_HEATING_VALUE_J_PER_KG,
};
use std::f64::consts::PI;
use std::path::{Path, PathBuf};
use std::sync::OnceLock;

mod data_gate;

const ID: &str = "f1526-epa-honda-l15b7-tier2";
const HINT: &str = "SKIPPED: the EPA engine data package is not fetched; run \
    python validation-data/fetch.py --manifest validation-data/f1526-engine-manifest.json fetch";

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("..").join("..")
}

fn manifest() -> Manifest {
    Manifest::load(&root().join("validation-data").join("f1526-engine-manifest.json")).unwrap()
}

/// The package below `data`, its checksum compared with the manifest; `None` when it is absent.
fn load(data: &Path) -> Option<EnginePackage> {
    let m = manifest();
    let file = &m.datasets.iter().find(|d| d.id == ID).unwrap().files[0];
    let path = data.join(ID).join(file.path.as_deref().unwrap());
    if !path.exists() {
        println!("{HINT}");
        return data_gate::missing("the EPA engine data package");
    }
    let bytes = std::fs::read(&path).unwrap();
    assert_eq!(sha256_hex(&bytes), file.sha256, "checksum of {}", path.display());
    Some(EnginePackage::from_zip(&bytes).unwrap())
}

fn package() -> Option<&'static EnginePackage> {
    static P: OnceLock<Option<EnginePackage>> = OnceLock::new();
    P.get_or_init(|| load(&root().join("validation-data").join("data")))
        .as_ref()
}

/// Largest relative error of `ratio` against 1 over the rows of all sheets that have one, and their number.
fn worst(p: &EnginePackage, ratio: impl Fn(&EngineRow) -> Option<f64>) -> (f64, usize) {
    let all: Vec<f64> = Sheet::ALL.iter().flat_map(|s| p.rows(*s)).filter_map(ratio).collect();
    assert!(all.iter().all(|r| r.is_finite()));
    (all.iter().map(|r| (r - 1.0).abs()).fold(0.0, f64::max), all.len())
}

/// Brake power, W.
fn power(r: &EngineRow) -> f64 {
    r.torque_nm() * r.speed_rpm() * PI / 30.0
}

#[test]
fn a1_the_row_of_the_acceptance() {
    let Some(p) = package() else { return };
    let hit: Vec<&EngineRow> = p
        .rows(Sheet::HighLoadInitial)
        .iter()
        .filter(|r| r.speed_rpm().round() == 1502.0)
        .collect();
    assert_eq!(hit.len(), 1);
    let r = hit[0];
    let intake = r.get(Quantity::IntakeManifoldPress).unwrap();
    println!(
        "A1: row {}: {} rpm, {} Nm, {} bar, {intake} kPa",
        r.sheet_row,
        r.speed_rpm(),
        r.torque_nm(),
        r.bmep_bar()
    );
    assert_eq!(r.sheet_row, 11);
    assert!((r.torque_nm() - 196.5).abs() <= 0.05);
    assert!((r.bmep_bar() - 16.5).abs() <= 0.05);
    assert!((intake - 139.8).abs() <= 0.05);
}

#[test]
fn a2_no_data_file_is_meant_for_the_repository() {
    let ignore = std::fs::read_to_string(root().join("validation-data").join(".gitignore")).unwrap();
    assert!(ignore.lines().any(|l| l.trim() == "data/"));
    for d in &manifest().datasets {
        assert!(d.files.iter().all(|f| f.local.is_none()), "{}", d.id);
    }
}

#[test]
fn a3_absent_data_skip_with_a_clear_word() {
    assert!(HINT.starts_with("SKIPPED") && HINT.contains("fetch.py --manifest"));
    let on = data_gate::required(std::env::var("RCFD_DATA_REQUIRE").ok().as_deref());
    let got = std::panic::catch_unwind(|| load(&root().join("validation-data").join("data-does-not-exist")).is_none());
    assert_eq!(got.ok(), if on { None } else { Some(true) });
}

#[test]
fn q1_rows_per_sheet() {
    let Some(p) = package() else { return };
    assert_eq!(Sheet::ALL.map(|s| p.rows(s).len()), [190, 25, 65, 65]);
    for s in Sheet::ALL {
        assert!(p.rows(s).iter().enumerate().all(|(i, r)| r.sheet_row as usize == i + 6));
    }
    assert!(p
        .rows(Sheet::HighLoadInitial)
        .iter()
        .all(|r| r.get(Quantity::FuelMeterFlow).is_none()));
}

#[test]
fn q2_bmep_is_torque_over_displacement() {
    let Some(p) = package() else { return };
    let (e, n) = worst(p, |r| {
        Some(4.0 * PI * r.torque_nm() / L15B7_DISPLACEMENT_M3 / (r.bmep_bar() * 1e5))
    });
    println!("Q2: {n} rows, {e:.2e}");
    assert_eq!(n, 345);
    assert!(e <= 1e-12);
}

#[test]
fn q3_bsfc_is_fuel_flow_over_power() {
    let Some(p) = package() else { return };
    let (e, n) = worst(p, |r| {
        let bsfc = r.get(Quantity::Bsfc)?;
        let flow = r
            .get(Quantity::FuelMeterFlow)
            .or(r.get(Quantity::InjectorFuelFlow))
            .unwrap();
        Some(flow * 3.6e6 / power(r) / bsfc)
    });
    println!("Q3: {n} rows, {e:.2e}");
    assert_eq!(n, 332);
    assert!(e <= 1e-12);
}

#[test]
fn q4_efficiency_uses_the_recorded_heating_value() {
    let Some(p) = package() else { return };
    let (e, n) = worst(p, |r| {
        // g/kWh to kg/J: 1 / 3.6e9; per cent: 100
        let kg_per_j = r.get(Quantity::Bsfc)? / 3.6e9;
        Some(100.0 / (kg_per_j * L15B7_FUEL_HEATING_VALUE_J_PER_KG) / r.get(Quantity::Bte).unwrap())
    });
    println!("Q4: {n} rows, {e:.2e}");
    assert_eq!(n, 332);
    assert!(e <= 1e-12);
}

#[test]
fn q5_columns_are_those_of_the_parameter_list() {
    let Some(p) = package() else { return };
    let ours: Vec<[String; 4]> = Quantity::ALL
        .iter()
        .map(|q| [q.name(), q.unit(), q.meaning(), q.status()].map(str::to_string))
        .collect();
    assert_eq!(p.parameters(), ours);
}

#[test]
fn m1_manifest_records_source_terms_and_checksums() {
    let m = manifest();
    let problems = m.validate(&root());
    assert!(problems.is_empty(), "{problems:#?}");
    assert_eq!(m.datasets.len(), 5);
    let epa = &m.datasets[0];
    assert_eq!(
        (epa.id.as_str(), epa.status.as_str(), epa.files.len()),
        (ID, "available", 1)
    );
    let f = &epa.files[0];
    assert_eq!(f.url.as_deref().unwrap().split('/').nth(2), Some("www.epa.gov"));
    assert_eq!(f.bytes, 24_874_306);
    assert_eq!(
        f.sha256,
        "52f65436e65b59493eda45a4693a8a457897c367d3cba36fc0cd1efe5cb60cbd"
    );
    assert!(epa.licence.name.contains("non-commercial, scientific and educational"));
    assert!(epa.citation.contains("Version 2018-05"));
    let tcc: Vec<_> = m.datasets[1..]
        .iter()
        .map(|d| {
            assert_eq!(d.status, "unresolved");
            assert!(d.id.starts_with("f1526-tcc3-") && d.unresolved_reason.contains("robots.txt"));
            (d.citation.rsplit("doi:").next().unwrap(), d.licence.spdx.as_str())
        })
        .collect();
    assert_eq!(
        tcc,
        [
            ("10.7302/Z2MS3QP3", "CC-BY-4.0"),
            ("10.7302/Z2H41PCD", "CC-BY-4.0"),
            ("10.7302/Z2CC0XNP", "CC-BY-4.0"),
            ("10.7302/Z2HQ3X4S", "CC0-1.0"),
        ]
    );
}

// The made workbook. Its numbers are invented.

#[derive(Clone, Debug)]
enum C {
    Text(String),
    Num(f64),
    Empty,
}

type Grid = Vec<Vec<C>>;

fn text(s: &str) -> C {
    C::Text(s.to_string())
}

/// Three title rows, names, units and three data rows, for the columns in `order`. The second data row lacks its BSFC.
fn grid(order: &[Quantity]) -> Grid {
    let mut g = vec![vec![text("a made table")], vec![C::Empty], vec![]];
    g.push(order.iter().map(|q| text(q.name())).collect());
    g.push(order.iter().map(|q| text(q.unit())).collect());
    for r in 0..3 {
        g.push(
            order
                .iter()
                .map(|q| match (r, q) {
                    (1, Quantity::Bsfc) => C::Empty,
                    _ => C::Num(value(r, *q)),
                })
                .collect(),
        );
    }
    g
}

fn value(row: usize, q: Quantity) -> f64 {
    (row as f64 + 1.0) * 100.0 / 3.0 - (q as usize as f64) * 0.7
}

fn order(sheet: Sheet) -> Vec<Quantity> {
    let mut o = Quantity::ALL.to_vec();
    match sheet {
        Sheet::SteadyState => {}
        Sheet::SteadyStateWithTransmission => o.reverse(),
        Sheet::HighLoadInitial => o.retain(|q| *q != Quantity::FuelMeterFlow),
        Sheet::HighLoadFinal => o.rotate_left(7),
    }
    o
}

fn parameter_grid() -> Grid {
    let mut g = vec![vec![], vec![], vec![]];
    g.push(["Name", "Units", "Description", "Status"].map(text).to_vec());
    g.push(["Speed", "rpm", "Speed & <more>", "\"ok\""].map(text).to_vec());
    g
}

/// The sheets of the made workbook by name.
fn sheets() -> Vec<(String, Grid)> {
    let mut s = vec![("Test Parameter List".to_string(), parameter_grid())];
    s.extend(Sheet::ALL.map(|x| (x.name().to_string(), grid(&order(x)))));
    s
}

fn letters(i: usize) -> String {
    let c = |k: usize| char::from(b'A' + k as u8);
    if i < 26 {
        c(i).to_string()
    } else {
        format!("{}{}", c(i / 26 - 1), c(i % 26))
    }
}

/// `declared`: the unpacked size written into the directory instead of the true one.
fn zip(files: &[(String, Vec<u8>)], deflate: bool, declared: Option<u32>) -> Vec<u8> {
    let (mut out, mut directory) = (Vec::new(), Vec::new());
    let half = |v: usize| (v as u16).to_le_bytes();
    let word = |v: usize| (v as u32).to_le_bytes();
    for (name, bytes) in files {
        let at = out.len();
        let packed = if deflate {
            miniz_oxide::deflate::compress_to_vec(bytes, 6)
        } else {
            bytes.clone()
        };
        let mut common = Vec::new(); // from the flags to the length of the extra field
        common.extend(half(0));
        common.extend(half(if deflate { 8 } else { 0 }));
        common.extend([0; 8]); // time, date and a checksum that the reader does not use: the package has its SHA-256
        common.extend(word(packed.len()));
        common.extend(declared.unwrap_or(bytes.len() as u32).to_le_bytes());
        common.extend(half(name.len()));
        common.extend(half(0));
        out.extend(b"PK\x03\x04\x14\x00");
        out.extend(&common);
        out.extend(name.as_bytes());
        out.extend(packed);
        directory.extend(b"PK\x01\x02\x14\x00\x14\x00");
        directory.extend(&common);
        directory.extend([0; 10]); // comment, disk, attributes
        directory.extend(word(at));
        directory.extend(name.as_bytes());
    }
    let at = out.len();
    out.extend(&directory);
    out.extend(b"PK\x05\x06\0\0\0\0");
    out.extend(half(files.len()));
    out.extend(half(files.len()));
    out.extend(word(directory.len()));
    out.extend(word(at));
    out.extend(half(0));
    out
}

fn build(sheets: &[(String, Grid)], deflate: bool, declared: Option<u32>) -> Vec<u8> {
    let escape = |s: &str| {
        s.replace('&', "&amp;")
            .replace('<', "&lt;")
            .replace('>', "&gt;")
            .replace('"', "&quot;")
    };
    let mut strings: Vec<String> = Vec::new();
    let (mut book, mut rels) = (String::from("<workbook><sheets>"), String::from("<Relationships>"));
    let mut files = Vec::new();
    for (k, (name, grid)) in sheets.iter().enumerate() {
        // the relation ids run against the order of the files, so that neither order can stand in for the relation
        let id = sheets.len() - k;
        book += &format!("<sheet name=\"{name}\" sheetId=\"{id}\" r:id=\"rId{id}\"/>");
        rels += &format!("<Relationship Id=\"rId{id}\" Target=\"worksheets/sheet{k}.xml\"/>");
        let mut xml = String::from("<worksheet><cols><col min=\"1\"/></cols><sheetData>");
        for (r, cells) in grid.iter().enumerate() {
            xml += &format!("<row r=\"{}\" spans=\"1:31\">", r + 1);
            for (c, cell) in cells.iter().enumerate() {
                let place = format!("{}{}", letters(c), r + 1);
                xml += &match cell {
                    C::Empty => format!("<c r=\"{place}\" s=\"1\"/>"),
                    C::Num(v) => format!("<c r=\"{place}\" s=\"1\"><v>{v}</v></c>"),
                    C::Text(t) => {
                        strings.push(format!("<si><t>{}</t></si>", escape(t)));
                        format!("<c r=\"{place}\" t=\"s\"><v>{}</v></c>", strings.len() - 1)
                    }
                };
            }
            xml += "</row>";
        }
        xml += "</sheetData></worksheet>";
        files.push((format!("xl/worksheets/sheet{k}.xml"), xml.into_bytes()));
    }
    book += "</sheets></workbook>";
    rels += "</Relationships>";
    files.push(("xl/workbook.xml".into(), book.into_bytes()));
    files.push(("xl/_rels/workbook.xml.rels".into(), rels.into_bytes()));
    files.push((
        "xl/sharedStrings.xml".into(),
        format!("<sst>{}</sst>", strings.concat()).into_bytes(),
    ));
    let workbook = zip(&files, deflate, None);
    let outer = [
        ("1- Contents.docx".to_string(), b"no workbook".to_vec()),
        ("4- A Made Engine - Test Data.xlsx".to_string(), workbook),
    ];
    zip(&outer, deflate, declared)
}

#[test]
fn s1_a_made_workbook_comes_back_bit_for_bit() {
    for deflate in [false, true] {
        let p = EnginePackage::from_zip(&build(&sheets(), deflate, None)).unwrap();
        for s in Sheet::ALL {
            let rows = p.rows(s);
            assert_eq!(rows.len(), 3, "{s:?}");
            for (r, row) in rows.iter().enumerate() {
                assert_eq!(row.sheet_row as usize, r + 6);
                assert_eq!(row.speed_rpm().to_bits(), value(r, Quantity::Speed).to_bits());
                assert_eq!(row.torque_nm().to_bits(), value(r, Quantity::Torque).to_bits());
                assert_eq!(row.bmep_bar().to_bits(), value(r, Quantity::Bmep).to_bits());
                for q in Quantity::ALL {
                    let absent = (r == 1 && *q == Quantity::Bsfc) || !order(s).contains(q);
                    let want = (!absent).then(|| value(r, *q).to_bits());
                    assert_eq!(row.get(*q).map(f64::to_bits), want, "{s:?} row {r} {q:?}");
                }
            }
        }
        assert_eq!(p.parameters(), [["Speed", "rpm", "Speed & <more>", "\"ok\""]]);
    }
}

/// The message with which the made workbook is refused after `edit` changed its sheet "Steady State".
fn refused(edit: impl Fn(&mut Grid)) -> String {
    let mut s = sheets();
    edit(&mut s[1].1);
    match EnginePackage::from_zip(&build(&s, true, None)) {
        Ok(_) => panic!("accepted"),
        Err(e) => e.to_string(),
    }
}

#[test]
fn n1_wrong_tables_and_archives_are_refused() {
    let says = |m: String, want: &str| assert!(m.contains(want), "'{m}' does not say '{want}'");
    // column 17 is the intake manifold pressure, 1 the torque
    says(
        refused(|g| g[4][17] = text("bar")),
        "'Intake Manifold Press' has the unit",
    );
    says(refused(|g| g[4][17] = C::Empty), "'Intake Manifold Press' has the unit");
    says(refused(|g| g[3][17] = text("Boost")), "unknown column 'Boost'");
    says(refused(|g| g[3][17] = text("Torque")), "'Torque' appears twice");
    says(refused(|g| g[3][17] = C::Num(1.0)), "is not a name");
    says(refused(|g| g[3][17] = C::Empty), "'Intake Manifold Press' is missing");
    says(refused(|g| g[6].push(C::Num(1.0))), "has no column name");
    says(refused(|g| g[6][17] = text("n/a")), "is not a number");
    says(refused(|g| g[6][1] = C::Empty), "has no Torque");
    says(refused(|g| g.truncate(5)), "no data rows");

    let mut s = sheets();
    s.remove(3);
    let e = EnginePackage::from_zip(&build(&s, true, None)).unwrap_err();
    says(e.to_string(), "no sheet 'High Load Initial'");

    let e = EnginePackage::from_zip(&build(&sheets(), true, Some(u32::MAX))).unwrap_err();
    says(e.to_string(), "over the limit");
    let e = EnginePackage::from_zip(&build(&sheets(), true, Some(100))).unwrap_err();
    says(e.to_string(), "does not unpack");

    let whole = build(&sheets(), true, None);
    for n in 0..whole.len() {
        assert!(EnginePackage::from_zip(&whole[..n]).is_err(), "cut to {n} bytes");
    }
}
