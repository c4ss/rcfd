#![allow(dead_code)]
//! The folders of the F-1297 tests (ADR 1374), shared by `rcfd-api` and `rcfd-mcp`: those of F-1306, with links that a `..` follows. What
//! a text means is asked of the system, so one table serves Unix (the link first) and Windows (`..` by name).

#[path = "../relative_root_f1306/mod.rs"]
pub mod base;

use base::{folder_link, Folder};
use std::path::{Path, PathBuf};

pub struct Links {
    pub f: Folder,
    links: Vec<PathBuf>,
}

/// A way to write a folder from `cases`: what it is, and its text with a `/` at the end.
pub type Seed = (&'static str, String);

impl Links {
    /// Beside `a/b/proj` a folder `out/d/deep`; both meshes outside the root have the surface group `leaked` for `side`.
    pub fn new(at: &Path, tag: &str) -> Links {
        let f = Folder::new(at, &format!("f1297{tag}"));
        let mesh = std::fs::read_to_string(f.root().join("meshes/m.msh")).unwrap();
        let far = mesh.replace("\"side\"", "\"leaked\"");
        assert!(far != mesh);
        for (name, text) in [
            ("out/m.msh", &far),
            ("out/d/m.msh", &far),
            ("a/b/proj/m.msh", &mesh),
            ("a/b/proj/meshes/sub/m.msh", &mesh),
        ] {
            f.put(name, text);
        }
        f.put("out/d/deep/keep.txt", "x");
        let (far, near) = (
            f.top.join("out").join("d").join("deep"),
            f.root().join("meshes").join("sub"),
        );
        let mut links = Vec::new();
        for (link, target) in [
            ("cases/far", &far),
            ("cases/near", &near),
            ("back", &near),
            ("meshes/sub/far", &far),
            ("meshes/far", &far),
            ("cases/gone", &f.top.join("nothing")),
        ] {
            let link = link.split('/').fold(f.root(), |p, s| p.join(s));
            folder_link(target, &link);
            links.push(link);
        }
        Links { f, links }
    }

    pub fn cases(&self) -> PathBuf {
        self.f.root().join("cases")
    }

    pub fn seeds(&self) -> Vec<Seed> {
        let full = self.cases().to_string_lossy().replace('\\', "/");
        vec![
            ("no link", "../meshes/".into()),
            ("far, one up", "far/../".into()),
            ("far, two up", "far/../../".into()),
            ("far behind near", "near/far/../".into()),
            ("far, named as the meshes", "../meshes/far/../".into()),
            ("far, absolute", format!("{full}/far/../")),
            ("near, one up", "near/../".into()),
            ("near, two up", "near/../../cases/".into()),
            ("near, by name outside", "../back/../../cases/".into()),
            ("nowhere", "gone/../".into()),
        ]
    }

    /// The folder that the system opens for `text`, written from `cases`; `None` when it opens none.
    pub fn opens(&self, text: &str) -> Option<PathBuf> {
        self.cases().join(text).canonicalize().ok()
    }

    /// Whether that folder lies in the root.
    pub fn inside(&self, text: &str) -> bool {
        self.opens(text)
            .is_some_and(|p| p.starts_with(self.f.root().canonicalize().unwrap()))
    }

    /// What the system does with `text`, for the printed rows.
    pub fn says(&self, text: &str) -> String {
        match self.opens(text) {
            Some(p) => {
                let top = self.f.top.canonicalize().unwrap();
                p.strip_prefix(top).unwrap_or(&p).to_string_lossy().replace('\\', "/")
            }
            None => "nothing".into(),
        }
    }
}

impl Drop for Links {
    fn drop(&mut self) {
        for link in &self.links {
            #[cfg(unix)]
            let _ = std::fs::remove_file(link);
            #[cfg(windows)]
            let _ = std::fs::remove_dir(link);
        }
    }
}
