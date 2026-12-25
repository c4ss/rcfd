//! Sandboxed user functions (F-122): WebAssembly modules that supply a momentum source, a velocity
//! profile, a kinematic viscosity or a monitor integrand.
//!
//! ABI version 1 (docs/udf-abi.md). A module must export `rcfd_abi_version() -> i32` returning
//! [`ABI_VERSION`], and may export any of
//!
//! * `momentum_source(x, y, z, t, ux, uy, uz: f64, comp: i32) -> f64`: acceleration component
//!   `comp` (0, 1, 2) in m/s^2 at a cell centre
//! * `velocity_profile(x, y, z, t: f64, comp: i32) -> f64`: velocity component in m/s at a boundary
//!   face centre
//! * `kinematic_viscosity(x, y, z, t, temperature, speed: f64) -> f64`: m^2/s at a face centre
//! * `monitor(x, y, z, volume, ux, uy, uz, p, temperature: f64) -> f64`: integrand per cell; the
//!   monitor is the sum of `value * volume`
//!
//! Hook catalogue v2 (F-239, ADR 0088), also ABI version 1 (optional, additive exports):
//!
//! * `temperature_profile(x, y, z, t) -> K` and `wall_heat_flux(x, y, z, t) -> W/m^2` (into the domain) at a
//!   boundary face centre
//! * `thermal_conductivity(x, y, z, t, temperature) -> W/(m K)` at a face centre; it must be positive
//! * `energy_source(x, y, z, t, temperature) -> W/m^3` and `scalar_source(x, y, z, t, value) -> value/s` at a cell
//!   centre
//! * `initial_value(x, y, z, comp: i32) -> f64` at a cell centre: velocity (`comp` 0, 1, 2), kinematic pressure
//!   (3), temperature (4)
//! * `execute_at_end` with the `monitor` signature, evaluated once when the run ends
//!
//! Isolation: the module may not import anything, so it has no way to reach the file system, the
//! network, the clock or the host memory (ABI 1 offers no host functions and no WASI). Each call
//! is limited by fuel (instructions), linear memory is capped, and results must be finite.

use crate::case::{Case, Diagnostic};
use rcfd_core::vec3::{self, Vec3};
use rcfd_fv::{FvGeometry, PeriodicPair};
use std::collections::BTreeMap;
use wasmi::{
    CompilationMode, Config, Engine, Linker, Module, OperatorCost, Store, StoreLimits, StoreLimitsBuilder, TypedFunc,
};

/// The ABI version this build speaks.
pub const ABI_VERSION: i32 = 1;
/// Largest accepted module (bytes).
pub const MAX_MODULE_BYTES: usize = 4 << 20;
/// Cap on the linear memory of an instance (bytes).
pub const MAX_MEMORY_BYTES: usize = 16 << 20;
/// Default instruction budget of one call.
pub const DEFAULT_FUEL: u64 = 1_000_000;

type MomentumFn = TypedFunc<(f64, f64, f64, f64, f64, f64, f64, i32), f64>;
type ProfileFn = TypedFunc<(f64, f64, f64, f64, i32), f64>;
type ViscosityFn = TypedFunc<(f64, f64, f64, f64, f64, f64), f64>;
type MonitorFn = TypedFunc<(f64, f64, f64, f64, f64, f64, f64, f64, f64), f64>;
type Fn4 = TypedFunc<(f64, f64, f64, f64), f64>;
type Fn5 = TypedFunc<(f64, f64, f64, f64, f64), f64>;
type InitFn = TypedFunc<(f64, f64, f64, i32), f64>;

/// An instantiated user-function module.
pub struct Udf {
    name: String,
    store: Store<StoreLimits>,
    fuel_cap: u64,
    momentum: Option<MomentumFn>,
    profile: Option<ProfileFn>,
    viscosity: Option<ViscosityFn>,
    monitor: Option<MonitorFn>,
    temperature_profile: Option<Fn4>,
    wall_heat_flux: Option<Fn4>,
    conductivity: Option<Fn5>,
    energy_source: Option<Fn5>,
    scalar_source: Option<Fn5>,
    initial_value: Option<InitFn>,
    at_end: Option<MonitorFn>,
    /// Instructions used by the most expensive call so far.
    pub max_fuel_per_call: u64,
}

fn finite(name: &str, what: &str, v: f64) -> Result<f64, String> {
    if v.is_finite() {
        Ok(v)
    } else {
        Err(format!("user function '{name}': {what} returned a non-finite value"))
    }
}

/// The largest number of parameters or of results of a function type of `wasm`, a module that has passed validation with the
/// proposals of `Udf::load` (so a type is 0x60 and two vectors of one-byte value types). `None` if it does not read so.
fn largest_arity(wasm: &[u8]) -> Option<usize> {
    fn leb(b: &mut &[u8]) -> Option<usize> {
        let mut v = 0u64;
        for shift in (0..35).step_by(7) {
            let (&x, rest) = b.split_first()?;
            *b = rest;
            v |= u64::from(x & 0x7f) << shift;
            if x < 0x80 {
                return usize::try_from(v).ok();
            }
        }
        None
    }
    let mut b = wasm.get(8..)?;
    while let Some((&id, rest)) = b.split_first() {
        b = rest;
        let len = leb(&mut b)?;
        let mut section = b.get(..len)?;
        b = b.get(len..)?;
        if id != 1 {
            continue;
        }
        let mut largest = 0;
        for _ in 0..leb(&mut section)? {
            section = section.strip_prefix(&[0x60])?;
            for _ in 0..2 {
                let n = leb(&mut section)?;
                section = section.get(n..)?;
                largest = largest.max(n);
            }
        }
        return Some(largest);
    }
    Some(0)
}

/// The fuel of an operator (ADR 1536 D4). wasmi 2 charges the operators of the module, 1 each, and nothing for a block entered,
/// a return or the values a branch moves, which wasmi 1 charged. The operators that cause those carry them here, at the most
/// wasmi 1 charged for them, so that no loop runs longer on the same fuel than before.
fn operator_cost(largest_arity: usize) -> OperatorCost {
    // at most 1000 parameters or results in a valid module, so at most 130
    let moved = u8::try_from(largest_arity / 8).unwrap_or(u8::MAX - 5);
    OperatorCost {
        loop_: 1,
        br: 4 + moved,
        br_if: 4 + moved,
        if_: 4 + moved,
        call: 4 + moved,
        call_indirect: 4 + moved,
        br_table: 5 + moved,
        ..OperatorCost::default()
    }
}

impl Udf {
    /// Compile, validate and instantiate a module.
    pub fn load(name: &str, bytes: &[u8], fuel_per_call: u64) -> Result<Udf, String> {
        let err = |m: String| format!("user function '{name}': {m}");
        if bytes.len() > MAX_MODULE_BYTES {
            return Err(err(format!("module is larger than {MAX_MODULE_BYTES} bytes")));
        }
        if fuel_per_call == 0 {
            return Err(err("fuel_per_call must be positive".into()));
        }
        // ADR 0782 (F-856) D2: the proposals that wasmi 0.31 did not accept stay off, so the set of accepted modules is the
        // one of ABI 1 before. D3: the whole module is translated at load, so no call pays for translation. ADR 1536 D2: the
        // proposals that wasmi 2 has off by default are named too; 64-bit memories and SIMD are not compiled in.
        let mut config = Config::default();
        config
            .consume_fuel(true)
            .compilation_mode(CompilationMode::Eager)
            .wasm_multi_memory(false)
            .wasm_tail_call(false)
            .wasm_extended_const(false)
            .wasm_custom_page_sizes(false)
            .wasm_wide_arithmetic(false);
        // Validated before it is translated (ADR 1536 D3): the translator of wasmi 2.0.6 panics in a build with debug
        // assertions on an operator behind the end of a function. The arity is read from the validated bytes only.
        let invalid = |e: String| err(format!("not a valid WebAssembly module: {e}"));
        Module::validate(&Engine::new(&config), bytes).map_err(|e| invalid(e.to_string()))?;
        let arity = largest_arity(bytes).ok_or_else(|| invalid("unreadable type section".into()))?;
        config.operator_cost(operator_cost(arity));
        let engine = Engine::new(&config);
        let module = Module::new(&engine, bytes).map_err(|e| invalid(e.to_string()))?;
        if let Some(i) = module.imports().next() {
            return Err(err(format!(
                "imports '{}.{}', but ABI {ABI_VERSION} allows no imports (no file system, network or host access)",
                i.module(),
                i.name()
            )));
        }
        let limits = StoreLimitsBuilder::new()
            .memory_size(MAX_MEMORY_BYTES)
            .instances(1)
            .memories(1)
            .tables(1)
            .table_elements(10_000)
            .trap_on_grow_failure(true)
            .build();
        let mut store = Store::new(&engine, limits);
        store.limiter(|l| l);
        let mut u = Udf {
            name: name.to_string(),
            store,
            fuel_cap: fuel_per_call,
            momentum: None,
            profile: None,
            viscosity: None,
            monitor: None,
            temperature_profile: None,
            wall_heat_flux: None,
            conductivity: None,
            energy_source: None,
            scalar_source: None,
            initial_value: None,
            at_end: None,
            max_fuel_per_call: 0,
        };
        u.refuel();
        let linker: Linker<StoreLimits> = Linker::new(&engine);
        let instance = linker
            .instantiate_and_start(&mut u.store, &module)
            .map_err(|e| err(format!("cannot instantiate: {e}")))?;
        let version = instance
            .get_typed_func::<(), i32>(&u.store, "rcfd_abi_version")
            .map_err(|e| err(format!("must export rcfd_abi_version() -> i32: {e}")))?
            .call(&mut u.store, ())
            .map_err(|e| err(format!("rcfd_abi_version failed: {e}")))?;
        if version != ABI_VERSION {
            return Err(err(format!(
                "ABI version {version} is not supported (this build speaks version {ABI_VERSION})"
            )));
        }
        macro_rules! export {
            ($field:ident, $name:expr) => {
                if instance.get_export(&u.store, $name).is_some() {
                    u.$field = Some(
                        instance
                            .get_typed_func::<_, f64>(&u.store, $name)
                            .map_err(|e| err(format!("export '{}' has the wrong signature: {e}", $name)))?,
                    );
                }
            };
        }
        export!(momentum, "momentum_source");
        export!(profile, "velocity_profile");
        export!(viscosity, "kinematic_viscosity");
        export!(monitor, "monitor");
        export!(temperature_profile, "temperature_profile");
        export!(wall_heat_flux, "wall_heat_flux");
        export!(conductivity, "thermal_conductivity");
        export!(energy_source, "energy_source");
        export!(scalar_source, "scalar_source");
        export!(initial_value, "initial_value");
        export!(at_end, "execute_at_end");
        Ok(u)
    }

    /// Name given in the case file.
    pub fn name(&self) -> &str {
        &self.name
    }

    /// Exported entry points, by ABI name.
    pub fn exports(&self) -> Vec<&'static str> {
        [
            (self.momentum.is_some(), "momentum_source"),
            (self.profile.is_some(), "velocity_profile"),
            (self.viscosity.is_some(), "kinematic_viscosity"),
            (self.monitor.is_some(), "monitor"),
            (self.temperature_profile.is_some(), "temperature_profile"),
            (self.wall_heat_flux.is_some(), "wall_heat_flux"),
            (self.conductivity.is_some(), "thermal_conductivity"),
            (self.energy_source.is_some(), "energy_source"),
            (self.scalar_source.is_some(), "scalar_source"),
            (self.initial_value.is_some(), "initial_value"),
            (self.at_end.is_some(), "execute_at_end"),
        ]
        .into_iter()
        .filter_map(|(on, n)| on.then_some(n))
        .collect()
    }

    /// One call of a single-result export: fuel renewed, cost recorded, result finite.
    fn call1<P: wasmi::WasmParams>(
        &mut self,
        f: Option<TypedFunc<P, f64>>,
        what: &str,
        args: P,
    ) -> Result<f64, String> {
        let f = f.ok_or_else(|| format!("'{}' has no {what}", self.name))?;
        self.refuel();
        let v = f
            .call(&mut self.store, args)
            .map_err(|e| format!("user function '{}': {what} failed: {e}", self.name))?;
        self.account();
        finite(&self.name, what, v)
    }

    /// Boundary temperature (K) at a face centre.
    pub fn temperature_profile(&mut self, x: Vec3, t: f64) -> Result<f64, String> {
        self.call1(self.temperature_profile, "temperature_profile", (x[0], x[1], x[2], t))
    }

    /// Wall heat flux into the domain (W/m^2) at a face centre.
    pub fn wall_heat_flux(&mut self, x: Vec3, t: f64) -> Result<f64, String> {
        self.call1(self.wall_heat_flux, "wall_heat_flux", (x[0], x[1], x[2], t))
    }

    /// Thermal conductivity (W/(m K)) at a face centre; it must be positive.
    pub fn thermal_conductivity(&mut self, x: Vec3, t: f64, temperature: f64) -> Result<f64, String> {
        let args = (x[0], x[1], x[2], t, temperature);
        let v = self.call1(self.conductivity, "thermal_conductivity", args)?;
        if v <= 0.0 {
            return Err(format!(
                "user function '{}': thermal_conductivity returned {v}, which is not positive",
                self.name
            ));
        }
        Ok(v)
    }

    /// Volumetric heat source (W/m^3) at a cell centre.
    pub fn energy_source(&mut self, x: Vec3, t: f64, temperature: f64) -> Result<f64, String> {
        let args = (x[0], x[1], x[2], t, temperature);
        self.call1(self.energy_source, "energy_source", args)
    }

    /// Source of a passive scalar (value per second) at a cell centre.
    pub fn scalar_source(&mut self, x: Vec3, t: f64, value: f64) -> Result<f64, String> {
        self.call1(self.scalar_source, "scalar_source", (x[0], x[1], x[2], t, value))
    }

    /// Initial value of field component `comp` (0..2 velocity, 3 kinematic pressure, 4 temperature) at a cell centre.
    pub fn initial_value(&mut self, x: Vec3, comp: i32) -> Result<f64, String> {
        self.call1(self.initial_value, "initial_value", (x[0], x[1], x[2], comp))
    }

    /// End-of-run integrand of one cell (the `monitor` signature).
    pub fn execute_at_end(&mut self, x: Vec3, volume: f64, u: Vec3, p: f64, temperature: f64) -> Result<f64, String> {
        let args = (x[0], x[1], x[2], volume, u[0], u[1], u[2], p, temperature);
        self.call1(self.at_end, "execute_at_end", args)
    }

    /// The remaining fuel is the budget of one call again (ADR 0782 D4).
    fn refuel(&mut self) {
        let _ = self.store.set_fuel(self.fuel_cap);
    }

    /// Records the fuel used since the last `refuel`.
    fn account(&mut self) {
        let used = self
            .fuel_cap
            .saturating_sub(self.store.get_fuel().unwrap_or(self.fuel_cap));
        self.max_fuel_per_call = self.max_fuel_per_call.max(used);
    }

    /// Acceleration (m/s^2) at a cell centre.
    pub fn momentum_source(&mut self, x: Vec3, t: f64, u: Vec3) -> Result<Vec3, String> {
        let f = self
            .momentum
            .ok_or_else(|| format!("'{}' has no momentum_source", self.name))?;
        self.refuel();
        let mut out = [0.0; 3];
        for (k, o) in out.iter_mut().enumerate() {
            let v = f
                .call(&mut self.store, (x[0], x[1], x[2], t, u[0], u[1], u[2], k as i32))
                .map_err(|e| format!("user function '{}': momentum_source failed: {e}", self.name))?;
            *o = finite(&self.name, "momentum_source", v)?;
        }
        self.account();
        Ok(out)
    }

    /// Velocity (m/s) at a boundary face centre.
    pub fn velocity_profile(&mut self, x: Vec3, t: f64) -> Result<Vec3, String> {
        let f = self
            .profile
            .ok_or_else(|| format!("'{}' has no velocity_profile", self.name))?;
        self.refuel();
        let mut out = [0.0; 3];
        for (k, o) in out.iter_mut().enumerate() {
            let v = f
                .call(&mut self.store, (x[0], x[1], x[2], t, k as i32))
                .map_err(|e| format!("user function '{}': velocity_profile failed: {e}", self.name))?;
            *o = finite(&self.name, "velocity_profile", v)?;
        }
        self.account();
        Ok(out)
    }

    /// Kinematic viscosity (m^2/s) at a face centre; it must be positive.
    pub fn kinematic_viscosity(&mut self, x: Vec3, t: f64, temperature: f64, speed: f64) -> Result<f64, String> {
        let f = self
            .viscosity
            .ok_or_else(|| format!("'{}' has no kinematic_viscosity", self.name))?;
        self.refuel();
        let v = f
            .call(&mut self.store, (x[0], x[1], x[2], t, temperature, speed))
            .map_err(|e| format!("user function '{}': kinematic_viscosity failed: {e}", self.name))?;
        self.account();
        let v = finite(&self.name, "kinematic_viscosity", v)?;
        if v <= 0.0 {
            return Err(format!(
                "user function '{}': kinematic_viscosity returned {v}, which is not positive",
                self.name
            ));
        }
        Ok(v)
    }

    /// Monitor integrand of one cell.
    pub fn monitor(&mut self, x: Vec3, volume: f64, u: Vec3, p: f64, temperature: f64) -> Result<f64, String> {
        let f = self.monitor.ok_or_else(|| format!("'{}' has no monitor", self.name))?;
        self.refuel();
        let v = f
            .call(
                &mut self.store,
                (x[0], x[1], x[2], volume, u[0], u[1], u[2], p, temperature),
            )
            .map_err(|e| format!("user function '{}': monitor failed: {e}", self.name))?;
        self.account();
        finite(&self.name, "monitor", v)
    }
}

/// The kinematic viscosity of every face from the module's `kinematic_viscosity` export (F-122), as the steady engine uses it:
/// at the face centre with the face-interpolated temperature and speed `w a_o + (1 - w) a_n` on an internal face and the owner's
/// own values on a boundary face; `temp` the cell temperatures (0 without the energy equation), `u` the cell velocities.
///
/// With `pairs` (`turbulence.periodic_seam.diffusivity = "pair"`, F-302, ADR 0227 D1) both faces of every periodic pair take
/// one value, the internal-face formula across the seam: the module at the centre of face `f` (the face of the lower index) with
/// `w T_P + (1 - w) T_Q` and `w |u_P| + (1 - w) |u_Q|`; the module is called once per pair. The first error stops the loop.
pub fn face_viscosity(
    udf: &mut Udf,
    geom: &FvGeometry,
    u: &[Vec3],
    temp: Option<&[f64]>,
    pairs: Option<&[PeriodicPair]>,
) -> Result<Vec<f64>, String> {
    let g = geom;
    let fc = g.mesh.face_centres();
    let own = g.mesh.owner();
    // ADR 0227 D1: the pair of every seam face, and whether it is the face f of the pair
    let seam: Option<Vec<Option<(usize, bool)>>> = pairs.map(|ps| {
        let mut s = vec![None; g.mesh.n_faces()];
        for (k, p) in ps.iter().enumerate() {
            s[p.f] = Some((k, true));
            s[p.g] = Some((k, false));
        }
        s
    });
    let mut nu = Vec::with_capacity(g.mesh.n_faces());
    for f in 0..g.mesh.n_faces() {
        if let (Some(s), Some(ps)) = (&seam, pairs) {
            match s[f] {
                // f < g: the value of face f is already there
                Some((k, false)) => {
                    nu.push(nu[ps[k].f]);
                    continue;
                }
                Some((k, true)) => {
                    let p = ps[k];
                    let (a, b) = (own[p.f], own[p.g]);
                    let blend = |x: f64, y: f64| p.w * x + (1.0 - p.w) * y;
                    let speed = blend(vec3::norm(u[a]), vec3::norm(u[b]));
                    let temperature = temp.map_or(0.0, |t| blend(t[a], t[b]));
                    nu.push(udf.kinematic_viscosity(fc[p.f], 0.0, temperature, speed)?);
                    continue;
                }
                None => {}
            }
        }
        let (o, w) = (own[f], if f < g.n_internal { g.weights[f] } else { 1.0 });
        let n = if f < g.n_internal { g.mesh.neighbour()[f] } else { o };
        let blend = |a: f64, b: f64| w * a + (1.0 - w) * b;
        let speed = blend(vec3::norm(u[o]), vec3::norm(u[n]));
        let temperature = temp.map_or(0.0, |t| blend(t[o], t[n]));
        nu.push(udf.kinematic_viscosity(fc[f], 0.0, temperature, speed)?);
    }
    Ok(nu)
}

/// Modules of a case: `udf.<name>` entries loaded and instantiated, plus one diagnostic per entry
/// that cannot be used (missing or unreadable file, outside the sandbox, rejected module, a
/// requested role without the matching export, more than one provider of a role).
pub fn load_case_udfs(case: &Case) -> (BTreeMap<String, Udf>, Vec<Diagnostic>) {
    let mut out = BTreeMap::new();
    let mut diags = Vec::new();
    let get_s = |p: &str| {
        case.tree
            .get(p)
            .ok()
            .and_then(|v| v.as_str().map(String::from))
            .unwrap_or_default()
    };
    let get_b = |p: &str| case.tree.get(p).ok().and_then(|v| v.as_bool()).unwrap_or(false);
    let (mut momentum, mut viscosity) = (Vec::new(), Vec::new());
    let (mut conductivity, mut energy, mut init) = (Vec::new(), Vec::new(), Vec::new());
    for n in case.tree.names("udf").unwrap_or_default() {
        let p = |f: &str| format!("udf.{n}.{f}");
        let bad = |path: String, message: String| Diagnostic {
            path,
            line: None,
            message,
        };
        if n.is_empty() || !n.chars().all(|c| c.is_ascii_alphanumeric() || c == '_') {
            diags.push(bad(
                format!("udf.{n}"),
                "a user-function name uses letters, digits and underscores".into(),
            ));
            continue;
        }
        let file = get_s(&p("file"));
        if file.is_empty() {
            diags.push(bad(p("file"), "a user function needs a .wasm file".into()));
            continue;
        }
        let path = case.base_dir.join(&file);
        if let Some(root) = &case.sandbox {
            match crate::case::sandbox_contains(root, &case.base_dir, &file) {
                Ok(true) => {}
                Ok(false) => {
                    diags.push(bad(p("file"), format!("module '{file}' is outside the sandbox")));
                    continue;
                }
                Err(e) => {
                    diags.push(bad(p("file"), e));
                    continue;
                }
            }
        }
        let bytes = match std::fs::read(&path) {
            Ok(b) => b,
            Err(e) => {
                diags.push(bad(p("file"), format!("cannot read {}: {e}", path.display())));
                continue;
            }
        };
        let fuel = case
            .tree
            .get(&p("fuel_per_call"))
            .ok()
            .and_then(|v| v.as_i64())
            .unwrap_or(DEFAULT_FUEL as i64)
            .max(0) as u64;
        let u = match Udf::load(&n, &bytes, fuel) {
            Ok(u) => u,
            Err(e) => {
                diags.push(bad(p("file"), e));
                continue;
            }
        };
        for (flag, export, list) in [
            ("momentum_source", "momentum_source", &mut momentum),
            ("viscosity", "kinematic_viscosity", &mut viscosity),
            ("conductivity", "thermal_conductivity", &mut conductivity),
            ("energy_source", "energy_source", &mut energy),
            ("initialise", "initial_value", &mut init),
        ] {
            if get_b(&p(flag)) {
                if !u.exports().contains(&export) {
                    diags.push(bad(p(flag), format!("the module has no '{export}' export")));
                } else {
                    list.push(n.clone());
                }
            }
        }
        for (flag, export) in [("monitor", "monitor"), ("at_end", "execute_at_end")] {
            if get_b(&p(flag)) && !u.exports().contains(&export) {
                diags.push(bad(p(flag), format!("the module has no '{export}' export")));
            }
        }
        out.insert(n, u);
    }
    for (what, list) in [
        ("momentum_source", &momentum),
        ("viscosity", &viscosity),
        ("conductivity", &conductivity),
        ("energy_source", &energy),
        ("initialise", &init),
    ] {
        if list.len() > 1 {
            diags.push(Diagnostic {
                path: format!("udf.{}.{what}", list[1]),
                line: None,
                message: format!("only one user function can provide {what} (already {})", list[0]),
            });
        }
    }
    // references by name: (setting path, condition path (empty: none), condition value, export)
    let mut refs: Vec<(String, String, &str, &str)> = Vec::new();
    for n in case.tree.names("boundaries").unwrap_or_default() {
        let b = format!("boundaries.{n}");
        refs.push((
            format!("{b}.velocity_udf"),
            format!("{b}.velocity"),
            "fixed",
            "velocity_profile",
        ));
        refs.push((
            format!("{b}.temperature_udf"),
            format!("{b}.temperature"),
            "fixed",
            "temperature_profile",
        ));
        refs.push((
            format!("{b}.heat_flux_udf"),
            format!("{b}.temperature"),
            "heat_flux",
            "wall_heat_flux",
        ));
    }
    for n in case.tree.names("scalars").unwrap_or_default() {
        refs.push((format!("scalars.{n}.source_udf"), String::new(), "", "scalar_source"));
    }
    for (path, np, nv, export) in refs {
        let u = get_s(&path);
        if u.is_empty() {
            continue;
        }
        let message = if !np.is_empty() && get_s(&np) != nv {
            format!("{path} needs {np} = \"{nv}\"")
        } else if let Some(m) = out.get(&u) {
            if m.exports().contains(&export) {
                continue;
            }
            format!("user function '{u}' has no '{export}' export")
        } else if !diags.iter().any(|d| d.path.starts_with(&format!("udf.{u}"))) {
            format!("no user function '{u}' (define udf.{u} with a file)")
        } else {
            continue;
        };
        diags.push(Diagnostic {
            path,
            line: None,
            message,
        });
    }
    (out, diags)
}
