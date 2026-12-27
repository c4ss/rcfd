//! The text of a translated case (F-1102, ADR 1555 D4): the keys of the generator cut out of a case text and the mesh file
//! named in their place, every other byte copied. The statements of TOML and the members of JSON are read with their
//! places in the text; nothing is written anew from a parsed document. What this reader does not follow gives a text that
//! the caller's comparison of the documents refuses.

/// A dotted path as its keys.
pub(super) type Path = Vec<String>;

/// `text` without the keys at or under `cut`, with `mesh.source = "file"` and `mesh.file = file`; `None` where the text has
/// a form this module does not read.
pub(super) fn with_mesh_file(text: &str, is_json: bool, cut: &[Path], file: &str) -> Option<String> {
    let file = serde_json::to_string(file).ok()?;
    if is_json {
        json(text, cut, &file)
    } else {
        toml(text, cut, &file)
    }
}

/// A statement of a TOML text: a table header or a `key = value`.
struct Statement {
    /// The table it stands in.
    table: Path,
    /// The whole path of the table or key.
    path: Path,
    header: bool,
    /// The start of its first line.
    line: usize,
    /// Its first byte.
    start: usize,
    /// The start of the line after it.
    next: usize,
}

fn toml(text: &str, cut: &[Path], file: &str) -> Option<String> {
    let list = statements(text)?;
    let nl = if text.contains("\r\n") { "\r\n" } else { "\n" };
    let is_cut = |s: &Statement| cut.iter().any(|c| s.path.starts_with(c));
    let mesh = [String::from("mesh")];
    let lines =
        |indent: &str, prefix: &str| format!("{indent}{prefix}source = \"file\"{nl}{indent}{prefix}file = {file}{nl}");
    // the place: the first cut key of [mesh], else right after that header, else the first cut dotted key of the root
    let first = |table: &[String]| list.iter().position(|s| !s.header && s.table == table && is_cut(s));
    let header = list.iter().position(|s| s.header && s.path == mesh);
    let (before, after, prefix) = match (first(&mesh), header, first(&[])) {
        (Some(i), _, _) => (Some(i), None, ""),
        (None, Some(i), _) => (None, Some(i), ""),
        (None, None, Some(i)) => (Some(i), None, "mesh."),
        (None, None, None) => (None, None, ""),
    };
    let mut out = String::with_capacity(text.len() + 64);
    let mut at = 0;
    for (i, s) in list.iter().enumerate() {
        let indent = &text[s.line..s.start];
        if before == Some(i) {
            out.push_str(&text[at..s.line]);
            out.push_str(&lines(indent, prefix));
            at = s.line;
        }
        if is_cut(s) {
            out.push_str(&text[at..s.line]);
            for c in comments(&text[s.start..s.next]) {
                out.push_str(&format!("{indent}{c}{nl}"));
            }
            at = s.next;
        }
        if after == Some(i) {
            out.push_str(&text[at..s.next]);
            end_line(&mut out, nl);
            out.push_str(&lines(indent, ""));
            at = s.next;
        }
    }
    out.push_str(&text[at..]);
    if before.is_none() && after.is_none() {
        end_line(&mut out, nl);
        out.push_str(&format!("{nl}[mesh]{nl}{}", lines("", "")));
    }
    Some(out)
}

fn end_line(out: &mut String, nl: &str) {
    if !out.is_empty() && !out.ends_with('\n') {
        out.push_str(nl);
    }
}

fn statements(text: &str) -> Option<Vec<Statement>> {
    let b = text.as_bytes();
    let mut out = Vec::new();
    let mut table: Path = Vec::new();
    let mut line = 0;
    while line < b.len() {
        let start = blanks(b, line);
        let header = b.get(start) == Some(&b'[');
        if matches!(b.get(start), None | Some(b'\n' | b'\r' | b'#')) {
            line = next_line(b, start);
            continue;
        }
        let (path, end) = if header {
            let n = if b.get(start + 1) == Some(&b'[') { 2 } else { 1 };
            let (path, p) = key(text, start + n)?;
            if !(p..p + n).all(|q| b.get(q) == Some(&b']')) {
                return None;
            }
            table = path.clone();
            (path, p + n)
        } else {
            let (k, p) = key(text, start)?;
            if b.get(p) != Some(&b'=') {
                return None;
            }
            (table.iter().cloned().chain(k).collect(), value(b, blanks(b, p + 1))?)
        };
        if !matches!(b.get(blanks(b, end)), None | Some(b'\n' | b'\r' | b'#')) {
            return None;
        }
        let next = next_line(b, end);
        out.push(Statement {
            table: table.clone(),
            path,
            header,
            line,
            start,
            next,
        });
        line = next;
    }
    Some(out)
}

fn blanks(b: &[u8], mut p: usize) -> usize {
    while matches!(b.get(p), Some(b' ' | b'\t')) {
        p += 1;
    }
    p
}

fn next_line(b: &[u8], p: usize) -> usize {
    b[p.min(b.len())..]
        .iter()
        .position(|&c| c == b'\n')
        .map_or(b.len(), |n| p + n + 1)
}

/// A dotted key at `p`: its parts and the first byte after it that is not blank.
fn key(text: &str, mut p: usize) -> Option<(Path, usize)> {
    let b = text.as_bytes();
    let mut out = Vec::new();
    loop {
        p = blanks(b, p);
        let end = match b.get(p)? {
            b'"' | b'\'' => string(b, p)?,
            _ => {
                let bare = |c: &u8| c.is_ascii_alphanumeric() || matches!(c, b'_' | b'-');
                p + b[p..].iter().take_while(|c| bare(c)).count()
            }
        };
        out.push(match b[p] {
            b'"' => serde_json::from_str(&text[p..end]).ok()?,
            b'\'' => text[p + 1..end - 1].to_string(),
            _ if end == p => return None,
            _ => text[p..end].to_string(),
        });
        p = blanks(b, end);
        if b.get(p) != Some(&b'.') {
            return Some((out, p));
        }
        p += 1;
    }
}

/// The end of the string that starts at `p`, of one line or of several.
fn string(b: &[u8], p: usize) -> Option<usize> {
    let q = b[p];
    let three = [q; 3];
    let long = b[p..].starts_with(&three);
    let mut i = if long { p + 3 } else { p + 1 };
    while i < b.len() {
        if q == b'"' && b[i] == b'\\' {
            i += 2;
        } else if long && b[i..].starts_with(&three) {
            // up to two quotes may stand before the closing three
            let more = b[i + 3..].iter().take(2).take_while(|&&c| c == q).count();
            return Some(i + 3 + more);
        } else if !long && b[i] == q {
            return Some(i + 1);
        } else {
            i += 1;
        }
    }
    None
}

/// The end of the TOML or JSON value that starts at `p`.
fn value(b: &[u8], p: usize) -> Option<usize> {
    match b.get(p)? {
        b'"' | b'\'' => string(b, p),
        b'[' | b'{' => {
            let mut i = p + 1;
            loop {
                i = match b.get(i)? {
                    b']' | b'}' => return Some(i + 1),
                    b'"' | b'\'' | b'[' | b'{' => value(b, i)?,
                    b'#' => next_line(b, i),
                    _ => i + 1,
                };
            }
        }
        _ => {
            let n = b[p..]
                .iter()
                .take_while(|c| !matches!(c, b'#' | b'\n' | b'\r' | b',' | b']' | b'}'))
                .count();
            Some(p + b[p..p + n].trim_ascii_end().len()).filter(|&e| e > p)
        }
    }
}

/// The comments of a statement: inside its value and after it.
fn comments(s: &str) -> Vec<&str> {
    let b = s.as_bytes();
    let (mut i, mut out) = (0, Vec::new());
    while i < b.len() {
        i = match b[i] {
            b'"' | b'\'' => string(b, i).unwrap_or(b.len()),
            b'#' => {
                let end = next_line(b, i);
                out.push(s[i..end].trim_end_matches(['\n', '\r']));
                end
            }
            _ => i + 1,
        };
    }
    out
}

/// A member of a JSON object: its key, the start of the key and the bounds of the value.
struct Member {
    key: String,
    start: usize,
    value: usize,
    end: usize,
}

/// The members of the JSON object that opens at `open`, and the place of its closing brace.
fn members(text: &str, open: usize) -> Option<(Vec<Member>, usize)> {
    let b = text.as_bytes();
    let space = |mut p: usize| {
        while b.get(p).is_some_and(u8::is_ascii_whitespace) {
            p += 1;
        }
        p
    };
    let mut out = Vec::new();
    let mut p = space(open + 1);
    while b.get(p)? != &b'}' {
        let start = p;
        let end = string(b, p)?;
        let colon = space(end);
        if b.get(colon) != Some(&b':') {
            return None;
        }
        let at = space(colon + 1);
        let stop = value(b, at)?;
        out.push(Member {
            key: serde_json::from_str(&text[start..end]).ok()?,
            start,
            value: at,
            end: stop,
        });
        p = space(stop);
        if b.get(p) == Some(&b',') {
            p = space(p + 1);
        }
    }
    Some((out, p))
}

fn json(text: &str, cut: &[Path], file: &str) -> Option<String> {
    let named = [r#""source": "file""#.to_string(), format!("\"file\": {file}")];
    let open = text.find('{')?;
    let (root, _) = members(text, open)?;
    let gap = |open: usize, first: Option<&Member>| first.map_or("", |m| &text[open + 1..m.start]);
    let Some(mesh) = root.iter().find(|m| m.key == "mesh") else {
        let comma = if root.is_empty() { "" } else { "," };
        let new = format!("{}\"mesh\": {{{}}}{comma}", gap(open, root.first()), named.join(", "));
        return Some(format!("{}{new}{}", &text[..=open], &text[open + 1..]));
    };
    if text.as_bytes()[mesh.value] != b'{' {
        return None;
    }
    let (list, close) = members(text, mesh.value)?;
    let kept = list
        .iter()
        .filter(|m| !cut.iter().any(|c| c.len() == 2 && c[0] == "mesh" && c[1] == m.key))
        .map(|m| text[m.start..m.end].to_string());
    let gap = gap(mesh.value, list.first());
    let inner = named
        .into_iter()
        .chain(kept)
        .collect::<Vec<_>>()
        .join(&format!(",{gap}"));
    let tail = &text[list.last().map_or(close, |m| m.end)..];
    Some(format!("{}{gap}{inner}{tail}", &text[..=mesh.value]))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn cut(text: &str, is_json: bool) -> String {
        let p = |s: &str| s.split('.').map(String::from).collect::<Path>();
        let keys = ["mesh.source", "mesh.file", "mesh.generator", "mesh.nx", "mesh.fan"].map(p);
        with_mesh_file(text, is_json, &keys, "../meshes/a.rcfdmesh").unwrap()
    }

    #[test]
    fn the_mesh_file_stands_in_the_place_of_the_first_cut_key() {
        assert_eq!(
            cut("a = 1 # one\n[mesh] # the mesh\n# why\n  generator = \"x\" # which\n  nx = 4\n  depth = 1.0e-1\n[b]\n", false),
            "a = 1 # one\n[mesh] # the mesh\n# why\n  source = \"file\"\n  file = \"../meshes/a.rcfdmesh\"\n  # which\n  depth = 1.0e-1\n[b]\n"
        );
        assert_eq!(
            cut("mesh.nx = 4\nmesh.depth = 2", false),
            "mesh.source = \"file\"\nmesh.file = \"../meshes/a.rcfdmesh\"\nmesh.depth = 2"
        );
        assert_eq!(
            cut("[mesh.fan]\nlist = [1, # one\n 2]\n", false),
            "# one\n\n[mesh]\nsource = \"file\"\nfile = \"../meshes/a.rcfdmesh\"\n"
        );
    }

    #[test]
    fn json_members_keep_their_bytes() {
        assert_eq!(
            cut("{\n  \"mesh\": {\n    \"nx\": 4,\n    \"depth\": 1.0e-1\n  },\n  \"b\": 1E3\n}\n", true),
            "{\n  \"mesh\": {\n    \"source\": \"file\",\n    \"file\": \"../meshes/a.rcfdmesh\",\n    \"depth\": 1.0e-1\n  },\n  \"b\": 1E3\n}\n"
        );
        assert_eq!(
            cut("{\"b\": 1}", true),
            "{\"mesh\": {\"source\": \"file\", \"file\": \"../meshes/a.rcfdmesh\"},\"b\": 1}"
        );
    }
}
