//! F-1534 (ADR 1639): STEP and IGES files of the family `surface`, turned into triangles by the Gmsh that the user has
//! installed. Gmsh is a separate program (GPL): it is started, never linked or shipped. The file is judged by its content
//! first, because Gmsh runs commands that a script of its own language holds and its STEP reader follows references.

use rcfd_api::cancel;
use rcfd_io::common::SurfaceImport;
use rcfd_io::stl;
use rcfd_runner::sys::console;
use std::path::{Path, PathBuf};
use std::process::{Child, Stdio};
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{Duration, Instant};

/// The user's setting that names Gmsh, an absolute path.
const PROGRAM_VAR: &str = "RCFD_GMSH";
/// The user's setting for the longest time of one conversion, seconds.
const TIMEOUT_VAR: &str = "RCFD_GMSH_TIMEOUT_S";
const TIMEOUT_S: u64 = 600;
/// The largest CAD file, bytes.
const MAX_INPUT: u64 = 256 << 20;
/// The largest result and log together, bytes: what the STL reader takes.
const MAX_OUTPUT: u64 = 1 << 30;
/// What makes the STEP reader open another file (ADR 1639 D2).
const STEP_REFERENCES: [&str; 2] = ["DOCUMENT_FILE", "EXTERNAL_IDENTIFICATION_ASSIGNMENT"];

/// A CAD file as a surface in metres.
pub(super) struct Converted {
    pub surface: SurfaceImport,
    /// The length unit that the file states.
    pub unit: String,
    /// What Gmsh says of its version.
    pub version: String,
}

/// Whether a file type of the family is a CAD file.
pub(super) fn is_cad(kind: &str) -> bool {
    is_iges(kind) || matches!(kind, "step" | "stp")
}

/// Whether a file type of the family is IGES.
pub(super) fn is_iges(kind: &str) -> bool {
    matches!(kind, "igs" | "iges")
}

/// The bytes of the CAD file at `path`, unless it is too large.
pub(super) fn bytes(path: &Path) -> Result<Vec<u8>, String> {
    let n = std::fs::metadata(path).map_err(|e| e.to_string())?.len();
    if n > MAX_INPUT {
        return Err(format!("{n} bytes; a CAD file has at most {MAX_INPUT}"));
    }
    std::fs::read(path).map_err(|e| e.to_string())
}

/// The CAD file `bytes` as a surface, with edges of at most `size` metres that span at most half of `angle` on a curve.
pub(super) fn read(root: &Path, kind: &str, bytes: &[u8], size: f64, angle: f64) -> Result<Converted, String> {
    let iges = is_iges(kind);
    let unit = match iges {
        true => iges_unit(bytes)?,
        false => step_unit(bytes)?,
    };
    let gmsh = program(root)?;
    let limit = time_limit()?;
    let input = if iges { "in.igs" } else { "in.step" };
    let made = start(
        (&gmsh, limit),
        (input, bytes),
        &arguments(input, iges, size, angle),
        ("out.stl", "triangles"),
    )?;
    let read_as = if iges { "mm" } else { "m" };
    let mut surface =
        stl::read_surface(&made.bytes, read_as).map_err(|e| made.failed(&format!("wrote no usable surface ({e})")))?;
    for p in &mut surface.patches {
        if let Some(n) = p.strip_prefix("Gmsh Surface ") {
            *p = format!("face_{n}");
        }
    }
    Ok(Converted {
        surface,
        unit,
        version: made.version,
    })
}

/// What a start of Gmsh gave.
pub(super) struct Made {
    /// The file that was asked for.
    pub bytes: Vec<u8>,
    /// What Gmsh says of its version.
    pub version: String,
    said: String,
}

impl Made {
    /// Why the result is of no use, with the end of what Gmsh said.
    pub fn failed(&self, why: &str) -> String {
        format!("Gmsh {} {why}; it said: {}", self.version, tail(&self.said))
    }
}

/// Start `gmsh` with `args` in a private folder that holds the file `input`, and give the file `output` that it writes
/// there; `what` says for a reader what that file holds.
pub(super) fn start(
    (gmsh, limit): (&Path, Duration),
    (name, input): (&str, &[u8]),
    args: &[String],
    (output, what): (&str, &str),
) -> Result<Made, String> {
    let dir = Private::new().map_err(|e| format!("a folder for the conversion: {e}"))?;
    let said = run(gmsh, &["-version".into()], (&dir.0, output), limit)?;
    let version = version(&said).ok_or_else(|| {
        format!(
            "{} does not answer -version as Gmsh does; it said: {}",
            gmsh.display(),
            tail(&said)
        )
    })?;
    std::fs::write(dir.0.join(name), input).map_err(|e| format!("a copy for the conversion: {e}"))?;
    let mut made = Made {
        bytes: Vec::new(),
        version,
        said: run(gmsh, args, (&dir.0, output), limit)?,
    };
    // the first error is the reason; what follows it can be long
    if let Some(l) = plain(&made.said)
        .lines()
        .map(str::trim)
        .find(|l| l.starts_with("Error"))
    {
        let first: String = l.chars().take(400).collect();
        return Err(made.failed(&format!("reported an error ({first})")));
    }
    made.bytes = std::fs::read(dir.0.join(output)).map_err(|_| made.failed(&format!("wrote no {what}")))?;
    Ok(made)
}

/// The arguments of the conversion (ADR 1639 D5). Open CASCADE gives an IGES file in mm whatever its unit.
fn arguments(input: &str, iges: bool, size: f64, angle: f64) -> Vec<String> {
    let around = (4.0 * std::f64::consts::PI / angle).ceil().clamp(6.0, 720.0);
    let longest = if iges { size * 1000.0 } else { size };
    let mut a: Vec<String> = [input, "-2", "-format", "stl", "-v", "2", "-nt", "1"]
        .map(String::from)
        .into();
    for (name, value) in [
        ("Mesh.Binary", "0".to_string()),
        ("Mesh.StlOneSolidPerSurface", "1".to_string()),
        ("Geometry.OCCImportLabels", "0".to_string()),
        ("Mesh.MeshSizeFromCurvature", around.to_string()),
    ] {
        a.extend(["-setnumber".to_string(), name.to_string(), value]);
    }
    a.extend(["-clmax".to_string(), longest.to_string()]);
    a.extend(
        match iges {
            true => ["-setnumber", "Geometry.OCCSewFaces", "1"],
            false => ["-setstring", "Geometry.OCCTargetUnit", "M"],
        }
        .map(String::from),
    );
    a.extend(["-o", "out.stl"].map(String::from));
    a
}

/// The length units that a STEP file states, for a file that may reach Gmsh.
fn step_unit(bytes: &[u8]) -> Result<String, String> {
    for word in STEP_REFERENCES {
        if bytes
            .windows(word.len())
            .any(|w| w.eq_ignore_ascii_case(word.as_bytes()))
        {
            return Err(format!(
                "it refers to other files ({word}), and such references are not followed; export it as one file"
            ));
        }
    }
    let mut first = true;
    let (mut contexts, mut lengths) = (Vec::new(), Vec::new());
    let whole = step_statements(bytes, |s| {
        let s = String::from_utf8_lossy(s);
        if std::mem::take(&mut first) && s != "ISO-10303-21" {
            return Err("it is not a STEP file: a STEP file begins with ISO-10303-21;".to_string());
        }
        if s.eq_ignore_ascii_case("REFERENCE") {
            return Err("it has a REFERENCE section, and references to other files are not followed".to_string());
        }
        if let Some((_, rest)) = s.split_once("GLOBAL_UNIT_ASSIGNED_CONTEXT((") {
            let ids = rest.split(')').next().unwrap_or_default();
            contexts.extend(ids.split(',').map(str::to_string));
        }
        if s.contains("LENGTH_UNIT(") {
            if let Some((id, def)) = s.split_once('=') {
                lengths.push((id.to_string(), def.to_string()));
            }
        }
        Ok(())
    })?;
    if first || !whole {
        return Err("it is not a whole STEP file".into());
    }
    let mut units: Vec<String> = Vec::new();
    for (id, def) in &lengths {
        if contexts.contains(id) {
            let u = step_length(def).ok_or_else(|| format!("its length unit {id} is not understood"))?;
            if !units.contains(&u) {
                units.push(u);
            }
        }
    }
    match units.is_empty() {
        true => Err("it states no length unit".into()),
        false => Ok(units.join(", ")),
    }
}

/// Give `each` the statements of a STEP file without comments and without blanks outside strings; false when the file ends
/// inside a statement, a string or a comment.
fn step_statements(bytes: &[u8], mut each: impl FnMut(&[u8]) -> Result<(), String>) -> Result<bool, String> {
    let mut s = Vec::new();
    let (mut i, mut text) = (0, false);
    while i < bytes.len() {
        let b = bytes[i];
        if b == b'\'' {
            text = !text;
            s.push(b);
        } else if text {
            s.push(b);
        } else if bytes[i..].starts_with(b"/*") {
            match bytes[i + 2..].windows(2).position(|w| w == b"*/") {
                Some(n) => i += n + 3,
                None => return Ok(false),
            }
        } else if b == b';' {
            each(&s)?;
            s.clear();
        } else if !b.is_ascii_whitespace() {
            s.push(b);
        }
        i += 1;
    }
    Ok(s.is_empty())
}

/// `mm` of `(LENGTH_UNIT()NAMED_UNIT(*)SI_UNIT(.MILLI.,.METRE.))`, or the name of a unit made by conversion.
fn step_length(def: &str) -> Option<String> {
    if let Some((_, rest)) = def.split_once("CONVERSION_BASED_UNIT('") {
        return rest.split('\'').next().filter(|n| !n.is_empty()).map(str::to_string);
    }
    let (_, rest) = def.split_once("SI_UNIT(")?;
    let (prefix, name) = rest.split(')').next()?.split_once(',')?;
    if name != ".METRE." {
        return None;
    }
    let p = match prefix {
        "$" => "",
        ".KILO." => "k",
        ".DECI." => "d",
        ".CENTI." => "c",
        ".MILLI." => "m",
        ".MICRO." => "u",
        ".NANO." => "n",
        _ => return None,
    };
    Some(format!("{p}m"))
}

/// The length unit that an IGES file states, for a file that may reach Gmsh (IGES 5.3, section 2.2.4.3).
fn iges_unit(bytes: &[u8]) -> Result<String, String> {
    let no = || "it is not an IGES file of lines with 80 columns and a section letter in column 73".to_string();
    let mut global = Vec::new();
    let mut first = true;
    for line in bytes.split(|&b| b == b'\n') {
        let line = line.strip_suffix(b"\r").unwrap_or(line);
        if line.is_empty() {
            continue;
        }
        let letter = *line.get(72).filter(|_| line.len() == 80).ok_or_else(no)?;
        if !b"SGDPT".contains(&letter) || (std::mem::take(&mut first) && letter != b'S') {
            return Err(no());
        }
        match letter {
            b'G' => global.extend_from_slice(&line[..72]),
            b'D' if line[..8].trim_ascii() == b"416" => {
                return Err("it refers to other files (entity 416), and such references are not followed".into())
            }
            _ => {}
        }
    }
    if first {
        return Err(no());
    }
    let fields = iges_fields(&global);
    let field = |n: usize| fields.get(n - 1).map(String::as_str).unwrap_or_default();
    let scale = field(13);
    if !scale.is_empty() && scale.replace(['D', 'd'], "E").parse() != Ok(1.0) {
        return Err(format!("its model has the scale {scale}; export it at full size"));
    }
    let unit = match field(14) {
        // the default of the standard
        "" | "1" => "in",
        "2" => "mm",
        "3" if !field(15).is_empty() => field(15),
        "4" => "ft",
        "5" => "mi",
        "6" => "m",
        "7" => "km",
        "8" => "mil",
        "9" => "um",
        "10" => "cm",
        "11" => "uin",
        other => return Err(format!("its units flag '{other}' is not understood")),
    };
    Ok(unit.to_string())
}

/// The parameters of the global section, strings (`2HMM`) without their count. The first two name the delimiters.
fn iges_fields(g: &[u8]) -> Vec<String> {
    let (mut comma, mut end) = (b',', b';');
    let mut out: Vec<String> = Vec::new();
    let mut i = 0;
    while i <= g.len() {
        while g.get(i) == Some(&b' ') {
            i += 1;
        }
        let digits = g[i..].iter().take_while(|b| b.is_ascii_digit()).count();
        let from = i;
        let count = std::str::from_utf8(&g[i..i + digits])
            .ok()
            .and_then(|n| n.parse::<usize>().ok());
        let value = match count.filter(|_| g.get(i + digits) == Some(&b'H')) {
            Some(n) => {
                let start = i + digits + 1;
                i = start.saturating_add(n).min(g.len());
                &g[start.min(g.len())..i]
            }
            None => {
                while i < g.len() && g[i] != comma && g[i] != end {
                    i += 1;
                }
                &g[from..i]
            }
        };
        match (out.len(), value) {
            (0, [c]) => comma = *c,
            (1, [c]) => end = *c,
            _ => {}
        }
        out.push(String::from_utf8_lossy(value).trim().to_string());
        while i < g.len() && g[i] != comma && g[i] != end {
            i += 1;
        }
        if i >= g.len() || g[i] == end {
            break;
        }
        i += 1;
    }
    out
}

/// The Gmsh to start: [`PROGRAM_VAR`], or the first in `PATH`; never one of the project folder (ADR 1639 D4).
fn program(root: &Path) -> Result<PathBuf, String> {
    program_for(
        root,
        "a STEP or IGES file is read",
        ". Without Gmsh, export the shape as STL from the CAD program",
    )
}

/// [`program`] for another use: `what` is done by Gmsh, `without` says what else helps.
pub(super) fn program_for(root: &Path, what: &str, without: &str) -> Result<PathBuf, String> {
    let how = format!(
        "{what} by Gmsh, a program of its own: install it from https://gmsh.info and set \
         {PROGRAM_VAR} to the absolute path of the program{without}"
    );
    if let Some(p) = std::env::var_os(PROGRAM_VAR).filter(|p| !p.is_empty()) {
        let p = PathBuf::from(p);
        return match refused(&p, root) {
            Some(why) => Err(format!("{PROGRAM_VAR}: {why}; {how}")),
            None => Ok(p),
        };
    }
    let here = std::env::current_dir().and_then(|d| d.canonicalize()).ok();
    std::env::split_paths(&std::env::var_os("PATH").unwrap_or_default())
        .filter(|d| d.is_absolute() && d.canonicalize().ok() != here)
        .map(|d| d.join(format!("gmsh{}", std::env::consts::EXE_SUFFIX)))
        .find(|p| refused(p, root).is_none())
        .ok_or_else(|| format!("no Gmsh was found; {how}"))
}

/// Why `program` is not started for the project at `root`, if it is not: the rule of F-1521 (ADR 1625).
fn refused(program: &Path, root: &Path) -> Option<String> {
    let shown = program.display();
    if !program.is_absolute() {
        return Some(format!("{shown} is not an absolute path"));
    }
    if !program.is_file() {
        return Some(format!("there is no program {shown}"));
    }
    // a script would have its arguments read again by the command interpreter
    if cfg!(windows) && !program.extension().is_some_and(|e| e.eq_ignore_ascii_case("exe")) {
        return Some(format!("{shown} is not an .exe"));
    }
    // where the name lies and where it leads to
    let lies = program.parent().and_then(|d| d.canonicalize().ok());
    let (Some(lies), Ok(leads), Ok(root)) = (lies, program.canonicalize(), root.canonicalize()) else {
        return Some(format!("{shown} cannot be looked at"));
    };
    (lies.starts_with(&root) || leads.starts_with(&root))
        .then(|| format!("{shown} lies in the project folder, and no program of a project folder is started"))
}

pub(super) fn time_limit() -> Result<Duration, String> {
    let Some(v) = std::env::var_os(TIMEOUT_VAR).filter(|v| !v.is_empty()) else {
        return Ok(Duration::from_secs(TIMEOUT_S));
    };
    let s = v.to_str().and_then(|v| v.trim().parse().ok());
    s.filter(|s| (1..=86_400).contains(s))
        .map(Duration::from_secs)
        .ok_or_else(|| format!("{TIMEOUT_VAR} is a number of seconds from 1 to 86400, not {v:?}"))
}

/// A new folder in the system's temporary folder, removed with what it holds.
struct Private(PathBuf);

impl Private {
    fn new() -> std::io::Result<Private> {
        static N: AtomicU64 = AtomicU64::new(0);
        let t = std::time::SystemTime::UNIX_EPOCH.elapsed().map_or(0, |t| t.as_nanos());
        let n = N.fetch_add(1, Ordering::Relaxed);
        let dir = std::env::temp_dir().join(format!("rcfd-cad-{}-{n}-{t:x}", std::process::id()));
        #[allow(unused_mut)]
        let mut b = std::fs::DirBuilder::new();
        #[cfg(unix)]
        std::os::unix::fs::DirBuilderExt::mode(&mut b, 0o700);
        // an existing folder is an error: nobody can have laid files there
        b.create(&dir)?;
        Ok(Private(dir))
    }
}

impl Drop for Private {
    fn drop(&mut self) {
        // Windows frees the files of a process that was ended a moment later
        for _ in 0..40 {
            if std::fs::remove_dir_all(&self.0).is_ok() || !self.0.exists() {
                return;
            }
            std::thread::sleep(Duration::from_millis(50));
        }
    }
}

/// A started program that ends with its children when this value goes, also when the call is cancelled.
struct Running {
    child: Child,
    ended: bool,
}

impl Drop for Running {
    fn drop(&mut self) {
        if self.ended {
            return;
        }
        let id = self.child.id();
        let (mut kill, args) = match cfg!(windows) {
            true => (
                console("taskkill", 0).0,
                ["/T".into(), "/F".into(), "/PID".into(), id.to_string()],
            ),
            false => (
                console("kill", 0).0,
                ["-s".into(), "KILL".into(), "--".into(), format!("-{id}")],
            ),
        };
        let _ = kill.args(args).stdin(Stdio::null()).output();
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

/// Run `program` in `dir` and give what it said; an error when it fails, takes longer than `limit` or writes too much.
fn run(program: &Path, args: &[String], (dir, output): (&Path, &str), limit: Duration) -> Result<String, String> {
    let shown = program.display();
    let log = dir.join("log");
    let open = || -> std::io::Result<(Stdio, Stdio)> {
        let f = std::fs::File::create(&log)?;
        Ok((f.try_clone()?.into(), f.into()))
    };
    let (out, err) = open().map_err(|e| format!("the log of the conversion: {e}"))?;
    let (mut c, _) = console(program, 0);
    // the user's option files are looked for in GMSH_HOME first
    c.args(args)
        .current_dir(dir)
        .env("GMSH_HOME", dir)
        .stdin(Stdio::null())
        .stdout(out)
        .stderr(err);
    #[cfg(unix)]
    std::os::unix::process::CommandExt::process_group(&mut c, 0);
    let child = c.spawn().map_err(|e| format!("{shown} does not start: {e}"))?;
    drop(c);
    let mut p = Running { child, ended: false };
    let start = Instant::now();
    let status = loop {
        cancel::point();
        if let Some(s) = p.child.try_wait().map_err(|e| format!("{shown}: {e}"))? {
            p.ended = true;
            break s;
        }
        if start.elapsed() > limit {
            return Err(format!(
                "Gmsh was ended after {} s; a larger size is faster, and {TIMEOUT_VAR} sets another limit",
                limit.as_secs()
            ));
        }
        too_much(dir, output)?;
        std::thread::sleep(Duration::from_millis(20));
    };
    too_much(dir, output)?;
    let said = String::from_utf8_lossy(&std::fs::read(&log).unwrap_or_default()).into_owned();
    match status.success() {
        true => Ok(said),
        false => Err(format!("Gmsh failed ({status}); it said: {}", tail(&said))),
    }
}

fn too_much(dir: &Path, output: &str) -> Result<(), String> {
    let size = |n: &str| std::fs::metadata(dir.join(n)).map_or(0, |m| m.len());
    match size(output) + size("log") > MAX_OUTPUT {
        true => Err(format!(
            "Gmsh wrote more than {MAX_OUTPUT} bytes; ask for a larger size"
        )),
        false => Ok(()),
    }
}

/// `said` without the colours of a terminal.
fn plain(said: &str) -> String {
    let mut out = String::new();
    let mut c = said.chars();
    while let Some(x) = c.next() {
        match x {
            '\u{1b}' => {
                c.by_ref().find(|x| x.is_ascii_alphabetic());
            }
            '\n' => out.push(x),
            x if x.is_control() => {}
            x => out.push(x),
        }
    }
    out
}

/// The end of what Gmsh said, on one line.
fn tail(said: &str) -> String {
    let words = plain(said).split_whitespace().collect::<Vec<_>>().join(" ");
    let skip = words.chars().count().saturating_sub(400);
    match words.is_empty() {
        true => "nothing".into(),
        false => words.chars().skip(skip).collect(),
    }
}

/// `4.15.2` of what `-version` prints.
fn version(said: &str) -> Option<String> {
    let v = plain(said).lines().map(str::trim).find(|l| !l.is_empty())?.to_string();
    let good = v.starts_with(|c: char| c.is_ascii_digit())
        && v.contains('.')
        && v.len() <= 60
        && v.chars().all(|c| c.is_ascii_alphanumeric() || ".-+_".contains(c));
    good.then_some(v)
}
