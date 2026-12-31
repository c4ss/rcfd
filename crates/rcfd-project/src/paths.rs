//! Path safety: a project-relative path must stay inside the project root (ADR 0122 P1).
//!
//! Refused: empty paths, absolute paths and drive or UNC prefixes, `..` components, components with
//! `:` (drive-relative paths and NTFS alternate streams), NUL, and any existing component that is a
//! symlink or junction. The deepest existing ancestor is then canonicalized and must lie under the
//! canonical root. Limit: this is a check-then-use test; a symlink created between the check and the
//! use is not caught (the project folder is trusted not to be raced by a hostile local process).

use crate::{ProjectError, Result};
use std::path::{Component, Path, PathBuf};

fn refuse(input: &str, component: impl Into<String>, reason: &'static str) -> ProjectError {
    ProjectError::PathRefused {
        input: input.to_string(),
        component: component.into(),
        reason,
    }
}

/// The reason of the refusal of a path whose deepest existing ancestor canonicalizes outside the root.
pub(crate) const OUTSIDE_ROOT: &str = "resolves outside the project root";

/// The project-relative form of `rel` (`/` separators, `.` components dropped) as [`resolve_in`] would build it, formed from
/// the text alone; `None` when `rel` has a component [`resolve_in`] refuses whatever the folder holds (empty, NUL, a prefix, a
/// root, `..`, a colon). Equal to `rel_string(root, &resolve_in(root, rel)?)` whenever that resolve succeeds.
pub(crate) fn lexical_rel(rel: &str) -> Option<String> {
    if rel.trim().is_empty() || rel.contains('\0') {
        return None;
    }
    let mut parts = Vec::new();
    for c in Path::new(rel).components() {
        match c {
            Component::CurDir => {}
            Component::Normal(s) => {
                let s = s.to_string_lossy();
                if s.contains(':') {
                    return None;
                }
                parts.push(s.into_owned());
            }
            _ => return None,
        }
    }
    (!parts.is_empty()).then(|| parts.join("/"))
}

/// Resolve `rel` (with `/` or the platform separator) under `root`, refusing any escape.
pub fn resolve_in(root: &Path, rel: &str) -> Result<PathBuf> {
    if rel.trim().is_empty() {
        return Err(refuse(rel, "", "empty path"));
    }
    if rel.contains('\0') {
        return Err(refuse(rel, rel, "NUL byte"));
    }
    let mut out = root.to_path_buf();
    let mut existing = true;
    for c in Path::new(rel).components() {
        match c {
            Component::Prefix(p) => {
                return Err(refuse(
                    rel,
                    p.as_os_str().to_string_lossy(),
                    "absolute path (drive or UNC prefix)",
                ))
            }
            Component::RootDir => return Err(refuse(rel, std::path::MAIN_SEPARATOR.to_string(), "absolute path")),
            Component::ParentDir => return Err(refuse(rel, "..", "parent-directory component")),
            Component::CurDir => {}
            Component::Normal(s) => {
                let s = s.to_string_lossy();
                if s.contains(':') {
                    return Err(refuse(
                        rel,
                        s,
                        "colon in component (drive-relative path or alternate stream)",
                    ));
                }
                out.push(&*s);
                if existing {
                    match std::fs::symlink_metadata(&out) {
                        // is_symlink is true for Windows junctions too (name-surrogate reparse points).
                        Ok(m) if m.file_type().is_symlink() => return Err(refuse(rel, s, "symlink or junction")),
                        Ok(_) => {}
                        Err(e) if e.kind() == std::io::ErrorKind::NotFound => existing = false,
                        Err(e) => {
                            return Err(ProjectError::Io {
                                op: "inspect path",
                                path: out,
                                source: e,
                            })
                        }
                    }
                }
            }
        }
    }
    // Defence in depth: the deepest existing ancestor must canonicalize under the canonical root.
    let canon_root = root.canonicalize().map_err(crate::io_err("canonicalize root", root))?;
    let mut probe = out.as_path();
    while !probe.exists() {
        match probe.parent() {
            Some(p) => probe = p,
            None => break,
        }
    }
    let canon = probe.canonicalize().map_err(crate::io_err("canonicalize", probe))?;
    if !canon.starts_with(&canon_root) {
        return Err(refuse(rel, probe.to_string_lossy(), OUTSIDE_ROOT));
    }
    Ok(out)
}

/// The folder that `path/..` is to the system (F-1297, ADR 1374 D1): the one rule for every `..` that is judged before a file
/// is opened. On Unix a link is followed first, so it is the folder above the link's target; on Windows the system takes `..`
/// out by name, as it is done here for everything that is no link. A root is its own parent. `None`: a link that leads
/// nowhere, or no name to take away (an empty path, a drive, a path that ends in `..`).
pub fn parent(path: &Path) -> Option<PathBuf> {
    match path.components().next_back()? {
        Component::RootDir => Some(path.to_path_buf()),
        Component::Normal(_) => {
            // only the last name matters: above `a/b`, `b` no link, is `a` wherever `a` leads
            if cfg!(unix) && path.symlink_metadata().is_ok_and(|m| m.file_type().is_symlink()) {
                let target = path.canonicalize().ok()?;
                return Some(target.parent().map_or_else(|| target.clone(), Path::to_path_buf));
            }
            path.parent().map(Path::to_path_buf)
        }
        _ => None,
    }
}

/// Why the file `file` (as written in a case, relative to `base`) is refused under the sandbox `root`; `None` when it is
/// inside (F-1261, ADR 1303 D1, D2; here since F-1603, ADR 1688 D3, so that the run service asks the same question). A `..`
/// that stays inside is allowed, and a missing file is judged by its nearest existing folder. Links count where they lead; a
/// UNC, device or other verbatim prefix is refused by name, without opening it, unless `root` lies on the same share.
pub fn outside(root: &Path, base: &Path, file: &str) -> Option<String> {
    use std::path::Prefix;
    let root = match root.canonicalize() {
        Ok(r) => r,
        Err(e) => return Some(format!("the sandbox root {} cannot be resolved: {e}", root.display())),
    };
    let refused = || Some(format!("file '{file}' is outside the sandbox"));
    let share = |p: &Path| match p.components().next() {
        Some(Component::Prefix(x)) => match x.kind() {
            Prefix::UNC(s, d) | Prefix::VerbatimUNC(s, d) => Some((s.to_ascii_lowercase(), d.to_ascii_lowercase())),
            Prefix::DeviceNS(_) | Prefix::Verbatim(_) => Some(Default::default()),
            Prefix::Disk(_) | Prefix::VerbatimDisk(_) => None,
        },
        _ => None,
    };
    let given = share(Path::new(file));
    if given.is_some() && given != share(&root) {
        return refused();
    }
    let base = if base.as_os_str().is_empty() {
        Path::new(".")
    } else {
        base
    };
    // as the reader opens it; a missing file by name, up to its nearest existing folder
    let found = base.join(file).canonicalize().ok().or_else(|| {
        let mut path = PathBuf::new();
        for c in base.canonicalize().ok()?.join(file).components() {
            match c {
                // F-1297 (ADR 1374 D4): as the system takes it; a link that leads nowhere has no parent
                Component::ParentDir => match parent(&path) {
                    Some(p) => path = p,
                    None if path.file_name().is_some() => return None,
                    None => {}
                },
                Component::CurDir => {}
                c => path.push(c),
            }
        }
        path.ancestors().find_map(|p| p.canonicalize().ok())
    });
    match found {
        Some(p) if p.starts_with(&root) => None,
        _ => refused(),
    }
}

/// `path` canonicalized, without the Windows verbatim prefix where the plain form names the same file (see
/// [`strip_verbatim`]); MSRV 1.75 has no `std::path::absolute`.
pub fn canonicalize(path: &Path) -> std::io::Result<PathBuf> {
    let c = path.canonicalize()?;
    Ok(c.to_str().and_then(strip_verbatim).map_or(c, PathBuf::from))
}

/// The plain form of a Windows verbatim path: `\\?\C:\x` to `C:\x`, `\\?\UNC\server\share\x` to
/// `\\server\share\x`. `None` (keep the verbatim form) for anything else and where the plain form would read
/// differently: 260 characters or more, a component ending in `.` or a space, or a reserved device name.
pub fn strip_verbatim(s: &str) -> Option<String> {
    let (plain, rest) = if let Some(r) = s.strip_prefix(r"\\?\UNC\") {
        (format!(r"\\{r}"), r)
    } else {
        let r = s.strip_prefix(r"\\?\")?;
        let b = r.as_bytes();
        if !(b.len() >= 3 && b[0].is_ascii_alphabetic() && b[1] == b':' && b[2] == b'\\') {
            return None;
        }
        (r.to_string(), &r[3..])
    };
    const RESERVED: [&str; 22] = [
        "CON", "PRN", "AUX", "NUL", "COM1", "COM2", "COM3", "COM4", "COM5", "COM6", "COM7", "COM8", "COM9", "LPT1",
        "LPT2", "LPT3", "LPT4", "LPT5", "LPT6", "LPT7", "LPT8", "LPT9",
    ];
    let odd = |c: &str| {
        let stem = c.split('.').next().unwrap_or("").trim_end().to_ascii_uppercase();
        c.ends_with(['.', ' ']) || RESERVED.contains(&stem.as_str())
    };
    (plain.len() < 260 && !rest.split('\\').any(odd)).then_some(plain)
}

/// `path` relative to `root` with `/` separators, if it is under `root`.
pub fn rel_string(root: &Path, path: &Path) -> Option<String> {
    let rel = path.strip_prefix(root).ok()?;
    let parts: Vec<String> = rel
        .components()
        .map(|c| c.as_os_str().to_string_lossy().into_owned())
        .collect();
    Some(parts.join("/"))
}
