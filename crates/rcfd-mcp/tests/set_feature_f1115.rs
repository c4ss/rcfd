//! ADR 1360 (F-1115): the project tool `set_feature` through the `rcfd-mcp` server. T1 on and off gives the file's bytes
//! back (N2: they differ in between); T2 chains; T3 one journal line and one revision per write; T4 the reply's diagnostics
//! are `validate_case`'s; T5 wrong regions; T6 refusals; T7 calls that write nothing; E1 a toggled case runs with the bits
//! of the case written by hand (N1: another value gives other bits). R1 (amendment 2) `edit_case`'s refusals are the base's
//! byte for byte (ignored: it needs the base's `rcfd-mcp` in the folder `F1115_BASE_BIN`).

mod common;

use common::*;
use rcfd_api::case::Case;
use rcfd_api::sim::Simulation;
use rcfd_api::solid_case::{run_solid_case_file, SolidCase};
use rcfd_project::records::hash_bytes;
use rcfd_project::Project;
use serde_json::{json, Value};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

fn verdict(ok: bool) -> &'static str {
    if ok {
        "met"
    } else {
        "MISSED"
    }
}

fn seed(n: &str) -> String {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/validate_case_corrected_f1032");
    std::fs::read_to_string(dir.join(format!("{n}.toml")))
        .unwrap()
        .replace("\r\n", "\n")
}

/// The clean flow case and the clean solid case of F-1032.
fn flow() -> String {
    seed("c01")
}

fn solid() -> String {
    seed("s00")
}

/// A fresh project with the two meshes and its server.
struct Bench {
    dir: PathBuf,
    mcp: Mcp,
}

impl Bench {
    fn new(name: &str) -> Bench {
        let dir = scratch(&format!("f1115-{name}")).join("proj");
        Project::create(&dir, name, "test").unwrap();
        let roles = Path::new(env!("CARGO_MANIFEST_DIR")).join("../rcfd-io/tests/data/region_roles");
        let mesh = dir.join("meshes/rotor_stator_360");
        std::fs::create_dir_all(&mesh).unwrap();
        for e in std::fs::read_dir(roles.join("rotor_stator_360")).unwrap().flatten() {
            std::fs::copy(e.path(), mesh.join(e.file_name())).unwrap();
        }
        std::fs::copy(roles.join("solid_blade.msh"), dir.join("meshes/solid_blade.msh")).unwrap();
        let d = dir.to_string_lossy().to_string();
        let mcp = Mcp::start(&["--project", &d, "--root", &d]);
        Bench { dir, mcp }
    }

    fn write(&self, case: &str, text: &str) {
        std::fs::write(self.dir.join(case), text).unwrap();
    }

    fn read(&self, case: &str) -> String {
        String::from_utf8(std::fs::read(self.dir.join(case)).unwrap()).unwrap()
    }

    /// `set_feature` with `more` added to the call.
    fn call(&mut self, case: &str, feature: &str, enabled: bool, more: &Value) -> Value {
        let mut args = json!({"case": case, "feature": feature, "enabled": enabled});
        for (k, v) in more.as_object().into_iter().flatten() {
            args[k] = v.clone();
        }
        self.mcp.call("set_feature", args)
    }

    fn set(&mut self, case: &str, feature: &str, enabled: bool, more: &Value) -> Value {
        ok(&self.call(case, feature, enabled, more))
    }

    /// Every file of the project with its bytes.
    fn files(&self) -> BTreeMap<String, Vec<u8>> {
        let mut out = BTreeMap::new();
        let mut stack = vec![self.dir.clone()];
        while let Some(d) = stack.pop() {
            for e in std::fs::read_dir(&d).unwrap().flatten() {
                let p = e.path();
                if p.is_dir() {
                    stack.push(p);
                } else {
                    let rel = p.strip_prefix(&self.dir).unwrap().to_string_lossy().replace('\\', "/");
                    out.insert(rel, std::fs::read(&p).unwrap());
                }
            }
        }
        out
    }

    fn journal(&self) -> Vec<Value> {
        std::fs::read_to_string(self.dir.join(".rcfd/edits.jsonl"))
            .unwrap_or_default()
            .lines()
            .map(|l| serde_json::from_str(l).unwrap())
            .collect()
    }

    /// The names of the kept revisions (not their validation records).
    fn revisions(&self) -> Vec<String> {
        let prefix = ".rcfd/revisions/";
        let names = self.files().into_keys();
        names
            .filter_map(|n| n.strip_prefix(prefix).map(String::from))
            .filter(|n| !n.contains('.'))
            .collect()
    }

    /// The diagnostics of `validate_case`: every page repeats the whole list (ADR 1360 amendment 4).
    fn validate(&mut self, case: &str) -> Vec<Value> {
        let v = ok(&self.mcp.call("validate_case", json!({"case": case})));
        v["diagnostics"].as_array().unwrap().clone()
    }

    /// The diagnostics of every page of `validate_case` added up (the records of T4 and T4b).
    fn validate_pages(&mut self, case: &str) -> Vec<Value> {
        let mut out = Vec::new();
        let mut offset = 0;
        loop {
            let v = ok(&self.mcp.call("validate_case", json!({"case": case, "offset": offset})));
            out.extend(v["diagnostics"].as_array().unwrap().iter().cloned());
            match v["next_offset"].as_u64() {
                Some(n) => offset = n,
                None => return out,
            }
        }
    }
}

struct Toggle {
    name: &'static str,
    file: &'static str,
    text: String,
    feature: &'static str,
    args: Value,
}

/// The call for the porous zone.
fn porous(fixed: bool) -> Value {
    let mut v = json!({"regions": ["stator"], "params": {"sources.{name}.permeability": 0.01}});
    if fixed {
        v["params"]["sources.{name}.model"] = json!("darcy_forchheimer");
    }
    v
}

/// The clean flow case with an outflow at the upstream side of the mixing plane.
fn open_plane() -> String {
    let wall = "[boundaries.rotor_interface]\nvelocity = \"fixed\"";
    let open = "[boundaries.rotor_interface]\nvelocity = \"zero_gradient\"\npressure = \"fixed\"";
    assert!(flow().contains(wall));
    flow().replace(wall, open)
}

/// The toggles of T1 and T3: every switch form, flow and solid, TOML and JSON, the key absent and at off. `fixed`: with
/// the set-ups corrected by ADR 1360 amendment 3; `off_before`: the solid collection
/// is a feature the file does not have (amendment 4).
fn toggles(fixed: bool, off_before: bool) -> Vec<Toggle> {
    let t = |name, file, text: String, feature, args| Toggle {
        name,
        file,
        text,
        feature,
        args,
    };
    let (c, s) = (flow(), solid());
    let doc = rcfd_api::feature_toggle::document(&c, false).unwrap();
    let written = serde_json::to_string_pretty(&doc).unwrap() + "\n";
    let planes =
        json!({"mixing_plane.upstream_patch": "rotor_interface", "mixing_plane.downstream_patch": "stator_interface"});
    let (toml, json_file) = ("cases/a.toml", "cases/a.json");
    vec![
        t("false, no key", toml, c.clone(), "energy", json!({})),
        t(
            "false, key at off with a comment",
            toml,
            format!("{c}\n[energy] # heat\nenabled = false # off for now\n\n# the end"),
            "energy",
            json!({}),
        ),
        t("false, CRLF", toml, c.replace('\n', "\r\n"), "energy", json!({})),
        t(
            "model",
            toml,
            c.clone(),
            "rheology",
            json!({"params": {"rheology.model": "power_law", "rheology.power_index": 0.8}}),
        ),
        t(
            "model at off",
            toml,
            format!("{c}\n[rheology]\nmodel = \"newtonian\" # water\n"),
            "rheology",
            json!({"params": {"rheology.model": "power_law"}}),
        ),
        t(
            "variant with a region",
            toml,
            c.clone(),
            "mrf",
            json!({"regions": ["rotor"], "params": {"sources.{name}.angular_velocity": 3.0}}),
        ),
        t(
            "variant beside another",
            toml,
            format!("{c}\n[sources.keep]\ntype = \"acceleration\"\n"),
            "porous",
            porous(fixed),
        ),
        t(
            "collection",
            toml,
            c.clone(),
            "scalars",
            json!({"params": {"scalars.dye.diffusivity": 0.1}}),
        ),
        t(
            "table that changes the mesh",
            toml,
            c.clone(),
            "excluded_zones",
            json!({"regions": ["stator"]}),
        ),
        t(
            "two attachments",
            toml,
            if fixed { open_plane() } else { c.clone() },
            "mixing_plane",
            if fixed {
                json!({"regions": planes, "params": {"mixing_plane.bands": 1}})
            } else {
                json!({ "regions": planes })
            },
        ),
        t(
            "solid table",
            toml,
            s.clone(),
            if fixed { "buckling" } else { "cyclic_modal" },
            json!({}),
        ),
        t("solid value", toml, s.clone(), "modal", json!({})),
        t(
            "solid collection",
            toml,
            s,
            if off_before { "supports" } else { "loads" },
            if off_before {
                json!({"regions": {"supports.q.set": "root"}, "params": {"supports.q": {"component": "x", "stiffness": 1.0e5}}})
            } else {
                json!({"regions": {"loads.q.set": "wetted"}, "params": {"loads.q": {"kind": "pressure", "pressure": 500.0}}})
            },
        ),
        t(
            "JSON in the writer's layout",
            json_file,
            written,
            "mrf",
            json!({"regions": ["rotor"]}),
        ),
        t("JSON on one line", json_file, doc.to_string(), "energy", json!({})),
    ]
}

/// T1, N2 and T3.
fn bytes_back(fixed: bool, off_before: bool) {
    let mut b = Bench::new(match (fixed, off_before) {
        (false, _) => "t1",
        (_, false) => "t1b",
        _ => "t1c",
    });
    let all = toggles(fixed, off_before);
    let (mut back, mut differ, mut kept, mut writes) = (0, 0, 0, 0);
    for t in &all {
        for f in ["cases/a.toml", "cases/a.json"] {
            let _ = std::fs::remove_file(b.dir.join(f));
        }
        b.write(t.file, &t.text);
        for enabled in [true, false] {
            let (lines, revs) = (b.journal().len(), b.revisions().len());
            let args = if enabled { t.args.clone() } else { json!({}) };
            let v = b.set(t.file, t.feature, enabled, &args);
            assert_eq!(v["state"]["on"], enabled, "{}: {v}", t.name);
            assert_eq!(v["written"], true, "{}: {v}", t.name);
            writes += 1;
            let now = b.read(t.file);
            let hash = hash_bytes(now.as_bytes());
            let journal = b.journal();
            let last = journal.last().unwrap();
            let file = b.dir.join(".rcfd/revisions").join(hash.trim_start_matches("fnv64:"));
            let good = journal.len() == lines + 1
                && last["who"] == "set_feature"
                && last["path"] == t.file
                && last["new_hash"] == hash.as_str()
                && v["new_hash"] == hash.as_str()
                && std::fs::read(file).is_ok_and(|x| x == now.as_bytes())
                && b.revisions().len() <= revs + 1;
            kept += usize::from(good);
            if !good {
                println!("T3 {} enabled {enabled}: {last}", t.name);
            }
            if enabled {
                differ += usize::from(now != t.text);
            } else {
                let same = now == t.text && v["restored"] == true;
                back += usize::from(same);
                if !same {
                    println!("T1 {}: restored {}, text:\n{now}", t.name, v["restored"]);
                }
            }
        }
    }
    let n = all.len();
    let (t1, n2, t3) = (n >= 12 && back == n, differ == n, kept == writes);
    println!(
        "T1: {back} of {n} toggles byte-equal after off (limit all, at least 12): {}",
        verdict(t1)
    );
    println!("N2: {differ} of {n} differ after on (limit all): {}", verdict(n2));
    println!(
        "T3: {kept} of {writes} writes with 1 journal line, the revision of new_hash and at most 1 more revision (limit all): {}",
        verdict(t3)
    );
    assert!(t1 && n2 && t3);
}

/// T2: chains of toggles.
fn chains(fixed: bool) {
    let mut b = Bench::new(if fixed { "t2b" } else { "t2" });
    let c = "cases/a.toml";
    let base = flow();
    let on = |r: &str| json!({ "regions": [r] });
    // two features, taken off in the reverse order
    b.write(c, &base);
    b.set(c, "energy", true, &json!({}));
    b.set(c, "mrf", true, &on("rotor"));
    b.set(c, "mrf", false, &json!({}));
    let v = b.set(c, "energy", false, &json!({}));
    let nested = b.read(c) == base && v["restored"] == true;
    // one feature on two regions, one call after the other
    b.write(c, &base);
    b.set(c, "mrf", true, &on("rotor"));
    let two = b.set(c, "mrf", true, &on("stator"));
    let v = b.set(c, "mrf", false, &json!({}));
    let regions = two["state"]["regions"].as_array().unwrap().len() == 2 && b.read(c) == base && v["restored"] == true;
    // an edit between on and off is kept
    b.write(c, &base);
    let v = b.set(c, "mrf", true, &on("rotor"));
    let e = json!({"path": c, "base_hash": v["new_hash"], "set": {"physics.nu": 0.02}});
    ok(&b.mcp.call("edit_case", e));
    let v = b.set(c, "mrf", false, &json!({}));
    let edited =
        v["restored"] == false && v["state"]["on"] == false && b.read(c) == base.replace("nu = 0.01", "nu = 0.02");
    // a journal line whose undo gives other bytes than the old hash is not used
    let unkept = format!("# no revision holds this text\n{base}");
    b.write(c, if fixed { &unkept } else { &base });
    b.set(c, "mrf", true, &on("rotor"));
    let mut lines = b.journal();
    let last = lines.last_mut().unwrap();
    last["undo"]["old"] = json!("# not the text of before\n");
    let text: String = lines.iter().map(|l| format!("{l}\n")).collect();
    std::fs::write(b.dir.join(".rcfd/edits.jsonl"), text).unwrap();
    let v = b.set(c, "mrf", false, &json!({}));
    let altered = v["restored"] == false && v["state"]["on"] == false && !b.read(c).contains("not the text of before");
    println!("T2: two features nested, bytes back: {}", verdict(nested));
    println!("T2: one feature on two regions, bytes back: {}", verdict(regions));
    println!("T2: edit between kept, off, restored false: {}", verdict(edited));
    println!("T2: altered undo not used, off, restored false: {}", verdict(altered));
    assert!(nested && regions && edited && altered);
}

/// T4: the diagnostics of the reply are those of `validate_case` about the feature.
#[test]
#[ignore = "ADR 1360 amendment 3: record of a set-up defect; t4b is the corrected check"]
fn t4_diagnostics_are_those_of_validate_case() {
    let mut b = Bench::new("t4");
    let c = "cases/a.toml";
    let modal = solid().replace("[output]", "[analysis]\ntype = \"modal\"\n\n[output]");
    let planes =
        json!({"mixing_plane.upstream_patch": "rotor_interface", "mixing_plane.downstream_patch": "stator_interface"});
    let calls = [
        (flow(), "mrf", json!({"regions": ["rotor"]})),
        (flow(), "mixing_plane", json!({ "regions": planes })),
        (solid(), "cyclic_modal", json!({})),
        (solid(), "viscoelastic_materials", json!({"regions": ["blade"]})),
        (modal, "nonlinear", json!({})),
    ];
    let n = calls.len();
    let (mut equal, mut requires, mut conflicts) = (0, 0, 0);
    for (text, feature, args) in calls {
        b.write(c, &text);
        let v = b.set(c, feature, true, &args);
        let paths: Vec<Value> = v["state"]["regions"]
            .as_array()
            .unwrap()
            .iter()
            .map(|r| r["path"].clone())
            .collect();
        let want: Vec<Value> = b
            .validate_pages(c)
            .into_iter()
            .filter(|d| match d["code"].as_str().unwrap() {
                "VC240" | "VC250" => {
                    d["feature"] == feature || d["with"].as_array().is_some_and(|w| w.contains(&json!(feature)))
                }
                "VC200" | "VC220" => paths.contains(&d["path"]),
                _ => false,
            })
            .collect();
        let got = v["diagnostics"].as_array().unwrap();
        let count = |code: &str| got.iter().filter(|d| d["code"] == code).count();
        requires += count("VC240");
        conflicts += count("VC250");
        equal += usize::from(*got == want);
        println!(
            "T4 {feature}: {} diagnostics, {} by validate_case",
            got.len(),
            want.len()
        );
    }
    let ok = equal == n && requires >= 1 && conflicts >= 1;
    println!(
        "T4: {equal} of {n} equal (limit all); VC240 {requires}, VC250 {conflicts} (limit at least 1 each): {}",
        verdict(ok)
    );
    assert!(ok);
}

/// (solid, feature, arguments, code, valid names of the kind, the nearest one)
type WrongRegion<'a> = (bool, &'a str, Value, &'a str, &'a [&'a str], &'a str);

/// T5: a region that is missing or of another kind.
fn wrong_regions(fixed: bool) {
    let mut b = Bench::new(if fixed { "t5b" } else { "t5" });
    let zones: &[&str] = &["rotor", "stator"];
    let patches: &[&str] = &[
        "casing",
        "hub",
        "inlet",
        "outlet",
        "rotor_interface",
        "stator_interface",
    ];
    let plane = |up: &str| json!({"regions": {"mixing_plane.upstream_patch": up, "mixing_plane.downstream_patch": "stator_interface"}});
    let load = |set: &str| json!({"regions": {"loads.q.set": set}, "params": {"loads.q.kind": "pressure"}});
    let one = |r: &str| json!({ "regions": [r] });
    let (sets, elements, first): (&[&str], &[&str], &str) = if fixed {
        (&["all", "root", "wetted"], &["all", "blade"], "all")
    } else {
        (&["root", "wetted"], &["blade"], "root")
    };
    let calls: Vec<WrongRegion> = vec![
        (false, "mrf", one("hub"), "VC220", zones, "rotor"),
        (false, "mrf", one("rotr"), "VC200", zones, "rotor"),
        (false, "excluded_zones", one("stater"), "VC200", zones, "stator"),
        (false, "mixing_plane", plane("rotor"), "VC220", patches, "hub"),
        (
            false,
            "mixing_plane",
            plane("rotor_interfce"),
            "VC200",
            patches,
            "rotor_interface",
        ),
        (false, "boundary_conditions", one("hubb"), "VC200", patches, "hub"),
        (true, "loads", load("blade"), "VC220", sets, first),
        (true, "loads", load("weted"), "VC200", sets, "wetted"),
        (true, "elastic_material", one("bladde"), "VC200", elements, "blade"),
    ];
    let n = calls.len();
    let mut good = 0;
    for (is_solid, feature, args, code, valid, first) in calls {
        let c = "cases/a.toml";
        b.write(c, &if is_solid { solid() } else { flow() });
        let before = b.files();
        let r = b.call(c, feature, true, &args);
        let e = &r["structuredContent"]["error"];
        let d = &e["data"]["diagnostics"][0];
        let mut names: Vec<&str> = d["valid"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(Value::as_str)
            .collect();
        names.sort_unstable();
        names.dedup();
        let near = d["nearest"].as_array().cloned().unwrap_or_default();
        let ok = r["isError"] == true
            && e["code"] == 1003
            && d["code"] == code
            && names == valid
            && near.len() == valid.len().min(3)
            && near[0] == first
            && b.files() == before;
        good += usize::from(ok);
        if !ok {
            println!("T5 {feature} {args}: {r}");
        }
    }
    println!("T5: {good} of {n} wrong regions refused with 1003, the valid names, the nearest three, nothing written (limit all, at least 6): {}", verdict(good == n));
    assert!(good == n && n >= 6);
}

/// T6: the other refusals.
#[test]
fn t6_wrong_calls_are_refused_and_write_nothing() {
    let mut b = Bench::new("t6");
    let c = "cases/a.toml";
    b.write(c, &flow());
    let before = b.files();
    let stale = hash_bytes(b"another text");
    let calls = [
        ("unknown feature", "mfr", json!({}), 1003),
        ("feature of a solid case", "modal", json!({}), 1003),
        ("model without its value", "turbulence", json!({}), 1003),
        (
            "path of another feature",
            "energy",
            json!({"params": {"turbulence.model": "k_epsilon"}}),
            1003,
        ),
        (
            "region in params",
            "mrf",
            json!({"regions": ["rotor"], "params": {"sources.rotor.cell_zone": "nowhere"}}),
            1003,
        ),
        (
            "value out of range",
            "rheology",
            json!({"params": {"rheology.model": "power_law", "rheology.power_index": 50.0}}),
            1003,
        ),
        ("stale base_hash", "energy", json!({ "base_hash": stale }), 1200),
    ];
    let n = calls.len();
    let mut good = 0;
    for (what, feature, args, code) in calls {
        let r = b.call(c, feature, true, &args);
        let e = &r["structuredContent"]["error"];
        let near = what != "unknown feature"
            || e["data"]["nearest"]
                .as_array()
                .is_some_and(|a| a.len() == 3 && a.contains(&json!("mrf")));
        let ok = r["isError"] == true && e["code"] == code && near && b.files() == before;
        good += usize::from(ok);
        println!("T6 {what}: {} {}", e["code"], e["message"]);
    }
    println!(
        "T6: {good} of {n} refused, every file as before (limit all): {}",
        verdict(good == n)
    );
    assert_eq!(good, n);
}

/// T7: a dry run, and the same call again.
#[test]
fn t7_a_dry_run_and_a_repeated_call_write_nothing() {
    let mut b = Bench::new("t7");
    let c = "cases/a.toml";
    b.write(c, &flow());
    let mut args = json!({"regions": ["rotor"], "params": {"sources.{name}.angular_velocity": 3.0}, "dry_run": true});
    let before = b.files();
    let v = b.set(c, "mrf", true, &args);
    let dry = v["written"] == false && v["state"]["on"] == true && b.files() == before;
    args["dry_run"] = json!(false);
    let w = b.set(c, "mrf", true, &args);
    let same_hash = w["written"] == true && w["new_hash"] == v["new_hash"];
    let before = b.files();
    let v = b.set(c, "mrf", true, &args);
    let again = v["written"] == false && v["state"]["on"] == true && b.files() == before;
    println!("T7: dry run writes nothing: {}", verdict(dry && same_hash));
    println!("T7: the same call again writes nothing: {}", verdict(again));
    assert!(dry && same_hash && again);
}

/// The bits of the velocity, the pressure and the face fluxes after 5 iterations.
fn flow_bits(path: &Path) -> Vec<u64> {
    let case = Case::load(path).unwrap();
    let mut sim = Simulation::new(&case).unwrap_or_else(|e| panic!("{e:?}"));
    for _ in 0..5 {
        sim.step();
    }
    assert!(sim.failure().is_none(), "{:?}", sim.failure());
    let mut v: Vec<u64> = ["ux", "uy", "uz", "p"]
        .iter()
        .flat_map(|n| sim.field(n).unwrap())
        .map(f64::to_bits)
        .collect();
    v.extend(sim.flux().iter().map(|x| x.to_bits()));
    v
}

/// The result file of a solid case.
fn solid_bytes(path: &Path, out: &Path) -> Vec<u8> {
    std::fs::create_dir_all(out).unwrap();
    run_solid_case_file(path, Some(out)).unwrap_or_else(|e| panic!("{e:?}"));
    std::fs::read(out.join("blade.vtu")).unwrap()
}

/// E1 and N1: the toggled case, the same case by hand, and by hand with another value.
fn same_bits(fixed: bool) {
    let mut b = Bench::new(if fixed { "e1b" } else { "e1" });
    let flows = [
        (
            "mrf",
            json!({"regions": ["rotor"], "params": {"sources.{name}.angular_velocity": 3.0}}),
            "\n[sources.rotor]\ntype = \"mrf\"\nzone = \"cell_zone\"\ncell_zone = \"rotor\"\nangular_velocity = 3.0\n",
            ("= 3.0", "= 4.0"),
        ),
        (
            "porous",
            porous(fixed),
            "\n[sources.stator]\ntype = \"porous\"\nzone = \"cell_zone\"\ncell_zone = \"stator\"\npermeability = 0.01\nmodel = \"darcy_forchheimer\"\n",
            ("= 0.01\n", "= 0.02\n"),
        ),
        (
            "rheology",
            json!({"params": {"rheology.model": "power_law", "rheology.consistency_index": 0.02, "rheology.power_index": 0.8}}),
            "\n[rheology]\nmodel = \"power_law\"\nconsistency_index = 0.02\npower_index = 0.8\n",
            ("= 0.8", "= 0.9"),
        ),
    ];
    let (mut settings, mut bits, mut differ) = (0, 0, 0);
    for (feature, args, by_hand, (from, to)) in flows {
        let (a, h, n) = ("cases/a.toml", "cases/hand.toml", "cases/other.toml");
        b.write(a, &flow());
        b.set(a, feature, true, &args);
        b.write(h, &(flow() + by_hand));
        b.write(n, &(flow() + &by_hand.replace(from, to)));
        let tree = |c: &str| Case::load(b.dir.join(c)).unwrap().tree.to_json();
        settings += usize::from(tree(a) == tree(h));
        let hand = flow_bits(&b.dir.join(h));
        bits += usize::from(flow_bits(&b.dir.join(a)) == hand);
        differ += usize::from(flow_bits(&b.dir.join(n)) != hand);
    }
    let (a, h, n) = ("cases/a.toml", "cases/hand.toml", "cases/other.toml");
    let by_hand = "\n[loads.q]\nkind = \"pressure\"\nset = \"wetted\"\npressure = 500.0\n";
    b.write(a, &solid());
    let args =
        json!({"regions": {"loads.q.set": "wetted"}, "params": {"loads.q": {"kind": "pressure", "pressure": 500.0}}});
    b.set(a, "loads", true, &args);
    b.write(h, &(solid() + by_hand));
    b.write(n, &(solid() + &by_hand.replace("500.0", "600.0")));
    let tree = |c: &str| SolidCase::load(b.dir.join(c)).unwrap().tree.to_json();
    settings += usize::from(tree(a) == tree(h));
    let run = |c: &str, out: &str| solid_bytes(&b.dir.join(c), &b.dir.join(out));
    let hand = run(h, "out_hand");
    bits += usize::from(run(a, "out_a") == hand);
    differ += usize::from(run(n, "out_other") != hand);
    println!(
        "E1: resolved settings equal {settings} of 4, result bits equal {bits} of 4 (limit 4 and 4): {}",
        verdict(settings == 4 && bits == 4)
    );
    println!(
        "N1: another value gives other bits {differ} of 4 (limit 4): {}",
        verdict(differ == 4)
    );
    assert!(settings == 4 && bits == 4 && differ == 4);
}

/// One server of the program `exe` on `dir`: the raw reply line of each call of `edit_case`.
fn raw_replies(exe: &Path, dir: &Path, calls: &[(&str, Value, i64)]) -> Vec<String> {
    use std::io::{BufRead, BufReader, Write};
    use std::process::{Command, Stdio};
    let mut child = Command::new(exe)
        .arg("--project")
        .arg(dir)
        .arg("--root")
        .arg(dir)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap_or_else(|e| panic!("{}: {e}", exe.display()));
    let mut stdin = child.stdin.take().unwrap();
    let mut stdout = BufReader::new(child.stdout.take().unwrap());
    let replies = calls
        .iter()
        .enumerate()
        .map(|(i, (what, args, _))| {
            // the lock of another writer is held for the call that is about it
            let _held = (*what == "held edit lock")
                .then(|| rcfd_project::atomic::lock_edit(dir, "cases/a.toml", "another writer").unwrap());
            let params = json!({"name": "edit_case", "arguments": args});
            let req = json!({"jsonrpc": "2.0", "id": i, "method": "tools/call", "params": params});
            writeln!(stdin, "{req}").unwrap();
            stdin.flush().unwrap();
            let mut line = String::new();
            stdout.read_line(&mut line).unwrap();
            line
        })
        .collect();
    drop(stdin);
    let _ = child.wait();
    replies
}

/// R1 (ADR 1360 amendment 2): every kind of refusal of `edit_case`, by the base's program and by this one.
#[test]
#[ignore = "ADR 1360 amendment 2 (R1): needs the base's rcfd-mcp, folder in F1115_BASE_BIN; run once"]
fn r1_edit_case_refuses_as_the_base_does() {
    let name = format!("rcfd-mcp{}", std::env::consts::EXE_SUFFIX);
    let base = PathBuf::from(std::env::var_os("F1115_BASE_BIN").expect("F1115_BASE_BIN")).join(name);
    let head = PathBuf::from(env!("CARGO_BIN_EXE_rcfd-mcp"));
    let b = Bench::new("r1");
    let dir = b.dir.clone();
    let inline = flow().replace("[physics]\nnu = 0.01\n", "[physics]\nnu = [\n  0.01,\n][0]\n");
    assert_ne!(inline, flow());
    // energy written as an inline table: valid, and its keys have no line of their own
    let table = format!("energy = {{ enabled = false }}\n{}", flow());
    b.write("cases/a.toml", &flow());
    b.write("cases/broken.toml", &inline);
    b.write("cases/table.toml", &table);
    b.write("cases/invalid.toml", &flow().replace("nu = 0.01", "nu = \"thick\""));
    b.write("cases/a.json", "{\"physics\": ");
    b.write("cases/a.txt", &flow());
    b.write("cases/plain", &flow());
    let latin: &[u8] = b"title = \"\xe9\"\n";
    std::fs::write(dir.join("cases/latin.toml"), latin).unwrap();
    let hash = |f: &str| hash_bytes(&std::fs::read(dir.join(f)).unwrap());
    let stale = hash_bytes(b"another text");
    let nu = json!({"physics.nu": 0.02});
    let edit = |f: &str, set: Value| json!({"path": f, "base_hash": hash(f), "set": set});
    let to = |f: &str| json!({"path": f, "base_hash": stale, "set": nu});
    let with = |mut v: Value, k: &str, x: Value| {
        v[k] = x;
        v
    };
    let a = "cases/a.toml";
    let long = "x".repeat(501);
    let calls: Vec<(&str, Value, i64)> = vec![
        (
            "reason too long",
            with(edit(a, nu.clone()), "reason", json!(long)),
            -32602,
        ),
        ("path outside", to("../a.toml"), 1004),
        ("absolute path", to("C:/a.toml"), 1004),
        ("runs/", to("runs/r1/case.toml"), 1004),
        ("RUNS/", to("RUNS/r1/case.toml"), 1004),
        (".rcfd/", to(".rcfd/a.toml"), 1004),
        (".RCFD/", to(".RCFD/a.toml"), 1004),
        ("the manifest", to("rcfd-project.json"), 1004),
        ("another extension", to("cases/a.txt"), 1003),
        ("no extension", to("cases/plain"), 1003),
        ("empty set", edit(a, json!({})), -32602),
        ("missing file", to("cases/none.toml"), 1202),
        ("stale base_hash", to(a), 1200),
        ("not UTF-8", edit("cases/latin.toml", nu.clone()), 1003),
        ("does not parse, TOML", edit("cases/broken.toml", nu.clone()), 1003),
        ("does not parse, JSON", edit("cases/a.json", nu.clone()), 1003),
        ("not a valid case", edit("cases/invalid.toml", nu.clone()), 1003),
        ("unknown key", edit(a, json!({"physics.mu": 1.0})), 1003),
        ("wrong type", edit(a, json!({"physics.nu": "thick"})), 1003),
        ("out of range", edit(a, json!({"physics.nu": -1.0})), 1003),
        ("semantic error", edit(a, json!({"electric.enabled": true})), 1003),
        ("mesh file outside", edit(a, json!({"mesh.file": "../../m.msh"})), 1004),
        (
            "mesh does not build",
            edit(a, json!({"mesh.file": "../meshes/none.msh"})),
            1003,
        ),
        (
            "no line of its own",
            edit("cases/table.toml", json!({"energy.enabled": true})),
            1003,
        ),
        ("held edit lock", edit(a, nu.clone()), 1201),
        (
            "two faults: manifest, long reason",
            with(to("rcfd-project.json"), "reason", json!(long)),
            -32602,
        ),
        (
            "two faults: extension, empty set",
            with(to("cases/a.txt"), "set", json!({})),
            1003,
        ),
        (
            "two faults: missing file, empty set",
            with(to("cases/none.toml"), "set", json!({})),
            -32602,
        ),
        ("two faults: stale hash, not UTF-8", to("cases/latin.toml"), 1200),
        (
            "two faults: stale hash, unknown key",
            with(to(a), "set", json!({"physics.mu": 1.0})),
            1200,
        ),
        (
            "reason no string",
            with(edit(a, nu.clone()), "reason", json!(5)),
            -32602,
        ),
    ];
    let before = b.files();
    let old = raw_replies(&base, &dir, &calls);
    let same_files = b.files() == before;
    let new = raw_replies(&head, &dir, &calls);
    let same_files = same_files && b.files() == before;
    let (mut equal, mut coded) = (0, 0);
    for (i, (what, _, code)) in calls.iter().enumerate() {
        equal += usize::from(old[i] == new[i] && !new[i].is_empty());
        let v: Value = serde_json::from_str(&new[i]).unwrap();
        let tool = &v["result"]["structuredContent"]["error"];
        let e = if tool.is_null() { &v["error"] } else { tool };
        coded += usize::from(e["code"] == *code);
        println!(
            "R1 {what}: {} (named {code}), equal {}: {}",
            e["code"],
            old[i] == new[i],
            e["message"]
        );
    }
    let n = calls.len();
    let ok = equal == n && coded == n && same_files;
    println!(
        "R1: {equal} of {n} replies byte-equal to the base's, {coded} of {n} with the named code, files unchanged {same_files} (limit all): {}",
        verdict(ok)
    );
    assert!(ok);
}

#[test]
#[ignore = "ADR 1360 amendment 3: record of a set-up defect; t1b is the corrected check"]
fn t1_t3_on_and_off_give_the_bytes_back_with_one_line_and_one_revision_each() {
    bytes_back(false, false);
}

#[test]
#[ignore = "ADR 1360 amendment 4: record of a set-up defect; t1c is the corrected check"]
fn t1b_t3b_on_and_off_give_the_bytes_back_with_one_line_and_one_revision_each() {
    bytes_back(true, false);
}

#[test]
fn t1c_t3c_on_and_off_give_the_bytes_back_with_one_line_and_one_revision_each() {
    bytes_back(true, true);
}

#[test]
#[ignore = "ADR 1360 amendment 3: record of a set-up defect; t2b is the corrected check"]
fn t2_chains_come_back_and_an_edit_between_is_kept() {
    chains(false);
}

#[test]
fn t2b_chains_come_back_and_an_edit_between_is_kept() {
    chains(true);
}

#[test]
#[ignore = "ADR 1360 amendment 3: record of a set-up defect; t5b is the corrected check"]
fn t5_a_wrong_region_is_refused_with_the_valid_names() {
    wrong_regions(false);
}

#[test]
fn t5b_a_wrong_region_is_refused_with_the_valid_names() {
    wrong_regions(true);
}

#[test]
#[ignore = "ADR 1360 amendment 3: record of a set-up defect; e1b is the corrected check"]
fn e1_a_toggled_case_runs_with_the_bits_of_the_case_written_by_hand() {
    same_bits(false);
}

#[test]
fn e1b_a_toggled_case_runs_with_the_bits_of_the_case_written_by_hand() {
    same_bits(true);
}

/// The VC240 and VC250 of `all` about `feature`, and its region faults at `paths`.
fn about(all: &[Value], feature: &str, paths: &[Value]) -> Vec<Value> {
    all.iter()
        .filter(|d| match d["code"].as_str().unwrap_or_default() {
            "VC240" | "VC250" => {
                d["feature"] == feature || d["with"].as_array().is_some_and(|w| w.contains(&json!(feature)))
            }
            "VC200" | "VC220" => paths.contains(&d["path"]),
            _ => false,
        })
        .cloned()
        .collect()
}

/// T4b (ADR 1360 amendment 3): accepted calls against `validate_case` on the written file, refused calls against
/// `validate_case` on the case written by hand.
fn diagnostics(id: &str, b: &mut Bench, validate: fn(&mut Bench, &str) -> Vec<Value>) {
    let (c, h) = ("cases/a.toml", "cases/hand.toml");
    let cavity = "[mesh]\ngenerator = \"cavity_2d\"\nnx = 8\nny = 8\n\n[physics]\nnu = 0.01\n\n[boundaries.lid]\nvelocity = \"fixed\"\nvelocity_value = [1.0, 0.0, 0.0]\n\n[boundaries.walls]\nvelocity = \"fixed\"\n";
    let heated = format!("{cavity}\n[energy]\nenabled = true\n");
    let modal = format!("{}\n[analysis]\ntype = \"modal\"\n", solid());
    let count = |ds: &[Value], code: &str| ds.iter().filter(|d| d["code"] == code).count();
    let accepted = [
        (flow(), "mrf", json!({"regions": ["rotor"]})),
        (flow(), "energy", json!({})),
        // the box of the cavity is no surface of revolution: only the simulation set-up checks that
        (
            cavity.to_string(),
            "mrf",
            json!({"params": {"sources.m.angular_velocity": 1.0}}),
        ),
        (solid(), "buckling", json!({})),
        (solid(), "elastic_material", json!({"regions": ["blade"]})),
    ];
    let n = accepted.len();
    let (mut equal, mut open) = (0, 0);
    for (text, feature, args) in accepted {
        b.write(c, &text);
        let v = b.set(c, feature, true, &args);
        let regions = v["state"]["regions"].as_array().unwrap();
        let paths: Vec<Value> = regions.iter().map(|r| r["path"].clone()).collect();
        let want = about(&validate(b, c), feature, &paths);
        let got = v["diagnostics"].as_array().unwrap();
        equal += usize::from(*got == want);
        open += count(got, "VC240");
        println!(
            "{id} {feature}: {} diagnostics, {} by validate_case",
            got.len(),
            want.len()
        );
    }
    // the case, the feature, what the call would add
    let refused = [
        (solid(), "cyclic_modal", "\n[cyclic_modal]\n"),
        (heated, "adaptation", "\n[mesh.adapt]\n"),
        (modal, "nonlinear", "\n[nonlinear]\n"),
    ];
    let m = refused.len();
    let (mut named, mut requires, mut conflicts) = (0, 0, 0);
    for (text, feature, added) in refused {
        b.write(h, &(text.clone() + added));
        b.write(c, &text);
        let r = b.call(c, feature, true, &json!({}));
        let e = &r["structuredContent"]["error"];
        let got = about(e["data"]["diagnostics"].as_array().unwrap(), feature, &[]);
        let want = about(&validate(b, h), feature, &[]);
        named += usize::from(e["code"] == 1003 && !got.is_empty() && got == want && b.read(c) == text);
        requires += count(&got, "VC240");
        conflicts += count(&got, "VC250");
        println!(
            "{id} {feature} refused: {} diagnostics, {} by validate_case",
            got.len(),
            want.len()
        );
    }
    let ok = equal == n && open >= 1 && named == m && requires >= 1 && conflicts >= 1;
    println!(
        "{id}: accepted {equal} of {n} equal, VC240 {open} (limit all, at least 1); refused {named} of {m} equal, VC240 {requires}, VC250 {conflicts} (limit all, at least 1 each): {}",
        verdict(ok)
    );
    assert!(ok);
}

#[test]
#[ignore = "ADR 1360 amendment 4: record of a set-up defect; t4c is the corrected check"]
fn t4b_diagnostics_are_those_of_validate_case() {
    diagnostics("T4b", &mut Bench::new("t4b"), Bench::validate_pages);
}

#[test]
fn t4c_diagnostics_are_those_of_validate_case() {
    diagnostics("T4c", &mut Bench::new("t4c"), Bench::validate);
}
