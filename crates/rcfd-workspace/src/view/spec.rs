//! The view specification `rcfd-view` version 1 as types (ADR 0805 D1): what `show_view` reads with serde, and what
//! ts-rs writes for the Studio to `apps/studio-web/src/shared/generated/view.ts` (the test `generated_ts_is_fresh`).
//! An absent key and `null` are both `None`. The keys are those of `show_view`'s description (rcfd-mcp), so not
//! documented again here.
#![allow(missing_docs)]

use serde::Deserialize;
use ts_rs::TS;

/// A view specification: `panels`, or (ADR 0817 D3) the `run` whose case's category gives the layout.
#[derive(Debug, Clone, Deserialize, TS)]
#[serde(deny_unknown_fields)]
#[ts(optional_fields)]
pub struct ViewSpec {
    #[ts(as = "f64")]
    pub version: u64,
    pub title: Option<String>,
    pub layout: Option<ViewLayout>,
    pub panels: Option<Vec<ViewPanel>>,
    pub run: Option<String>,
}

/// The layout of a view.
#[derive(Debug, Clone, Deserialize, TS)]
#[serde(deny_unknown_fields)]
#[ts(optional_fields)]
pub struct ViewLayout {
    #[ts(as = "Option<f64>")]
    pub columns: Option<u64>,
}

/// One panel. A `mesh` panel names a mesh or a case (ADR 0807 D1); a `plot`, `field` or `monitor` panel a run or a case
/// whose newest run it follows (ADR 0807 D1, ADR 0859 D1).
#[derive(Debug, Clone, Deserialize, TS)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
#[ts(optional_fields)]
pub enum ViewPanel {
    Case {
        title: Option<String>,
        case: String,
    },
    Run {
        title: Option<String>,
        run: String,
    },
    Field {
        title: Option<String>,
        run: Option<String>,
        case: Option<String>,
        field: String,
        #[ts(as = "Option<f64>")]
        snapshot: Option<u64>,
    },
    Mesh {
        title: Option<String>,
        mesh: Option<String>,
        case: Option<String>,
    },
    Plot {
        title: Option<String>,
        run: Option<String>,
        case: Option<String>,
    },
    Monitor {
        title: Option<String>,
        run: Option<String>,
        case: Option<String>,
        monitor: String,
    },
    Table {
        title: Option<String>,
        runs: Vec<String>,
    },
    Setting {
        title: Option<String>,
        case: String,
        setting: String,
    },
    Process {
        title: Option<String>,
        case: String,
    },
    Picture(PicturePanel),
    MeshPicture {
        title: Option<String>,
        mesh: String,
    },
}

/// A `picture` panel (ADR 0854 D1): a derived picture of a run's stored field. Which of the optional keys a picture
/// takes is [`PictureKind::keys`].
#[derive(Debug, Clone, Deserialize, TS)]
#[serde(deny_unknown_fields)]
#[ts(optional_fields)]
pub struct PicturePanel {
    pub title: Option<String>,
    pub run: String,
    pub field: String,
    #[ts(as = "Option<f64>")]
    pub snapshot: Option<u64>,
    pub picture: PictureKind,
    pub level: Option<f64>,
    pub axis: Option<AxisName>,
    pub at: Option<f64>,
    pub keep: Option<Keep>,
    pub vectors: Option<bool>,
    #[ts(as = "Option<f64>")]
    pub seeds: Option<u64>,
}

/// The derived pictures (`derive_picture`'s kinds, ADR 0738).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
pub enum PictureKind {
    Iso,
    Streamlines,
    Slice,
    CutSurface,
}

impl PictureKind {
    /// The keys of a picture panel beyond `kind`, `title`, `run`, `field`, `snapshot` and `picture` (ADR 0854 D1).
    pub fn keys(self) -> &'static [&'static str] {
        match self {
            Self::Iso => &["level"],
            Self::Slice => &["axis", "at"],
            Self::CutSurface => &["axis", "at", "keep", "vectors"],
            Self::Streamlines => &["axis", "seeds"],
        }
    }

    /// Its name in the specification.
    pub fn name(self) -> &'static str {
        match self {
            Self::Iso => "iso",
            Self::Streamlines => "streamlines",
            Self::Slice => "slice",
            Self::CutSurface => "cut_surface",
        }
    }
}

/// An axis by name.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, TS)]
#[serde(rename_all = "lowercase")]
pub enum AxisName {
    X,
    Y,
    Z,
}

/// The side of a cut that is kept.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, TS)]
#[serde(rename_all = "lowercase")]
pub enum Keep {
    Below,
    Above,
}

impl Keep {
    /// Its name in the specification.
    pub fn name(self) -> &'static str {
        match self {
            Self::Below => "below",
            Self::Above => "above",
        }
    }
}

impl ViewPanel {
    /// Its `kind`.
    pub fn kind(&self) -> &'static str {
        match self {
            Self::Case { .. } => "case",
            Self::Run { .. } => "run",
            Self::Field { .. } => "field",
            Self::Mesh { .. } => "mesh",
            Self::Plot { .. } => "plot",
            Self::Monitor { .. } => "monitor",
            Self::Table { .. } => "table",
            Self::Setting { .. } => "setting",
            Self::Process { .. } => "process",
            Self::Picture(_) => "picture",
            Self::MeshPicture { .. } => "mesh_picture",
        }
    }

    /// Its `title`.
    pub fn title(&self) -> Option<&str> {
        match self {
            Self::Case { title, .. }
            | Self::Run { title, .. }
            | Self::Field { title, .. }
            | Self::Mesh { title, .. }
            | Self::Plot { title, .. }
            | Self::Monitor { title, .. }
            | Self::Table { title, .. }
            | Self::Setting { title, .. }
            | Self::Process { title, .. }
            | Self::MeshPicture { title, .. } => title.as_deref(),
            Self::Picture(p) => p.title.as_deref(),
        }
    }
}

/// The TypeScript of the types above, as `apps/studio-web/src/shared/generated/view.ts` holds it.
pub fn typescript() -> String {
    let decls = [
        ViewSpec::decl(),
        ViewLayout::decl(),
        ViewPanel::decl(),
        PicturePanel::decl(),
        PictureKind::decl(),
        AxisName::decl(),
        Keep::decl(),
    ];
    let mut out = String::from(
        "// Generated from crates/rcfd-workspace/src/view/spec.rs by ts-rs; do not edit. Regenerate with\n// RCFD_WRITE_TS=1 cargo test -p rcfd-workspace --lib generated_ts_is_fresh.\n",
    );
    for d in decls {
        out.push_str("\nexport ");
        out.push_str(&d);
        out.push('\n');
    }
    out
}

#[cfg(test)]
mod tests {
    /// The Studio's generated types are this module's; `RCFD_WRITE_TS=1` writes them first.
    #[test]
    fn generated_ts_is_fresh() {
        let path =
            std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../apps/studio-web/src/shared/generated/view.ts");
        let want = super::typescript();
        if std::env::var_os("RCFD_WRITE_TS").is_some() {
            std::fs::create_dir_all(path.parent().unwrap()).unwrap();
            std::fs::write(&path, &want).unwrap();
        }
        let have = std::fs::read_to_string(&path).unwrap_or_default().replace("\r\n", "\n");
        assert!(
            have == want,
            "{} is stale: RCFD_WRITE_TS=1 cargo test -p rcfd-workspace --lib generated_ts_is_fresh",
            path.display()
        );
    }
}
