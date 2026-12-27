//! Measured engine data (F-1526, ADR 1632): the "Test Data Package" of the US EPA for the 2016 Honda 1.5 L L15B7 engine
//! on Tier 2 fuel, version 2018-05, read from the zip file as the EPA distributes it.
//!
//! The package is fetched by the user (`validation-data/f1526-engine-manifest.json`, with its terms) and never committed.
//! Columns are found by name and their units are checked against the package's own parameter list; an empty cell is `None`.
//! All values are in the units of the source ([`Quantity::unit`]).

use rcfd_core::{Error, Result};
use std::collections::BTreeMap;

/// Displacement behind the BMEP column, m^3: `4 pi torque / BMEP` gives 1495.0 cm^3 in every row (ADR 1632, Q2).
pub const L15B7_DISPLACEMENT_M3: f64 = 1495.0e-6;
/// Net heating value behind the BTE column, J/kg: the 18443 BTU/lb of the package's fuel analysis 25842.
pub const L15B7_FUEL_HEATING_VALUE_J_PER_KG: f64 = 42.898e6;

/// Largest unpacked size of one entry of an archive, bytes (the real workbook's largest sheet has 0.26 MB).
const MAX_ENTRY_BYTES: usize = 64 << 20;
const WORKBOOK_SUFFIX: &str = "Test Data.xlsx";
const PARAMETER_SHEET: &str = "Test Parameter List";
/// Row of the names in every sheet; the units follow in the next row and the data after that.
const NAME_ROW: u32 = 4;

/// The four tables of the workbook.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Sheet {
    /// Averages at held speed and pedal, stoichiometric.
    SteadyState,
    /// Idle and lowest loads, driven through the car's transmission.
    SteadyStateWithTransmission,
    /// At least 0.5 s within 2 s of reaching the wanted torque, before enrichment. Short-time values.
    HighLoadInitial,
    /// After the engine control has settled, often rich and with less torque.
    HighLoadFinal,
}

impl Sheet {
    /// All sheets in the workbook's order.
    pub const ALL: [Sheet; 4] = [
        Sheet::SteadyState,
        Sheet::SteadyStateWithTransmission,
        Sheet::HighLoadInitial,
        Sheet::HighLoadFinal,
    ];

    /// Name in the workbook.
    pub fn name(self) -> &'static str {
        match self {
            Sheet::SteadyState => "Steady State",
            Sheet::SteadyStateWithTransmission => "Steady State with Transmission",
            Sheet::HighLoadInitial => "High Load Initial",
            Sheet::HighLoadFinal => "High Load Final",
        }
    }
}

macro_rules! quantities {
    ($($id:ident, $name:literal, $unit:literal, $meaning:literal, $status:literal;)*) => {
        /// A column of the workbook. Names, units, meanings and calibration status are those of its sheet "Test Parameter
        /// List", rows 5 to 35, in that order.
        #[derive(Debug, Clone, Copy, PartialEq, Eq)]
        #[repr(usize)]
        pub enum Quantity {
            $(#[doc = concat!($meaning, ", ", $unit)] $id,)*
        }

        impl Quantity {
            /// All quantities in the order of the parameter list.
            pub const ALL: &'static [Quantity] = &[$(Quantity::$id),*];

            fn record(self) -> [&'static str; 4] {
                match self { $(Quantity::$id => [$name, $unit, $meaning, $status],)* }
            }
        }
    };
}

quantities! {
    Speed, "Speed", "rpm", "Dynamometer (and thus Engine) Speed", "Calibration to a Standard";
    Torque, "Torque", "Nm", "Torque Measured with Inline Torque Sensor", "Calibration to a Standard";
    Bmep, "BMEP", "bar", "Brake Mean Effective Pressure", "Calculated";
    CellTemp, "Cell Temp", "degC", "Air Temperature Measured in the Test Cell", "Verification to a Standard";
    CellPress, "Cell Press", "kPaA", "Barometric Pressure Measured in the Test Cell", "Calibration to a Standard";
    Bsfc, "BSFC", "g/kW-hr", "Brake Specific Fuel Consumption", "Calculated";
    Bte, "BTE", "%", "Brake Thermal Efficiency", "Calculated";
    FuelMeterFlow, "Fuel Meter Flow", "g/s", "Fuel Flow Measured with Flow Meter", "Calibration to a Standard";
    InjectorFuelFlow, "Injector Fuel Flow", "g/s", "Fuel Flow Estimate from Injector Calibration", "Calculated";
    FuelRailPress, "Fuel Rail Press", "MPaG", "Fuel Rail Pressure", "Reference Only";
    SparkTiming, "Spark Timing", "CAD BTDC", "Average Spark Timing Across all Cylinders", "Reference Only";
    CoolantTemp, "Coolant Temp", "degC", "Coolant Temperature", "Verification to a Standard";
    OilSumpTemp, "Oil Sump Temp", "degC", "Oil Temperature", "Verification to a Standard";
    CacInletPress, "CAC Inlet Press", "kPaA", "Pressure Measured at Charge Air Cooler Inlet", "Calibration to a Standard";
    CacInletTemp, "CAC Inlet Temp", "degC", "Temperature Measured at Charge Air Cooler Inlet", "Verification to a Standard";
    CacOutletPress, "CAC Outlet Press", "kPaA", "Pressure Measured at Charge Air Cooler Outlet", "Calibration to a Standard";
    CacOutletTemp, "CAC Outlet Temp", "degC", "Temperature Measured at Charge Air Cooler Outlet", "Verification to a Standard";
    IntakeManifoldPress, "Intake Manifold Press", "kPaA", "Pressure Measured in the Intake Manifold", "Calibration to a Standard";
    IntakeManifoldTemp, "Intake Manifold Temp", "degC", "Temperature Measured in the Intake Manifold", "Verification to a Standard";
    TurbineInletPress, "Turbine Inlet Press", "kPaA", "Pressure Measured at Turbocharger Turbine Inlet", "Calibration to a Standard";
    TurbineInletTemp, "Turbine Inlet Temp", "degC", "Temperature Measured at Turbocharger Turbine Inlet", "Verification to a Standard";
    CatalystInletPress, "Catalyst Inlet Press", "kPaA", "Pressure Measured at the Inlet to the Catalyst", "Calibration to a Standard";
    CatalystInletTemp, "Catalyst Inlet Temp", "degC", "Temperature Measured at the Inlet to the Catalyst", "Verification to a Standard";
    ExhaustLambda, "Exhaust Lambda", "---", "Measured via Wideband Exhaust Oxygen Sensor", "Reference Only";
    IntakeCamPhase, "Intake Cam Phase", "CAD ADV", "Intake Cam Phaser Advance", "Calculated";
    CompressionStrokeLength, "Compression Stroke Length", "mm", "Estimated Effective Compression Stroke Length from Intake Valve Closing", "Calculated";
    CompressionRatio, "Compression Ratio", "---", "Estimated Effective Compression Ratio from Intake Valve Closing", "Calculated";
    ExhaustCamPhase, "Exhaust Cam Phase", "CAD RET", "Exhaust Cam Phaser Retard", "Calculated";
    ExpansionStrokeLength, "Expansion Stroke Length", "mm", "Estimated Effective Expansion Stroke Length Until Exhaust Valve Opening", "Calculated";
    ExpansionRatio, "Expansion Ratio", "---", "Estimated Effective Expansion Ratio Until Exhaust Valve Opening", "Calculated";
    ValveOverlap, "Valve Overlap", "CAD", "Estimated Valve Timing Overlap from Cam Phase Measurements", "Calculated";
}

impl Quantity {
    /// Column name.
    pub fn name(self) -> &'static str {
        self.record()[0]
    }
    /// Unit as written in the source: `kPaA` absolute, `MPaG` gauge, `CAD` crank angle degrees, `BTDC` before top dead centre.
    pub fn unit(self) -> &'static str {
        self.record()[1]
    }
    /// Description in the source.
    pub fn meaning(self) -> &'static str {
        self.record()[2]
    }
    /// Calibration status in the source.
    pub fn status(self) -> &'static str {
        self.record()[3]
    }
}

/// One measured point.
#[derive(Debug, Clone, PartialEq)]
pub struct EngineRow {
    /// Row number in the workbook's sheet.
    pub sheet_row: u32,
    speed_rpm: f64,
    torque_nm: f64,
    bmep_bar: f64,
    values: Vec<Option<f64>>,
}

impl EngineRow {
    /// Value in the unit of [`Quantity::unit`]; `None` where the source has no such column or an empty cell.
    pub fn get(&self, q: Quantity) -> Option<f64> {
        self.values[q as usize]
    }
    /// Speed, rpm.
    pub fn speed_rpm(&self) -> f64 {
        self.speed_rpm
    }
    /// Brake torque, Nm; negative when motored.
    pub fn torque_nm(&self) -> f64 {
        self.torque_nm
    }
    /// Brake mean effective pressure on [`L15B7_DISPLACEMENT_M3`], bar.
    pub fn bmep_bar(&self) -> f64 {
        self.bmep_bar
    }
}

/// The tables of the package.
#[derive(Debug, Clone)]
pub struct EnginePackage {
    sheets: [Vec<EngineRow>; 4],
    parameters: Vec<[String; 4]>,
}

impl EnginePackage {
    /// Read the package from the bytes of the EPA's zip file.
    pub fn from_zip(bytes: &[u8]) -> Result<Self> {
        crate::guard::check_file_size(bytes.len(), "engine data package")?;
        let package = Zip::open(bytes)?;
        let name = package
            .entries
            .keys()
            .find(|n| n.ends_with(WORKBOOK_SUFFIX))
            .cloned()
            .ok_or_else(|| err(format!("no entry ends in '{WORKBOOK_SUFFIX}'")))?;
        let workbook = package.read(&name)?;
        let book = Workbook::open(&workbook)?;
        let mut sheets: [Vec<EngineRow>; 4] = Default::default();
        for s in Sheet::ALL {
            sheets[s as usize] = table(&book, s.name())?;
        }
        let parameters = book
            .rows(PARAMETER_SHEET)?
            .iter()
            .filter(|(r, _)| *r > NAME_ROW)
            .map(|(_, cells)| {
                ["A", "B", "C", "D"].map(|c| match cells.get(c) {
                    Some(Cell::Text(t)) => t.trim().to_string(),
                    _ => String::new(),
                })
            })
            .collect();
        Ok(EnginePackage { sheets, parameters })
    }

    /// The rows of one sheet in the source's order.
    pub fn rows(&self, sheet: Sheet) -> &[EngineRow] {
        &self.sheets[sheet as usize]
    }

    /// The package's own parameter list: name, unit, description, calibration status.
    pub fn parameters(&self) -> &[[String; 4]] {
        &self.parameters
    }
}

fn err(m: impl std::fmt::Display) -> Error {
    Error::Io(format!("engine data: {m}"))
}

/// The data rows of one sheet, its columns found by name and its units checked.
fn table(book: &Workbook, sheet: &str) -> Result<Vec<EngineRow>> {
    let at = |m: String| err(format!("sheet '{sheet}': {m}"));
    let rows = book.rows(sheet)?;
    let row = |n: u32| {
        rows.iter()
            .find(|(r, _)| *r == n)
            .map(|(_, c)| c)
            .ok_or_else(|| at(format!("row {n} is missing")))
    };
    let units = row(NAME_ROW + 1)?;
    let mut columns: BTreeMap<&str, Quantity> = BTreeMap::new();
    for (col, cell) in row(NAME_ROW)? {
        let Cell::Text(name) = cell else {
            return Err(at(format!("cell {col}{NAME_ROW} is not a name")));
        };
        let q = Quantity::ALL
            .iter()
            .copied()
            .find(|q| q.name() == name.trim())
            .ok_or_else(|| at(format!("unknown column '{name}'")))?;
        if columns.values().any(|c| *c == q) {
            return Err(at(format!("column '{name}' appears twice")));
        }
        match units.get(col) {
            Some(Cell::Text(u)) if u.trim() == q.unit() => {}
            u => {
                return Err(at(format!(
                    "column '{name}' has the unit {u:?}, expected '{}'",
                    q.unit()
                )))
            }
        }
        columns.insert(col, q);
    }
    for q in Quantity::ALL {
        // the injector estimate stands in for the meter in one sheet of the source
        if *q != Quantity::FuelMeterFlow && !columns.values().any(|c| c == q) {
            return Err(at(format!("column '{}' is missing", q.name())));
        }
    }
    let mut out = Vec::new();
    for (n, cells) in rows.iter().filter(|(n, _)| *n > NAME_ROW + 1) {
        if cells.is_empty() {
            continue;
        }
        let mut values = vec![None; Quantity::ALL.len()];
        for (col, cell) in cells {
            let q = columns
                .get(col.as_str())
                .ok_or_else(|| at(format!("cell {col}{n} has no column name")))?;
            let Cell::Number(v) = cell else {
                return Err(at(format!("cell {col}{n} is not a number")));
            };
            values[*q as usize] = Some(*v);
        }
        let need = |q: Quantity| values[q as usize].ok_or_else(|| at(format!("row {n} has no {}", q.name())));
        out.push(EngineRow {
            sheet_row: *n,
            speed_rpm: need(Quantity::Speed)?,
            torque_nm: need(Quantity::Torque)?,
            bmep_bar: need(Quantity::Bmep)?,
            values,
        });
    }
    if out.is_empty() {
        return Err(at("no data rows".into()));
    }
    Ok(out)
}

#[derive(Debug, Clone, PartialEq)]
enum Cell {
    Text(String),
    Number(f64),
}

/// The parts of an Office Open XML workbook (ECMA-376) that a table of plain values needs.
struct Workbook<'a> {
    zip: Zip<'a>,
    strings: Vec<String>,
    /// Sheet name to entry name.
    sheets: BTreeMap<String, String>,
}

impl<'a> Workbook<'a> {
    fn open(bytes: &'a [u8]) -> Result<Self> {
        let zip = Zip::open(bytes)?;
        let mut strings = Vec::new();
        for (_, si) in elements(&zip.text("xl/sharedStrings.xml")?, "si")? {
            let runs = elements(si, "t")?;
            strings.push(runs.iter().map(|(_, t)| unescape(t)).collect::<String>());
        }
        let rels = zip.text("xl/_rels/workbook.xml.rels")?;
        let mut targets = BTreeMap::new();
        for (a, _) in elements(&rels, "Relationship")? {
            if let (Some(id), Some(t)) = (attribute(a, "Id"), attribute(a, "Target")) {
                targets.insert(id, format!("xl/{t}"));
            }
        }
        let mut sheets = BTreeMap::new();
        for (a, _) in elements(&zip.text("xl/workbook.xml")?, "sheet")? {
            let name = attribute(a, "name").ok_or_else(|| err("a sheet has no name"))?;
            let target = attribute(a, "r:id")
                .and_then(|id| targets.get(&id).cloned())
                .ok_or_else(|| err(format!("sheet '{name}' names no file")))?;
            sheets.insert(name, target);
        }
        Ok(Workbook { zip, strings, sheets })
    }

    /// The rows of a sheet: row number and its non-empty cells by column letters.
    fn rows(&self, sheet: &str) -> Result<Vec<(u32, BTreeMap<String, Cell>)>> {
        let entry = self
            .sheets
            .get(sheet)
            .ok_or_else(|| err(format!("no sheet '{sheet}'")))?;
        let at = |m: String| err(format!("sheet '{sheet}': {m}"));
        let xml = self.zip.text(entry)?;
        let mut out = Vec::new();
        for (a, inner) in elements(&xml, "row")? {
            let n: u32 = attribute(a, "r")
                .and_then(|r| r.parse().ok())
                .ok_or_else(|| at("a row has no number".into()))?;
            let mut cells = BTreeMap::new();
            for (a, c) in elements(inner, "c")? {
                let place = attribute(a, "r").ok_or_else(|| at(format!("a cell of row {n} has no place")))?;
                let values = elements(c, "v")?;
                let Some((_, v)) = values.first() else {
                    if c.is_empty() {
                        continue;
                    }
                    return Err(at(format!("cell {place} has content without a value")));
                };
                let cell = match attribute(a, "t").as_deref() {
                    None | Some("n") => v
                        .parse::<f64>()
                        .ok()
                        .filter(|v| v.is_finite())
                        .map(Cell::Number)
                        .ok_or_else(|| at(format!("cell {place}: '{v}' is not a finite number")))?,
                    Some("s") => v
                        .parse::<usize>()
                        .ok()
                        .and_then(|i| self.strings.get(i).cloned())
                        .map(Cell::Text)
                        .ok_or_else(|| at(format!("cell {place}: no shared text {v}")))?,
                    Some(t) => return Err(at(format!("cell {place} has the unsupported type '{t}'"))),
                };
                let column = place.trim_end_matches(|c: char| c.is_ascii_digit()).to_string();
                if place[column.len()..].parse() != Ok(n) || cells.insert(column, cell).is_some() {
                    return Err(at(format!("cell {place} is out of place in row {n}")));
                }
            }
            out.push((n, cells));
        }
        Ok(out)
    }
}

/// The elements `tag` of a piece of XML that does not nest them: attributes and content of each.
fn elements<'a>(xml: &'a str, tag: &str) -> Result<Vec<(&'a str, &'a str)>> {
    let (open, close) = (format!("<{tag}"), format!("</{tag}>"));
    let mut out = Vec::new();
    let mut at = 0;
    while let Some(i) = xml[at..].find(&open) {
        let head = at + i + open.len();
        at = head;
        if !xml[head..].starts_with([' ', '>', '/', '\t', '\r', '\n']) {
            continue; // a longer name
        }
        let mut quote = None;
        let end = xml[head..]
            .char_indices()
            .find(|(_, c)| match quote {
                Some(q) => {
                    if *c == q {
                        quote = None;
                    }
                    false
                }
                None => {
                    if matches!(c, '"' | '\'') {
                        quote = Some(*c);
                    }
                    *c == '>'
                }
            })
            .map(|(k, _)| head + k)
            .ok_or_else(|| err(format!("an element '{tag}' does not end")))?;
        at = end + 1;
        if let Some(attributes) = xml[head..end].strip_suffix('/') {
            out.push((attributes, ""));
            continue;
        }
        let stop = xml[at..]
            .find(&close)
            .ok_or_else(|| err(format!("an element '{tag}' is not closed")))?;
        out.push((&xml[head..end], &xml[at..at + stop]));
        at += stop + close.len();
    }
    Ok(out)
}

fn attribute(attributes: &str, name: &str) -> Option<String> {
    let mut rest = attributes;
    while let Some(eq) = rest.find('=') {
        let key = rest[..eq].trim();
        let value = rest[eq + 1..].trim_start();
        let quote = value.chars().next().filter(|c| matches!(c, '"' | '\''))?;
        let end = value[1..].find(quote)? + 1;
        if key == name {
            return Some(unescape(&value[1..end]));
        }
        rest = &value[end + 1..];
    }
    None
}

fn unescape(s: &str) -> String {
    s.replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&quot;", "\"")
        .replace("&apos;", "'")
        .replace("&amp;", "&")
}

/// A zip archive in memory (PKWARE APPNOTE 4.3): central directory, entries stored or deflated, no encryption, no zip64.
struct Zip<'a> {
    bytes: &'a [u8],
    entries: BTreeMap<String, Entry>,
}

struct Entry {
    deflated: bool,
    packed: usize,
    size: usize,
    header: usize,
}

fn u16_at(b: &[u8], at: usize) -> Result<usize> {
    b.get(at..at + 2)
        .map(|x| usize::from(u16::from_le_bytes([x[0], x[1]])))
        .ok_or_else(|| err("the archive is cut off"))
}

fn u32_at(b: &[u8], at: usize) -> Result<usize> {
    Ok(u16_at(b, at)? | (u16_at(b, at + 2)? << 16))
}

fn signature(b: &[u8], at: usize, want: &[u8; 4], what: &str) -> Result<()> {
    if b.get(at..at.saturating_add(4)) == Some(want.as_slice()) {
        Ok(())
    } else {
        Err(err(format!("not a complete zip archive: no {what}")))
    }
}

impl<'a> Zip<'a> {
    fn open(bytes: &'a [u8]) -> Result<Self> {
        let n = bytes.len();
        // the end record has 22 bytes and a comment of at most 65535 that reaches the end of the file
        let end = (n.saturating_sub(22 + 65535)..(n + 1).saturating_sub(22))
            .rev()
            .find(|&i| bytes[i..].starts_with(b"PK\x05\x06") && u16_at(bytes, i + 20).is_ok_and(|c| i + 22 + c == n))
            .ok_or_else(|| err("not a complete zip archive: no end record"))?;
        let mut at = u32_at(bytes, end + 16)?;
        let mut entries = BTreeMap::new();
        for _ in 0..u16_at(bytes, end + 10)? {
            signature(bytes, at, b"PK\x01\x02", "directory entry")?;
            let (flags, method) = (u16_at(bytes, at + 8)?, u16_at(bytes, at + 10)?);
            let name_len = u16_at(bytes, at + 28)?;
            let name = bytes
                .get(at + 46..at + 46 + name_len)
                .ok_or_else(|| err("the archive is cut off"))?;
            let name = String::from_utf8_lossy(name).into_owned();
            let entry = Entry {
                deflated: method == 8,
                packed: u32_at(bytes, at + 20)?,
                size: u32_at(bytes, at + 24)?,
                header: u32_at(bytes, at + 42)?,
            };
            if flags & 1 != 0 || !(method == 0 || method == 8) {
                return Err(err(format!("entry '{name}' is encrypted or packed by method {method}")));
            }
            at += 46 + name_len + u16_at(bytes, at + 30)? + u16_at(bytes, at + 32)?;
            entries.insert(name, entry);
        }
        Ok(Zip { bytes, entries })
    }

    fn read(&self, name: &str) -> Result<Vec<u8>> {
        let e = self
            .entries
            .get(name)
            .ok_or_else(|| err(format!("no entry '{name}'")))?;
        if e.size > MAX_ENTRY_BYTES {
            return Err(err(format!(
                "entry '{name}' declares {} bytes, over the limit of {MAX_ENTRY_BYTES}",
                e.size
            )));
        }
        signature(self.bytes, e.header, b"PK\x03\x04", "entry header")?;
        let start = e.header + 30 + u16_at(self.bytes, e.header + 26)? + u16_at(self.bytes, e.header + 28)?;
        let packed = self
            .bytes
            .get(start..start + e.packed)
            .ok_or_else(|| err(format!("entry '{name}' is cut off")))?;
        let out = if e.deflated {
            miniz_oxide::inflate::decompress_to_vec_with_limit(packed, e.size)
                .map_err(|x| err(format!("entry '{name}' does not unpack: {x}")))?
        } else {
            packed.to_vec()
        };
        if out.len() != e.size {
            return Err(err(format!("entry '{name}' has {} bytes, not {}", out.len(), e.size)));
        }
        Ok(out)
    }

    fn text(&self, name: &str) -> Result<String> {
        String::from_utf8(self.read(name)?).map_err(|_| err(format!("entry '{name}' is not UTF-8 text")))
    }
}
