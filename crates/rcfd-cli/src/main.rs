//! rcfd command line (F-081): validate / schema / run / check-mesh / convert /
//! post / serve / cases.
//!
//! Exit codes: 0 success, 1 runtime or I/O failure, 2 usage error, 3 invalid
//! case file, 4 mesh failed its quality check, 5 run finished without meeting
//! its convergence targets, 6 run diverged, 7 interrupted (stop file), 8 wall-clock limit
//! reached (see docs/run-control.md).

mod cmd_along;
mod cmd_derive;
mod cmd_duct_modes;
mod cmd_fwh;
mod cmd_gapc;
mod cmd_map;
mod cmd_project;
mod cmd_shape;
mod cmd_solid;
mod cmd_study;
mod cmd_w19c;
mod cmd_wiring;
mod convert_formats;
use rcfd_api::case::Case;
use rcfd_api::runctl::{self, RunOptions};
use rcfd_api::schema::case_schema;
use rcfd_api::service::{Service, ServiceConfig};
use rcfd_api::sim::Simulation;
use rcfd_io::cases::Registry;
use rcfd_io::datapack::{FileState, Manifest};
use rcfd_mesh::quality::check_mesh;
use rcfd_mesh::Mesh;
use rcfd_post::monitors::{html_report, MonitorStore};
use rcfd_workspace::layer_report;
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::sync::Mutex;

const OK: u8 = 0;
const FAIL: u8 = 1;
const USAGE_ERR: u8 = 2;
const INVALID: u8 = 3;
const BAD_MESH: u8 = 4;

const USAGE: &str = "rcfd - clean-room open source CFD

USAGE:
    rcfd <command> [options]

COMMANDS:
    validate <case>            check a case file (.toml or .json); prints diagnostics with line numbers
    schema [--out <file>] [--ui]
                               print (or write) the JSON schema of the case file; --ui adds the labels, help,
                               advanced flags and recommended ranges of ADR 0730
    run <case> [options]       run a case
        --out <dir>              output directory (default: output.directory of the case)
        --max-iterations <n>     override solver.max_iterations
        --quiet                  no per-iteration progress
        --check-only             validate the case, build the simulation and check the mesh; do not run
        --status-json            write the machine-readable status stream (JSON lines) to stdout;
                                 human text goes to stderr (format: docs/run-control.md)
        --status-file <file>     also write the status stream to a file
        --status-every <n>       iteration events every n steps (default 10; first 5 and last always)
        --continue-from <file>   restart from a checkpoint (steady or transient, laminar, k_epsilon or k_omega_sst)
        --interpolate-case <case> --interpolate-checkpoint <file> [--interpolate-mode conservative|nonconservative]
                                 initialise from a solution of another mesh (the source case and a checkpoint
                                 written for it); not combinable with --continue-from
        --checkpoint <file>      checkpoint written on interrupt, time limit and at the end
                                 (default: <out>/restart.rcfd)
        --checkpoint-every <n>   also write the checkpoint every n steps
        --stop-file <file>       stop cleanly (exit 7) when this file appears
        --pause-file <file>      hold between steps while this file exists (writes <file>.ack with the
                                 iteration while held; the stop file ends the hold)
        --case-dir <dir>         read the case from its text (TOML, or JSON when it starts with '{')
                                 and resolve its relative paths against <dir> (run snapshots)
        --store-dir <dir>        time-series field store directory when output.store_interval or
                                 output.store_time_interval is set (default: <out>/fields)
        --status-monitors        add the report values of each step (monitors) to the iteration events
        --max-elapsed <seconds>  stop cleanly (exit 8) after this wall-clock time
        --max-steps <n>          stop cleanly after n steps of this launch (state step_limit, exit 0; a continued
                                 run counts from its checkpoint); not with chain.sequence
        --threads <n>            worker threads (sets RAYON_NUM_THREADS; results do not depend on it)
        --precision double       only double precision is supported
        --journal <file>         run the case recorded in a service journal (journal.get) instead of a file;
                                 a case file it names must still have the recorded hash (exit 3 otherwise)
        --journal-ignore-hash    with --journal: run even when that case file changed since it was recorded
        --set <path=json>        override a setting (repeatable), e.g. --set solver.dt=0.05; exit 2 if malformed,
                                 3 if the path or value is invalid
        --print-settings         print the resolved settings as JSON and exit (no run)
        --restart-from <file>    start from the solution in a restart file (see `restart`); --source-case <case>
                                 names the case of a file that does not embed its mesh, --method the transfer method
        --no-chain               run the base case only, ignoring chain.sequence
    restart <case> --from <restart file> [--mesh <mesh>] [--source-case <case>] [--method m] [run options]
                               run a case starting from the solution in a restart file; on another mesh
                               (--mesh replaces the case mesh) the fields are transferred with --method
                               gradient (default) | nearest | inverse_distance | least_squares | conservative |
                               conservative_overlap
    check <case> [--json] [--set path=value]
                               validate, build, check the mesh and evaluate the setup rules; exit 0, 3 (invalid or
                               an error-level rule) or 4 (mesh); --json prints ok, exit_code, diagnostics, rules, mesh;
                               --facts prints the case facts and run-time plan, --refine 2 the Refine x2 edits (JSON);
                               --inputs [--case-dir <dir>] lists every file the case reads with its fnv64 hash and
                               size (exit 3 when one is missing), what a run on a site uploads
                               --motion [--poses <n>] moves a stretched mesh through its whole prescribed motion without
                               the flow, with each smoothing method, and prints what the worst cell has left (exit 4
                               when a cell would be pressed flat)
    study <case> [--out dir] [--parallel n] [--resume] [--max-new-points n] [--no-fields] [--list] [--json] [--set path=value]
                               parametric study from the `study` section: one run per design point, table.csv/table.json
    map <case> --axis path=v1,v2,... [--axis path=start:stop:count]... [--out dir] [--cold] [--stop-on-failure] [--no-retry] [--serpentine] [--max-steps n] [--warm-start flow|extended] [--json] [--set path=value]
                               operating map: chained runs over settings values (for example boundary values), each restarting
                               from the previous converged solution; map.csv/map.json; exit 5 if a point did not converge
    data list|verify|provenance [--manifest <file>] [--data <dir>] [--json]
                               public validation-data pack (F-125): datasets with licence, checksum
                               verification of local copies (offline), provenance report (markdown)
    workflow templates                list workflow templates and task kinds
    workflow show [--template <name> | --workflow <file>]
                               print a workflow document (JSON)
    workflow run <case> [--template <name> | --workflow <file>] [--task <id>] [--no-prerequisites]
                        [--max-steps <n>] [--json]
                               run the tasks of a workflow on a case (exit code of the failing task)
    check-mesh <mesh|case>     quality report for a .msh file, an OpenFOAM polyMesh directory or a case
                               or an Exodus II file (.exo/.e)
                               or a CalculiX deck (.inp)
                               or a CGNS file in HDF5 form (.cgns)
        --json                   machine-readable report
    partition <case|mesh> [--method bisection|inertial|sectors|graph] [--parts n] [--rule longest|cycle|x|y|z]
                        [--sector-kind circumferential|radial] [--origin x,y,z] [--axis x,y,z] [--reference x,y,z]
                        [--weights-box x0,y0,z0:x1,y1,z1:inside:outside] [--tolerance t] [--max-passes n]
                        [--smooth] [--reorder] [--out parts.vtu] [--json] [--parts-vector]
                               partition the mesh (settings of the `decomposition` section, overridable here);
                               reports cells per part, imbalance, edge cut, ghost cells (and bandwidths with
                               --reorder); --out writes the part id as the cell array `partition`
    sample <case> [--line x0,y0,z0:x1,y1,z1 [--points n]] [--plane o:e1:e2:ext1:ext2:n1:n2] [--fields a,b]
                        [--no-gradient] [--max-iterations n] [--out file-or-dir]
                               run the case (n = 0: initial field) and write a line or plane sample as CSV;
                               without --line/--plane the `postprocessing.samples` of the case are written
    inflate <case|mesh> --patch p --layers n (--first h | --y-plus y --u-tau u --nu nu | --uniform total |
                        --aspect a | --last-ratio r --first h) [--growth g] [--out inflated.vtu] [--json]
                               add prismatic layers on a boundary patch and report first/last height, thickness,
                               growth and the quality of the resulting mesh
    convert <in> <out>         convert a mesh: in = .msh, Plot3D grid (.x/.xyz/.p3d/.grd, --block n) or OpenFOAM dir;
                               in may also be an Exodus II file (.exo/.e);
                               in may also be a CalculiX deck (.inp);
                               or a CGNS file in HDF5 form (.cgns)
                               out = .vtu, an OpenFOAM dir, .stl (--patch a,b; --ascii), .dat (Tecplot ASCII) or .xmf
                               (XDMF + binary heavy data); an .stl input can only be re-encoded to .stl
    post <results-dir> [--format html|csv|json] [--out <file>]
                               re-create reports from <results-dir>/monitors.json written by `run`
    post <results-dir> --along <json or file> [--cuts n] [--against <results-dir>] [--case <case>]
        [--against-case <case>] [--format text|json|csv | --json] [--out <file>]
                               where along a duct the total pressure is lost: cuts across the smooth line through
                               the points [[x, y, z], ...], from <results-dir>/solution.vtu; the flow through each
                               cut, and the difference to another run. A run of a project knows its case; for
                               another folder give --case
    post derive <store dir> --kind iso|streamlines|slice|cut_surface --out <file.glb> [--field f] [--level v]
        [--colour-by f] [--rake x0,y0,z0,x1,y1,z1,n | --seeds <json>] [--direction forward|backward|both]
        [--max-steps n] [--max-length l] [--min-speed s] [--step-fraction f] [--axis x|y|z --at v [--keep below|above]]
        [--vectors] [--whole] [--edges] [--patch <patch>] [--snapshot i | --step s | --time t]
                               a derived picture of a stored field (runs/<id>/fields) as a GLB in metres, the file of the
                               project tool derive_picture (ADR 0738); prints its reply as JSON
                               also --kind edges: the sides of the faces, of one --patch when given; a slice takes
                               --whole (whole cells) and --edges (their sides)
    serve [--addr <host:port>] [--root <dir>] [--stdio] [--cosim <case>] [--ui] [--journal-dir <dir>]
        [--allow-unauthenticated-remote]
                               start the solver service (JSON-RPC 2.0, newline-delimited); it has no authentication,
                               so --addr must be a loopback address (default 127.0.0.1:7878; exit 2 otherwise) unless
                               --allow-unauthenticated-remote is given; use SSH to reach it from elsewhere;
                               --cosim hosts the co-simulation fluid participant of the case's [cosim] table
                               (protocol rcfd-cosim/1);
                               --ui adds settings.schema {ui: true}, help.glossary, help.errors and
                               mesh.preview (rcfd-ui/1);
                               --journal-dir keeps each session's journal in <dir>/<session>-<created>.journal.json
                               (inside --root when given), a file that `rcfd run` can run
    site list [--json]         the run sites of the user's sites file (ADR 0739; RCFD_SITES_FILE, else
                               %APPDATA%\\rcfd\\sites.toml or ~/.config/rcfd/sites.toml); nothing is started
    site check <name> [--confirm]
                               start the site's agent once (over ssh) and show its host key and engine;
                               --confirm records the user's yes in the sites file (exit 1: a run may not go there)
    call [--addr <host:port>] <method> [<json-params>]
                               call one method of a running service; prints the JSON result
                               (exit 1 and the JSON error on stderr if the call fails)
    reactor <case.json> [--out <file.csv>]
                               0D reactor (constant pressure/volume, PSR with blowout search, plug flow, equilibrium)
                               from a CHEMKIN-format mechanism (docs/case-schema.md, \"Reactor cases\")
    acoustics <surface.json> --observer x,y,z [--observer ...] [--times t0:t1:n] [--out <file.csv>]
                               Ffowcs Williams-Hawkings far field (formulation 1A, permeable data surface
                               of the rcfd-fwh-surface format); default times: the whole valid window
    fwh <series.json> --observer x,y,z [--observer ...] [--flow ux,uy,uz] [--times t0:t1:n] [--out <file.csv>]
        [--spectrum bands.csv|spectrum.json] [--narrowband <file.csv>] [--fmin hz] [--fmax hz] [--window hann|rect]
                               FW-H far field of an impermeable moving surface from a pressure time series on
                               surface faces (rcfd-surface-series format, docs/acoustics.md), uniform mean flow,
                               SPL/OASPL/dB(A) and 1/3-octave spectra
    duct-modes <series.json> [<series.json> ...] --duct <shape> --frequency <hz> [--k-max <k>] [--x-ref <x>]
        [--origin y,z] [--out <file.json>]
                               modal amplitudes of a hard-walled duct at one frequency from pressure time series
                               on duct sections (rcfd-surface-series, one file per section; <shape> is rect:a,b
                               or circ:r): one section gives the amplitudes, two or more the waves towards +x
                               and -x with their powers (rcfd-duct-modes format, docs/acoustics.md)
    solid <case.toml> [--out <dir>] [--check] [--json] [--max-memory <size>]
        [--checkpoint <file> [--checkpoint-every <n>]] [--continue-from <file>] [--stop-file <file>]
                               run a solid case file (docs/solid-case-file.md) as the library entry
                               run_solid_case_any does: its files into --out (default: the case file's folder) and
                               a summary on stdout, with each nonlinear increment's inertia and retry flag;
                               --check validates and builds without solving; --json prints the result as JSON;
                               --max-memory 12GB (or MB, GiB, MiB): the run does not start when it is estimated to
                               need more, and ends itself before it holds more, both with exit 9;
                               exit 3 for an invalid case, 1 for a failed run or file
                               a static case with contacts: --checkpoint saves the state of the solve every 120 s,
                               or every n iterations, and at its end; --continue-from goes on from such a file;
                               --stop-file ends any case when this file appears, with the state saved and no
                               result (exit 7)
    shape <file> --unit <length> [--within <l>] [--pull x,y,z] [--between a,b]... [--round <region>]... [--sections <n>]
        [--result <file.vtu>] [--spacing <l>] [--weld <l>] [--size <l>]
        [--json] [--out <file.json>]
                               the shape of a closed surface (.stl, .obj, .gltf, .glb, or the boundary patches of a
                               mesh or case), in total and for each region, with the place of each extreme: least
                               and greatest wall thickness, their ratio within a distance, draft and undercut
                               against a direction, the distance of two regions, least inner radius, area and volume;
                               axis, diameter and roundness of a round region by height; with --size, also ledges
                               and strips that are far narrower than a cell of that size; all lengths in the given
                               unit (docs/shape-report.md). A solid case gives its surface sets, moved by the
                               displacement of --result; exit 3 for a surface that is not closed
    cases [list] [--dir <cases-dir>]
                               list benchmark/validation cases
    help [glossary | errors]   print this help; glossary: the terms of docs/glossary.md as JSON; errors: every
                               error and exit code of the engine with what to do next, as JSON
    project init <dir> [--name <name>]  make a project folder: rcfd-project.json and the standard folders
    project trash <dir> (--run <id> | --results <id> [--parts fields,output] | --case <path> --base-hash <hash>)
        [--reason <text>]      move an ended run, its results or a case file to the project trash (.rcfd/trash/)
    project trash-list <dir>   list the project trash
    project restore <dir> <token> [--reason <text>]
                               move a trashed item back (refused when its path is taken)
    project empty-trash <dir> [--token <token>]... [--older-than-days <n>] [--reason <text>]
                               remove trashed items for good
    project hash <path>        the fnv64 hash of a mesh file or OpenFOAM mesh folder, as run.json mesh_hash (JSON)
    project build-mesh <dir> <name> (--family <family> [--param <key=value>]... | --verify) [--reason <text>]
                               build meshes/<name>.rcfdmesh by a family of build_mesh, or check it against its recipe;
                               family surface: a closed STL, OBJ or glTF file (--param file=, unit=, size= in m) (JSON)
    project migrate-case <dir> <case> [--name <name>] [--reason <text>]
                               a new case on a built mesh file from a case with a mesh generator, comments kept (JSON)
    project mesh-making <dir> <mesh> (--stage <stage> --state <state> [--surface <file.stl>] | --end <done|failed>) ...
                               for a script that makes a mesh: what it is doing, shown in the windows of that mesh (JSON)
    project window-open <dir> <window> [--scene <json|file>] [--place <place>] [--reason <text>]
                               open, bring back or reuse a named Studio window with one scene (JSON)
    project window-change <dir> <window> (--object <name> (--set <json|file> | --remove) | --camera <json|file> | --place <place>)
        [--reason <text>]      change one named part of a window's scene and nothing else (JSON)
    project window-close <dir> <window> [--reason <text>]
                               close a window, keeping its scene; refused while it is pinned (JSON)
    project window-list <dir>  the windows, open and closed, with scene, camera and pin (JSON)
    project window-pin <dir> <window> [--off] [--reason <text>]
                               pin an open window, so that no tool closes it, or take the pin off (JSON)
    project window-probe <dir> <window> <probe> (--set <json|file> | --remove) [--reason <text>]
                               put a named probe into a window's scene: {field, at: [x, y, z]} or
                               {field, patch, side | near}, with monitor and curve (JSON)
    project sample <dir> (<run> <field> (--points <json|file> | --line <json|file>) [--snapshot <n>] | --window <window>) [--history] [--max-points <n>] [--reason <text>]
                               the stored values of a field at places, along a line or of a window's probes, or its
                               means over sections (--line {from, to, n, mean: plane}) or a patch (--line {patch});
                               the project's windows show where it was read, with the reason (JSON)
    project run-state <dir> <run>
                               what a value of the run is worth so far: running, stopped early, its own rule met or
                               not, ran away; residual, drift, whether a finer mesh was run (JSON)
    project window-seek <dir> --to <json|file> [--window <window>] [--run <run>] [--by-hand] [--request <text>] [--reason <text>]
                               the windows' clock to a time, step, snapshot or event, or a window to a place (JSON)
    project window-play <dir> [--do <play|pause|live>] [--from <json|file>] [--to <json|file>] [--seconds <s> | --speed <n>] [--loop <on|off>] [--window <window>] [--run <run>] [--by-hand] [--request <text>] [--reason <text>]
                               replay the stored snapshots in all windows, pause, or follow the newest (JSON)
    project window-control <dir> <control> [--window <window>] (--take | --give | --request <text>) [--reason <text>]
                               camera, clock, selection or window: the person takes it or gives it back (all: all of
                               it), or it comes back to a client for a new request of the person (JSON)
    project window-answer <dir> <id> (--seen | --back) [--reason <text>]
                               the person's answer to an entry of window-list that a request gave a control back: read,
                               or the control is theirs again, as they had it (JSON)
    project window-follow <dir> (--on | --off) [--reason <text>]
                               whether the windows go to what is read at a place; on until the person switches it off (JSON)
    project budget <dir> [--run <time>] [--day <time>] [--off]
                               show the project's budget of computing time, for one run and for the last 24
                               hours, or set it in a terminal (90s, 30min, 1h, 2d); a client's run above it
                               waits for a release
    project requests <dir>     what waits for your release, each with its number
    project release <dir> <n>  let request n through, once, within a day; asks for the number again. It holds for
                               the tools of the project, not for a shell. A client with a shell or file tools can
                               edit .rcfd or imitate a terminal.
    project refuse <dir> <n>   say no to request n
    project estimate <dir> <case> [--set path=value]... [--threads <n>]
                               cells, steps, time and disk of a run, from an earlier run or a short trial (JSON)
    version [--json]           the version; --json: {name, version, git_rev, profile, target}

OPTIONS:
    -h, --help       print this help (also valid after a command)
    -V, --version    print the version

EXIT CODES:
    0 success   1 runtime/I-O failure   2 usage error   3 invalid case
    4 mesh quality check failed   5 not converged   6 diverged
    7 interrupted (stop file)   8 wall-clock limit reached
";

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    ExitCode::from(dispatch(&args))
}

fn usage_error(msg: &str) -> u8 {
    eprintln!("error: {msg}\n\nrun `rcfd --help` for usage");
    USAGE_ERR
}

fn opt<'a>(args: &'a [String], name: &str) -> Option<&'a str> {
    args.iter()
        .position(|a| a == name)
        .and_then(|i| args.get(i + 1))
        .map(String::as_str)
}

fn flag(args: &[String], name: &str) -> bool {
    args.iter().any(|a| a == name)
}

/// Positional arguments: everything that is not an option or an option value.
fn positionals<'a>(args: &'a [String], value_opts: &[&str]) -> Vec<&'a str> {
    let mut out = Vec::new();
    let mut skip = false;
    for a in args {
        if skip {
            skip = false;
        } else if value_opts.contains(&a.as_str()) {
            skip = true;
        } else if !a.starts_with("--") {
            out.push(a.as_str());
        }
    }
    out
}

fn dispatch(args: &[String]) -> u8 {
    let Some(cmd) = args.first().map(String::as_str) else {
        print!("{USAGE}");
        return OK;
    };
    let rest = &args[1..];
    // ADR 0730: `help glossary` and `help errors` print the engine's glossary and error catalogue
    if cmd == "help" && !flag(rest, "--help") && !flag(rest, "-h") {
        if let Some(code) = cmd_help(rest) {
            return code;
        }
    }
    if matches!(cmd, "-h" | "--help" | "help") || (flag(rest, "--help") || flag(rest, "-h")) {
        print!("{USAGE}");
        return OK;
    }
    // F-1294 (ADR 1358 D4, amendment 3): a flag that promises confinement is not dropped without a word
    if cmd == "serve" {
        if let Err(m) = rcfd_api::case::root_option(rest) {
            return usage_error(&m);
        }
    }
    match cmd {
        "--version" | "-V" => {
            println!("rcfd {}", env!("CARGO_PKG_VERSION"));
            OK
        }
        "version" => cmd_version(rest),
        "validate" => cmd_validate(rest),
        "schema" => cmd_schema(rest),
        "run" => cmd_run(rest),
        "restart" => cmd_w19c::cmd_restart(rest),
        "check" => cmd_w19c::cmd_check(rest),
        "study" => cmd_study::cmd_study(rest),
        "map" => cmd_map::cmd_map(rest),
        "check-mesh" => cmd_check_mesh(rest),
        "partition" => cmd_wiring::cmd_partition(rest),
        "sample" => cmd_wiring::cmd_sample(rest),
        "inflate" => cmd_wiring::cmd_inflate(rest),
        "convert" => cmd_convert(rest),
        "post" => cmd_post(rest),
        "serve" => cmd_serve(rest),
        "call" => cmd_call(rest),
        "cases" => cmd_cases(rest),
        "project" => cmd_project::cmd_project(rest),
        "workflow" => cmd_workflow(rest),
        "data" => cmd_data(rest),
        "reactor" => cmd_gapc::cmd_reactor(rest),
        "acoustics" => cmd_gapc::cmd_acoustics(rest),
        "fwh" => cmd_fwh::cmd_fwh(rest),
        "duct-modes" => cmd_duct_modes::cmd_duct_modes(rest),
        "solid" => cmd_solid::cmd_solid(rest),
        "shape" => cmd_shape::cmd_shape(rest),
        "site" => cmd_site(rest),
        other => usage_error(&format!("unknown command '{other}'")),
    }
}

/// `rcfd version [--json]` (ADR 0734 P1): the text of `rcfd --version`, or with `--json` the build as one JSON line:
/// `git_rev` is `RCFD_GIT_REV` of the build (null when it set none, as a `git archive` build), `profile` `release` or
/// `debug`, `target` `<arch>-<os>`.
fn cmd_version(args: &[String]) -> u8 {
    match args {
        [] => {
            println!("rcfd {}", env!("CARGO_PKG_VERSION"));
            OK
        }
        [j] if j == "--json" => {
            println!(
                "{}",
                serde_json::json!({
                    "name": "rcfd",
                    "version": env!("CARGO_PKG_VERSION"),
                    "git_rev": option_env!("RCFD_GIT_REV").filter(|r| !r.is_empty()),
                    "profile": if cfg!(debug_assertions) { "debug" } else { "release" },
                    "target": format!("{}-{}", std::env::consts::ARCH, std::env::consts::OS),
                })
            );
            OK
        }
        _ => usage_error("version takes only --json"),
    }
}

fn load_case(path: &str) -> Result<Case, u8> {
    match Case::load(path) {
        Ok(c) => Ok(c),
        Err(diags) => {
            for d in diags {
                eprintln!("{path}: {d}");
            }
            Err(INVALID)
        }
    }
}

/// `run --case-dir`: a case file of any name (a run snapshot), relative paths resolved against `dir`.
fn load_case_in(path: &str, dir: &Path) -> Result<Case, u8> {
    let text = std::fs::read_to_string(path).map_err(|e| {
        eprintln!("{path}: cannot read: {e}");
        INVALID
    })?;
    let parsed = if text.trim_start().starts_with('{') {
        Case::parse_json_with(&text, dir, None)
    } else {
        Case::parse_toml_with(&text, dir, None)
    };
    parsed.map_err(|diags| {
        for d in diags {
            eprintln!("{path}: {d}");
        }
        INVALID
    })
}

fn cmd_validate(args: &[String]) -> u8 {
    let pos = positionals(args, &[]);
    let [path] = pos[..] else {
        return usage_error("validate takes exactly one case file");
    };
    let case = match load_case(path) {
        Ok(c) => c,
        Err(code) => return code,
    };
    let mut diags = case.semantic_errors();
    if diags.is_empty() {
        if let Err(d) = Simulation::new(&case) {
            diags = d;
        }
    }
    if diags.is_empty() {
        let code = cmd_w19c::validate_rules(&case, path);
        if code == OK {
            println!("{path}: ok");
        }
        code
    } else {
        // diagnostics raised while building the simulation carry no line yet: locate them in the TOML text
        let text = path
            .ends_with(".toml")
            .then(|| std::fs::read_to_string(path).ok())
            .flatten();
        for mut d in diags {
            if d.line.is_none() {
                if let Some(t) = &text {
                    d.line = rcfd_api::case::locate_line(t, &d.path);
                }
            }
            eprintln!("{path}: {d}");
        }
        INVALID
    }
}

/// `help glossary` / `help errors` (ADR 0730 P3): the JSON of `help.glossary` / `help.errors`; None for any other
/// argument, which prints the usage as before.
fn cmd_help(args: &[String]) -> Option<u8> {
    let value = match args.first().map(String::as_str) {
        Some("glossary") => rcfd_api::ui::glossary_json(),
        Some("errors") => Ok(rcfd_api::errors::catalogue_json()),
        _ => return None,
    };
    Some(match value {
        Ok(v) => {
            println!("{}", serde_json::to_string_pretty(&v).unwrap_or_default());
            OK
        }
        Err(e) => {
            eprintln!("error: {e}");
            FAIL
        }
    })
}

fn cmd_schema(args: &[String]) -> u8 {
    // ADR 0730: --ui lays the UI metadata onto the export; without it the text is the one of every earlier version
    let schema = if flag(args, "--ui") {
        match rcfd_api::ui::case_schema_ui() {
            Ok(v) => v,
            Err(e) => {
                eprintln!("error: {e}");
                return FAIL;
            }
        }
    } else {
        case_schema().to_json_schema()
    };
    let text = serde_json::to_string_pretty(&schema).unwrap_or_default();
    match opt(args, "--out") {
        Some(p) => match std::fs::write(p, text + "\n") {
            Ok(()) => {
                println!("wrote {p}");
                OK
            }
            Err(e) => {
                eprintln!("error: {p}: {e}");
                FAIL
            }
        },
        None => {
            println!("{text}");
            OK
        }
    }
}

const RUN_VALUE_OPTS: &[&str] = &[
    "--out",
    "--max-iterations",
    "--status-file",
    "--status-every",
    "--continue-from",
    "--interpolate-case",
    "--interpolate-checkpoint",
    "--interpolate-mode",
    "--checkpoint",
    "--checkpoint-every",
    "--stop-file",
    "--pause-file",
    "--case-dir",
    "--store-dir",
    "--max-elapsed",
    "--max-steps",
    "--threads",
    "--precision",
    "--hostfile",
    "--journal",
    "--set",
    "--restart-from",
    "--source-case",
    "--method",
    "--mesh",
];

fn parse_opt<T: std::str::FromStr>(args: &[String], name: &str) -> Result<Option<T>, String> {
    match opt(args, name) {
        None => Ok(None),
        Some(v) => v
            .parse::<T>()
            .map(Some)
            .map_err(|_| format!("{name} needs a number, got '{v}'")),
    }
}

fn cmd_run(args: &[String]) -> u8 {
    let pos = positionals(args, RUN_VALUE_OPTS);
    let journal = opt(args, "--journal");
    if (journal.is_none() && pos.len() != 1) || (journal.is_some() && !pos.is_empty()) {
        return usage_error("run takes exactly one case file (or --journal <file> instead of a case)");
    }
    if opt(args, "--hostfile").is_some() {
        return usage_error("--hostfile: distributed runs are not supported (single-process shared-memory solver)");
    }
    if let Some(p) = opt(args, "--precision") {
        if p != "double" {
            return usage_error(&format!(
                "--precision {p}: only double precision is supported (use --precision double)"
            ));
        }
    }
    let (threads, max_elapsed, status_every, ckpt_every, max_iter) = match (
        parse_opt::<usize>(args, "--threads"),
        parse_opt::<f64>(args, "--max-elapsed"),
        parse_opt::<usize>(args, "--status-every"),
        parse_opt::<usize>(args, "--checkpoint-every"),
        parse_opt::<i64>(args, "--max-iterations"),
    ) {
        (Ok(a), Ok(b), Ok(c), Ok(d), Ok(e)) => (a, b, c, d, e),
        (Err(m), ..) | (_, Err(m), ..) | (_, _, Err(m), ..) | (_, _, _, Err(m), _) | (_, _, _, _, Err(m)) => {
            return usage_error(&m)
        }
    };
    if threads == Some(0) || max_elapsed.is_some_and(|m| m.is_nan() || m <= 0.0) {
        return usage_error("--threads and --max-elapsed must be positive");
    }
    // ADR 0200 S4: the drive's step cap (steps of this launch)
    let max_steps = match parse_opt::<usize>(args, "--max-steps") {
        Ok(Some(0)) => return usage_error("--max-steps must be at least 1"),
        Ok(m) => m,
        Err(m) => return usage_error(&m),
    };
    if let Some(n) = threads {
        // the global worker pool reads this on first use, which is after this point
        std::env::set_var("RAYON_NUM_THREADS", n.to_string());
    }
    let status_json = flag(args, "--status-json");
    let say = |s: &str| {
        if status_json {
            eprintln!("{s}");
        } else {
            println!("{s}");
        }
    };
    let (mut case, label) = if let Some(jp) = journal {
        let text = match std::fs::read_to_string(jp) {
            Ok(t) => t,
            Err(e) => {
                eprintln!("error: cannot read {jp}: {e}");
                return FAIL;
            }
        };
        let doc: serde_json::Value = match serde_json::from_str(&text) {
            Ok(d) => d,
            Err(e) => {
                eprintln!("error: {jp}: {e}");
                return INVALID;
            }
        };
        let base = Path::new(jp)
            .parent()
            .map_or_else(|| PathBuf::from("."), Path::to_path_buf);
        // ADR 0735 Q3 (a): a case file that changed since the service read it is refused, unless asked otherwise
        if !flag(args, "--journal-ignore-hash") {
            if let Err(m) = rcfd_api::session_journal::check_source(&doc, &base) {
                eprintln!("error: {jp}: {m}");
                return INVALID;
            }
        }
        match runctl::case_from_journal(&doc, &base, None) {
            Ok(c) => (c, jp.to_string()),
            Err(diags) => {
                for d in diags {
                    eprintln!("{jp}: {d}");
                }
                return INVALID;
            }
        }
    } else {
        let loaded = match opt(args, "--case-dir") {
            Some(dir) => load_case_in(pos[0], Path::new(dir)),
            None => load_case(pos[0]),
        };
        match loaded {
            Ok(c) => (c, pos[0].to_string()),
            Err(code) => return code,
        }
    };
    if let Some(n) = max_iter {
        if let Err(e) = case.set("solver.max_iterations", n.into()) {
            eprintln!("error: {e}");
            return INVALID;
        }
    }
    if let Err(code) = cmd_w19c::apply_overrides(&mut case, args, &label) {
        return code;
    }
    if flag(args, "--print-settings") {
        return cmd_w19c::print_settings(&case);
    }
    if flag(args, "--check-only") {
        let (code, ev) = runctl::check_only(&case);
        if status_json || flag(args, "--json") {
            println!("{ev}");
        }
        if let Some(ds) = ev["diagnostics"].as_array() {
            for d in ds {
                eprintln!(
                    "{label}: {}: {}",
                    d["path"].as_str().unwrap_or(""),
                    d["message"].as_str().unwrap_or("")
                );
            }
        }
        if !status_json && !flag(args, "--json") && !flag(args, "--quiet") {
            cmd_w19c::print_rule_lines(&label, &ev["rules"]);
        }
        say(&match code {
            runctl::exit::OK => format!("{label}: ok, {} cells", ev["cells"]),
            runctl::exit::BAD_MESH => format!("{label}: mesh failed its quality check"),
            _ => format!("{label}: invalid"),
        });
        return code;
    }
    if cmd_w19c::chain_requested(&case, args) {
        if max_steps.is_some() {
            return usage_error(
                "--max-steps caps a single run; a case with chain.sequence runs its stages (use --no-chain)",
            );
        }
        return cmd_w19c::run_chain_cli(&case, args, &label);
    }
    let sim = match Simulation::new(&case) {
        Ok(s) => s,
        Err(diags) => {
            for d in diags {
                eprintln!("{label}: {d}");
            }
            return INVALID;
        }
    };
    let q = rcfd_api::dynmesh::check_case_mesh(&case, &sim.geom.mesh);
    if !q.is_ok() {
        for e in &q.errors {
            eprintln!("{label}: mesh error: {e}");
        }
        return BAD_MESH;
    }
    let rule_warnings = match cmd_w19c::rules_gate(&case, &q, &label) {
        Ok(w) => w,
        Err(code) => return code,
    };
    let mut sim = sim;
    let quiet = flag(args, "--quiet");
    let out_dir = opt(args, "--out")
        .map(PathBuf::from)
        .or_else(|| {
            case.get("output.directory")
                .ok()
                .and_then(|v| v.as_str().map(PathBuf::from))
        })
        .unwrap_or_else(|| PathBuf::from("results"));
    let interp_case = opt(args, "--interpolate-case");
    let interp_ck = opt(args, "--interpolate-checkpoint");
    if interp_case.is_some() != interp_ck.is_some() {
        return usage_error("--interpolate-case and --interpolate-checkpoint go together");
    }
    if let (Some(sc), Some(ck)) = (interp_case, interp_ck) {
        if opt(args, "--continue-from").is_some() {
            return usage_error("--interpolate-* cannot be combined with --continue-from");
        }
        let mode_name = opt(args, "--interpolate-mode").unwrap_or("nonconservative");
        let Some(mode) = rcfd_post::interpolate::InterpMode::parse(mode_name) else {
            return usage_error("--interpolate-mode takes conservative or nonconservative");
        };
        let src = match load_case(sc) {
            Ok(c) => c,
            Err(code) => return code,
        };
        match sim.interpolate_from(&src, Path::new(ck), mode) {
            Ok(r) => eprintln!("interpolated initial solution from {sc}: {r}"),
            Err(e) => {
                eprintln!("error: --interpolate-from {sc}: {e}");
                return FAIL;
            }
        }
    }
    let cont = opt(args, "--continue-from");
    if rcfd_api::restart::requested(&case) && (cont.is_some() || interp_case.is_some()) {
        return usage_error("restart.from / --restart-from cannot be combined with --continue-from or --interpolate-*");
    }
    if cont.is_none() && interp_case.is_none() {
        match rcfd_api::restart::apply_case(&mut sim, &case) {
            Ok(Some(r)) => eprintln!("restarted: {r}"),
            Ok(None) => {}
            Err(e) => {
                eprintln!("error: {e}");
                return FAIL;
            }
        }
    }
    if let Some(c) = cont {
        if let Err(e) = sim.load_restart(Path::new(c)) {
            eprintln!("error: --continue-from {c}: {e}");
            return FAIL;
        }
    }
    // ADR 0156 D7, ADR 0172 D2: the dynamic set-up rules (SV301 at the settled step, SV302) of the one shared list, after the
    // restart is applied (so a continued run estimates its restarted state); like the static rules' warnings: stderr and a
    // `warning` status event after `start`
    let mut rule_warnings = rule_warnings;
    let dynamic = rcfd_api::rules::dynamic_setup_diagnostics(&sim);
    for d in &dynamic {
        eprintln!("{label}: {d}");
    }
    if let (Some(all), serde_json::Value::Array(w)) =
        (rule_warnings.as_array_mut(), rcfd_api::rules::warnings_json(&dynamic))
    {
        all.extend(w);
    }
    let mut status_file = match opt(args, "--status-file") {
        Some(f) => match std::fs::File::create(f) {
            Ok(h) => Some(h),
            Err(e) => {
                eprintln!("error: cannot create {f}: {e}");
                return FAIL;
            }
        },
        None => None,
    };
    let mut info = serde_json::json!({
        "driver": "cli", "case": label, "continue_from": cont,
        "threads": threads.or_else(|| std::thread::available_parallelism().ok().map(|n| n.get())),
        "precision": "double", "warnings": rule_warnings,
    });
    if let Some(n) = max_steps {
        // only when given, so the start event of every other run is unchanged
        info["max_steps"] = n.into();
    }
    let opts = RunOptions {
        max_steps,
        max_elapsed,
        stop_file: opt(args, "--stop-file").map(PathBuf::from),
        status_every: status_every.unwrap_or(0),
        checkpoint: Some(
            opt(args, "--checkpoint")
                .map(PathBuf::from)
                .unwrap_or_else(|| out_dir.join("restart.rcfd")),
        ),
        checkpoint_every: ckpt_every.unwrap_or(0),
        out_dir: Some(out_dir.clone()),
        info,
        store_dir: opt(args, "--store-dir").map(PathBuf::from),
        status_monitors: flag(args, "--status-monitors"),
    };
    say(&format!(
        "{} cells, algorithm {}",
        sim.geom.n_cells(),
        case.get("solver.algorithm")
            .ok()
            .and_then(|v| v.as_str().map(String::from))
            .unwrap_or_default()
    ));
    let sim = Mutex::new(sim);
    let pause_file = opt(args, "--pause-file").map(PathBuf::from);
    // opt-in pause (ADR 0123): `drive` polls this between steps without holding the lock
    let hold = || {
        if let Some(p) = pause_file.as_ref().filter(|p| p.exists()) {
            let mut ack = p.clone().into_os_string();
            ack.push(".ack");
            let it = sim.lock().unwrap_or_else(|e| e.into_inner()).iteration();
            let _ = std::fs::write(&ack, it.to_string());
            while p.exists() && !opts.stop_file.as_ref().is_some_and(|s| s.exists()) {
                std::thread::sleep(std::time::Duration::from_millis(20));
            }
            let _ = std::fs::remove_file(&ack);
        }
        false
    };
    let outcome = runctl::drive(&sim, &opts, &hold, &mut |ev| {
        if status_json {
            println!("{ev}");
        }
        if let Some(f) = status_file.as_mut() {
            use std::io::Write;
            let _ = writeln!(f, "{ev}");
        }
        match ev["event"].as_str() {
            Some("iteration") if !quiet && !status_json => println!(
                "{:>6}  t={:<10.4e} res_u {:.3e}  res_p {:.3e}  continuity {:.2e}{}",
                ev["index"],
                ev["time"].as_f64().unwrap_or(0.0),
                ev["res_u"].as_f64().unwrap_or(f64::NAN),
                ev["res_p"].as_f64().unwrap_or(f64::NAN),
                ev["continuity"].as_f64().unwrap_or(f64::NAN),
                // ADR 0156 D4: only with solver.corrector_control = "adaptive"
                ev.get("correctors")
                    .map_or(String::new(), |n| format!("  correctors {n}"))
            ),
            Some("checkpoint") => eprintln!("checkpoint written to {}", ev["path"].as_str().unwrap_or("")),
            Some("warning") => eprintln!("warning: {}", ev["message"].as_str().unwrap_or("")),
            _ => {}
        }
    });
    let sim = sim.into_inner().unwrap_or_else(|e| e.into_inner());
    if let Err(e) = runctl::write_results(&sim, &out_dir) {
        eprintln!("error: writing results to {}: {e}", out_dir.display());
        return FAIL;
    }
    say(&format!("results written to {}", out_dir.display()));
    match outcome.exit_code {
        runctl::exit::OK => say(&format!(
            "finished after {} iterations/steps ({}: {})",
            outcome.iterations, outcome.state, outcome.reason
        )),
        runctl::exit::NOT_CONVERGED => eprintln!(
            "warning: stopped after {} iterations without meeting the tolerances",
            outcome.iterations
        ),
        _ => eprintln!("{}: {} (exit {})", outcome.state, outcome.reason, outcome.exit_code),
    }
    // F-1315, ADR 1387: the last line of a run whose residuals have grown
    if let Some(g) = sim.residual_growth().filter(|_| outcome.state != "diverged") {
        eprintln!("warning: {}", g.message(true));
    }
    // F-1652, ADR 1733: the last line of a run whose last values are outside every sensible range
    if let Some(r) = sim.value_out_of_range().filter(|_| outcome.state != "diverged") {
        eprintln!("warning: {}", r.message());
    }
    // F-1340, ADR 1415: and of a run whose turbulence quantities ran away
    if let Some(r) = sim.turbulence_runaway().filter(|_| outcome.state != "diverged") {
        eprintln!("warning: {}", r.message());
    }
    // F-1623, ADR 1704 and F-1644, ADR 1725, F-1646, ADR 1727: and of a run that is not right in time
    let not_right = (outcome.state != "diverged").then(|| sim.time_notices());
    for l in not_right.into_iter().flatten() {
        eprintln!("warning: {}", l.message);
    }
    // F-1350, ADR 1426: and of a run that has not settled, with one outlet pressure behind its rotor
    if let Some(f) = sim.rotor_outlet().filter(|_| outcome.state != "diverged") {
        eprintln!("warning: {}", f.message());
    }
    outcome.exit_code
}

/// An Exodus II input of `check-mesh` and `convert` (F-1127, ADR 0958 D4): the extension `exo` or `e` (any case), or the
/// netCDF magic `CDF` on a file that no later branch of [`read_mesh`] takes by its name (Plot3D, `toml`, `json`). Every
/// such file was refused by `read_mesh` before.
fn is_exodus_input(p: &Path, path: &str) -> bool {
    use std::io::Read;
    let ext = p
        .extension()
        .map(|e| e.to_string_lossy().to_string())
        .unwrap_or_default();
    if ext.eq_ignore_ascii_case("exo") || ext.eq_ignore_ascii_case("e") {
        return true;
    }
    if convert_formats::is_plot3d(path) || ext == "toml" || ext == "json" {
        return false;
    }
    let mut head = [0u8; 3];
    std::fs::File::open(p).and_then(|mut f| f.read_exact(&mut head)).is_ok() && &head == b"CDF"
}

/// F-1137 (ADR 0962 D1, D4): a CalculiX deck is a file with the extension `.inp` (any letter case) whose first byte that
/// is not ASCII whitespace is `*`; an `.inp` file that is not one keeps the refusal below.
fn is_calculix_deck(p: &Path) -> bool {
    use std::io::Read;
    if !rcfd_io::calculix::claims(p) {
        return false;
    }
    let Ok(f) = std::fs::File::open(p) else {
        return false;
    };
    let first = std::io::BufReader::new(f)
        .bytes()
        .map_while(Result::ok)
        .find(|b| !b.is_ascii_whitespace());
    first == Some(b'*')
}

fn read_mesh(path: &str, args: &[String]) -> Result<Mesh, String> {
    let p = Path::new(path);
    if p.is_dir() {
        let dir = if p.join("polyMesh").is_dir() {
            p.join("polyMesh")
        } else {
            p.to_path_buf()
        };
        rcfd_io::openfoam::read_dir(dir).map_err(|e| e.to_string())
    } else if is_exodus_input(p, path) {
        let (mesh, rep) = rcfd_io::exodus::read_file_with_report(p).map_err(|e| e.to_string())?;
        for n in rep.notes {
            eprintln!("note: {n}");
        }
        Ok(mesh)
    } else if is_calculix_deck(p) {
        let (mesh, rep) = rcfd_io::calculix::read_file_with_report(p).map_err(|e| e.to_string())?;
        for n in rep.notes {
            eprintln!("note: {n}");
        }
        Ok(mesh)
    } else if rcfd_io::cgns::claims_file(p) {
        // F-1232 (ADR 1242 D3): a `.cgns` file with the HDF5 signature
        rcfd_io::cgns::read_file(p).map_err(|e| e.to_string())
    } else if p.extension().is_some_and(|e| e == "msh" || e == "cas") {
        let (mesh, notes) = rcfd_io::read_msh_with_notes(p).map_err(|e| e.to_string())?;
        for n in notes {
            eprintln!("note: {n}");
        }
        Ok(mesh)
    } else if p.extension().is_some_and(|e| e == rcfd_io::native_mesh::EXTENSION) {
        // what `build-mesh` writes (F-1788, ADR 1844 D5)
        let m = rcfd_io::native_mesh::read_file(p).map_err(|e| e.to_string())?.mesh;
        m.ok_or_else(|| format!("{path}: the file has no finite-volume mesh"))
    } else if convert_formats::is_plot3d(path) {
        convert_formats::read_plot3d_mesh(path, args)
    } else if p.extension().is_some_and(|e| e == "toml" || e == "json") {
        let case = Case::load(p).map_err(|d| d.iter().map(ToString::to_string).collect::<Vec<_>>().join("; "))?;
        rcfd_api::sim::build_mesh(&case).map_err(|d| d.iter().map(ToString::to_string).collect::<Vec<_>>().join("; "))
    } else {
        Err(format!(
            "cannot tell the mesh format of '{path}' (expected .msh/.cas, .exo/.e, .inp CalculiX deck, .toml/.json case, or an OpenFOAM directory)"
        ))
    }
}

fn cmd_check_mesh(args: &[String]) -> u8 {
    let pos = positionals(args, &[]);
    let [path] = pos[..] else {
        return usage_error("check-mesh takes exactly one mesh or case");
    };
    let mesh = match read_mesh(path, args) {
        Ok(m) => m,
        Err(e) => {
            eprintln!("error: {e}");
            return FAIL;
        }
    };
    // a case that `read_mesh` could build a mesh of loads again; its error may name a key (ADR 1405 D10)
    let is_case = Path::new(path).extension().is_some_and(|e| e == "toml" || e == "json");
    let q = match Case::load(path) {
        Ok(case) if is_case => rcfd_api::dynmesh::check_case_mesh(&case, &mesh),
        _ => check_mesh(&mesh),
    };
    // the height asked of the layers, from the mesh file (ADR 1902 D3)
    let wanted = || match Case::load(path) {
        Ok(case) if is_case => layer_report::wanted_of_case(&case),
        _ => layer_report::wanted_of_file(Path::new(path), 1.0),
    };
    if flag(args, "--json") {
        let text = match layer_report::layers(&mesh, wanted) {
            // without layers the text is what it was, in the order of the report
            None => serde_json::to_string_pretty(&q),
            Some(l) => serde_json::to_value(&q).and_then(|mut v| {
                v["layers"] = l;
                serde_json::to_string_pretty(&v)
            }),
        };
        println!("{}", text.unwrap_or_default());
    } else {
        println!(
            "cells {}  faces {} ({} internal)  patches {}",
            q.n_cells, q.n_faces, q.n_internal_faces, q.n_patches
        );
        println!(
            "volume {:.6e} (min {:.3e}, max {:.3e})",
            q.total_volume, q.min_volume, q.max_volume
        );
        println!(
            "non-orthogonality max {:.1} deg, mean {:.1} deg",
            q.max_non_orthogonality, q.mean_non_orthogonality
        );
        println!(
            "skewness max {:.3}  aspect ratio max {:.2}  volume ratio max {:.2}",
            q.max_skewness, q.max_aspect_ratio, q.max_volume_ratio
        );
        let ms = &q.measures;
        println!(
            "warp max {:.2} deg  face angle {:.1} to {:.1} deg  edge-length ratio max {:.2}",
            ms.max_warp, ms.min_face_angle, ms.max_face_angle, ms.max_edge_length_ratio
        );
        println!(
            "ortho-skew max {:.3}  inverse orthogonal quality max {:.3}  size change max {:.2}",
            ms.max_ortho_skew, ms.max_inverse_orthogonal, ms.max_size_change
        );
        for l in layer_report::lines(&mesh, wanted) {
            println!("{l}");
        }
        for w in &q.warnings {
            println!("warning: {w}");
        }
        for w in &q.poor_warnings {
            println!("poor mesh: {w}");
        }
        for e in &q.errors {
            println!("error: {e}");
        }
        println!("{}", if q.is_ok() { "mesh ok" } else { "mesh FAILED" });
    }
    if q.is_ok() {
        OK
    } else {
        BAD_MESH
    }
}

fn cmd_convert(args: &[String]) -> u8 {
    let pos = positionals(args, &["--patch", "--block"]);
    let [input, output] = pos[..] else {
        return usage_error("convert takes <in> <out>");
    };
    if let Some(r) = convert_formats::try_convert(input, output, args, &|p| read_mesh(p, args)) {
        return match r {
            Ok(msg) => {
                println!("{msg}");
                OK
            }
            Err(e) => {
                eprintln!("error: {e}");
                FAIL
            }
        };
    }
    let mesh = match read_mesh(input, args) {
        Ok(m) => m,
        Err(e) => {
            eprintln!("error: {e}");
            return FAIL;
        }
    };
    let out = Path::new(output);
    let res = if out.extension().is_some_and(|e| e == "vtu") {
        rcfd_io::vtk::write_vtu(out, &mesh, &[]).map_err(|e| e.to_string())
    } else if out.extension().is_none() {
        rcfd_io::openfoam::write_dir(&mesh, out.join("polyMesh")).map_err(|e| e.to_string())
    } else {
        Err(format!(
            "unsupported output '{output}' (use .vtu or an OpenFOAM case directory without extension)"
        ))
    };
    match res {
        Ok(()) => {
            println!("converted {} cells: {input} -> {output}", mesh.n_cells());
            OK
        }
        Err(e) => {
            eprintln!("error: {e}");
            FAIL
        }
    }
}

fn cmd_post(args: &[String]) -> u8 {
    if args.first().map(String::as_str) == Some("derive") {
        return cmd_derive::cmd_derive(&args[1..]);
    }
    if flag(args, "--along") {
        return cmd_along::cmd_along(args);
    }
    let pos = positionals(args, &["--format", "--out"]);
    let [dir] = pos[..] else {
        return usage_error("post takes exactly one results directory");
    };
    let file = Path::new(dir).join("monitors.json");
    let store = match std::fs::read_to_string(&file)
        .map_err(|e| e.to_string())
        .and_then(|t| serde_json::from_str(&t).map_err(|e| e.to_string()))
        .and_then(|v| MonitorStore::from_json(&v).map_err(|e| e.to_string()))
    {
        Ok(s) => s,
        Err(e) => {
            eprintln!("error: {}: {e}", file.display());
            return FAIL;
        }
    };
    let (default_name, body) = match opt(args, "--format").unwrap_or("html") {
        "html" => ("report.html", html_report(dir, &[], &store, &[])),
        "csv" => ("monitors.csv", store.to_csv()),
        "json" => ("monitors.json", store.to_json().to_string()),
        other => return usage_error(&format!("unknown format '{other}' (html, csv, json)")),
    };
    match opt(args, "--out") {
        Some(p) => match std::fs::write(p, body) {
            Ok(()) => {
                println!("wrote {p}");
                OK
            }
            Err(e) => {
                eprintln!("error: {p}: {e}");
                FAIL
            }
        },
        None => {
            let _ = default_name;
            print!("{body}");
            OK
        }
    }
}

fn cmd_serve(args: &[String]) -> u8 {
    let cfg = ServiceConfig {
        root: opt(args, "--root").map(PathBuf::from),
        ..Default::default()
    };
    let svc = Service::new(cfg);
    // ADR 0730 P4: the UI metadata and the help methods only with --ui
    if flag(args, "--ui") {
        svc.enable_ui();
    }
    // ADR 0735 P2: one journal file per session, only with the flag
    if let Some(dir) = opt(args, "--journal-dir") {
        match svc.enable_journal_files(dir) {
            Ok(d) => eprintln!("session journals: {}", d.display()),
            Err(e) => {
                eprintln!("error: --journal-dir {dir}: {}", e.message);
                return FAIL;
            }
        }
    }
    // F-444, ADR 0380 D2: the co-simulation fluid participant of a case, built before the service listens
    if let Some(path) = opt(args, "--cosim") {
        let hosted = rcfd_api::case::Case::load(path).and_then(|case| rcfd_api::cosim_case::host(&svc, &case));
        match hosted {
            Ok(name) => eprintln!(
                "co-simulation: hosting the fluid participant '{name}' of {path} (protocol {})",
                rcfd_api::cosim_service::COSIM_PROTOCOL
            ),
            Err(diags) => {
                for e in diags {
                    eprintln!("error: {path}: {e}");
                }
                return FAIL;
            }
        }
    }
    if flag(args, "--stdio") {
        let r = svc.serve_stream_cancellable(std::io::stdin(), std::io::stdout());
        svc.shutdown();
        return if r.is_ok() { OK } else { FAIL };
    }
    let addr = opt(args, "--addr").unwrap_or("127.0.0.1:7878");
    // ADR 0739 Q9: the service has no authentication, so a non-loopback address needs an explicit flag
    if !flag(args, "--allow-unauthenticated-remote") {
        if let Some(bad) = non_loopback(addr) {
            eprintln!(
                "error: --addr {addr}: {bad} is not a loopback address; the service has no authentication, so \
                 rcfd serve listens on loopback only (127.0.0.1 or ::1). To reach it from another machine, use \
                 SSH (for example ssh -L 7878:127.0.0.1:7878 <host>); to listen \
                 unauthenticated on a network anyway, add --allow-unauthenticated-remote"
            );
            return USAGE_ERR;
        }
    }
    match svc.serve_tcp(addr) {
        Ok(server) => {
            println!("rcfd service listening on {}", server.addr);
            server.wait();
            OK
        }
        Err(e) => {
            eprintln!("error: cannot listen on {addr}: {e}");
            FAIL
        }
    }
}

/// `rcfd site list | check <name> [--confirm]` (ADR 0739 P3): the run sites of the user's sites file, through the site
/// layer of rcfd-runner (the agent itself is `rcfd-runner site --stdio`).
fn cmd_site(args: &[String]) -> u8 {
    if flag(args, "--stdio") {
        return usage_error("the site agent is `rcfd-runner site --stdio --work <dir>`");
    }
    match rcfd_runner::site::cmd::run(args) {
        Ok(c) => c,
        Err(e) => {
            eprintln!("error: {e}");
            FAIL
        }
    }
}

/// The first address `addr` resolves to that is not loopback (ADR 0739 Q9), or `None` when every address it resolves to
/// is loopback. An address that does not resolve is left to `serve_tcp`, which reports it as before.
fn non_loopback(addr: &str) -> Option<std::net::IpAddr> {
    use std::net::ToSocketAddrs;
    let addrs = addr.to_socket_addrs().ok()?;
    addrs.map(|a| a.ip()).find(|ip| !ip.is_loopback())
}

fn cmd_cases(args: &[String]) -> u8 {
    let dir = opt(args, "--dir")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("cases"));
    match Registry::load(&dir) {
        Ok(reg) => {
            // data provenance of each case from the validation-data manifest next to cases/
            let man = Manifest::load(&dir.join("..").join("validation-data").join("manifest.json")).ok();
            for c in reg.list() {
                println!("{:<16} {}  [{}]", c.id, c.title, c.roadmap.join(", "));
                for d in man
                    .iter()
                    .flat_map(|m| &m.datasets)
                    .filter(|d| d.case.as_deref() == Some(c.id.as_str()))
                {
                    println!("{:<16}   data: {} ({})", "", d.id, d.licence.spdx);
                }
            }
            OK
        }
        Err(e) => {
            eprintln!("error: {e}");
            USAGE_ERR
        }
    }
}

fn cmd_call(args: &[String]) -> u8 {
    let pos = positionals(args, &["--addr"]);
    let (method, params) = match pos[..] {
        [m] => (m, "{}"),
        [m, p] => (m, p),
        _ => return usage_error("call takes <method> [<json-params>]"),
    };
    let params: serde_json::Value = match serde_json::from_str(params) {
        Ok(v) => v,
        Err(e) => return usage_error(&format!("params are not valid JSON: {e}")),
    };
    let addr = opt(args, "--addr").unwrap_or("127.0.0.1:7878");
    let Ok(sock) = addr.parse() else {
        return usage_error(&format!("bad address '{addr}'"));
    };
    let mut client = match rcfd_api::service::Client::connect(sock) {
        Ok(c) => c,
        Err(e) => {
            eprintln!("error: cannot connect to {addr}: {e}");
            return FAIL;
        }
    };
    match client.call(method, params) {
        Ok(v) => {
            println!("{v}");
            OK
        }
        Err(e) => {
            eprintln!(
                "{}",
                serde_json::json!({"code": e.code, "message": e.message, "data": e.data})
            );
            FAIL
        }
    }
}

const WF_VALUE_OPTS: &[&str] = &["--template", "--workflow", "--task", "--max-steps"];

fn cmd_workflow(args: &[String]) -> u8 {
    use rcfd_api::workflow::{Workflow, KINDS, TEMPLATES};
    let Some(sub) = args.first().map(String::as_str) else {
        return usage_error("workflow needs a subcommand: templates, show or run");
    };
    let rest = &args[1..];
    let load = |rest: &[String]| -> Result<Workflow, String> {
        if let Some(f) = opt(rest, "--workflow") {
            let text = std::fs::read_to_string(f).map_err(|e| format!("cannot read {f}: {e}"))?;
            let doc: serde_json::Value = serde_json::from_str(&text).map_err(|e| format!("{f}: {e}"))?;
            Workflow::from_json(&doc).map_err(|e| format!("{f}: {e}"))
        } else {
            let t = opt(rest, "--template").unwrap_or("mesh_to_results");
            Workflow::template(t).ok_or_else(|| format!("unknown template '{t}'"))
        }
    };
    match sub {
        "templates" => {
            for (n, d) in TEMPLATES {
                println!("{n:<18} {d}");
            }
            println!("\ntask kinds:");
            for (n, d) in KINDS {
                println!("  {n:<12} {d}");
            }
            OK
        }
        "show" => match load(rest) {
            Ok(w) => {
                println!("{}", serde_json::to_string_pretty(&w.to_json()).unwrap_or_default());
                OK
            }
            Err(e) => usage_error(&e),
        },
        "run" => {
            let pos = positionals(rest, WF_VALUE_OPTS);
            let [path] = pos[..] else {
                return usage_error("workflow run takes exactly one case file");
            };
            let w = match load(rest) {
                Ok(w) => w,
                Err(e) => return usage_error(&e),
            };
            let abs = std::fs::canonicalize(path).unwrap_or_else(|_| PathBuf::from(path));
            let svc = Service::new(ServiceConfig::default());
            let fail = |e: rcfd_api::service::RpcError| {
                eprintln!("error: {}", e.message);
                if let Some(d) = &e.data {
                    eprintln!("{d}");
                }
                if e.code == rcfd_api::service::code::VALIDATION {
                    INVALID
                } else {
                    FAIL
                }
            };
            let sid = match svc.call(
                "session.create",
                &serde_json::json!({"path": abs.display().to_string()}),
            ) {
                Ok(v) => v["session"].as_str().unwrap_or_default().to_string(),
                Err(e) => return fail(e),
            };
            if let Err(e) = svc.call(
                "workflow.create",
                &serde_json::json!({"session": sid, "workflow": w.to_json()}),
            ) {
                return fail(e);
            }
            let mut params = serde_json::json!({
                "session": sid,
                "with_prerequisites": !flag(rest, "--no-prerequisites"),
            });
            if let Some(t) = opt(rest, "--task") {
                params["task"] = t.into();
            }
            match parse_opt::<u64>(rest, "--max-steps") {
                Ok(Some(n)) => params["max_steps"] = n.into(),
                Ok(None) => {}
                Err(m) => return usage_error(&m),
            }
            let r = match svc.call("workflow.run", &params) {
                Ok(r) => r,
                Err(e) => return fail(e),
            };
            if flag(rest, "--json") {
                println!("{}", serde_json::to_string_pretty(&r).unwrap_or_default());
            } else {
                cmd_w19c::eprint_point_rules(path, &r["rules"], "tasks");
                for t in r["ran"].as_array().into_iter().flatten() {
                    println!(
                        "{:<16} {:<7} {}",
                        t["id"].as_str().unwrap_or(""),
                        if t["ok"] == true { "done" } else { "FAILED" },
                        t["message"].as_str().unwrap_or("")
                    );
                }
            }
            if r["ok"] == true {
                return OK;
            }
            // exit code of the task that failed
            let bad = r["ran"].as_array().and_then(|a| a.iter().find(|t| t["ok"] == false));
            let kind = bad
                .and_then(|t| w.task(t["id"].as_str().unwrap_or("")))
                .map_or("", |t| t.kind.as_str());
            match kind {
                "check_mesh" => BAD_MESH,
                "validate" => INVALID,
                "solve" => bad
                    .and_then(|t| t["result"]["outcome"]["exit_code"].as_u64())
                    // a solve that stopped at the step cap without finishing is "not converged"
                    .map_or(FAIL, |c| if c == 0 { runctl::exit::NOT_CONVERGED } else { c as u8 }),
                _ => FAIL,
            }
        }
        other => usage_error(&format!("unknown workflow subcommand '{other}'")),
    }
}

fn cmd_data(args: &[String]) -> u8 {
    let Some(sub) = args.first().map(String::as_str) else {
        return usage_error("data needs a subcommand: list, verify or provenance");
    };
    let rest = &args[1..];
    let root = PathBuf::from(".");
    let manifest = opt(rest, "--manifest")
        .map(PathBuf::from)
        .unwrap_or_else(|| root.join("validation-data").join("manifest.json"));
    let data_dir = opt(rest, "--data").map(PathBuf::from).unwrap_or_else(|| {
        manifest
            .parent()
            .map_or(PathBuf::from("."), Path::to_path_buf)
            .join("data")
    });
    let man = match Manifest::load(&manifest) {
        Ok(m) => m,
        Err(e) => {
            eprintln!("error: {e}");
            return FAIL;
        }
    };
    let problems = man.validate(&root);
    if !problems.is_empty() {
        for p in &problems {
            eprintln!("manifest: {p}");
        }
        return INVALID;
    }
    match sub {
        "list" => {
            for d in &man.datasets {
                println!("{:<32} {:<11} {:<36} {}", d.id, d.status, d.licence.spdx, d.title);
            }
            OK
        }
        "provenance" => {
            print!("{}", man.provenance_markdown());
            OK
        }
        "verify" => {
            let mut bad = 0;
            let mut missing = 0;
            for (id, name, st) in man.verify(&root, &data_dir) {
                match st {
                    FileState::Ok => println!("[{id}] ok {name}"),
                    FileState::Missing => {
                        missing += 1;
                        println!("[{id}] not fetched {name}");
                    }
                    FileState::Mismatch(got) => {
                        bad += 1;
                        println!("[{id}] CHECKSUM MISMATCH {name} (actual {got})");
                    }
                }
            }
            // in-repo tables must always be present and correct; fetched files only if present
            if bad > 0 {
                eprintln!("{bad} file(s) differ from the manifest");
                return FAIL;
            }
            if missing > 0 {
                eprintln!("{missing} file(s) not fetched yet (python validation-data/fetch.py fetch)");
            }
            OK
        }
        other => usage_error(&format!("unknown data subcommand '{other}'")),
    }
}
