//! ADR 1536: the limits of a user-function module after the change of the interpreter from wasmi 1.1.0 to wasmi 2.0.6, beside
//! those of `udf_limits_adr0782.rs`: every WebAssembly proposal outside the accepted set is refused, the accepted ones give
//! the value of the standard, tables, start functions and recursion are held as before, results keep their bits, and no loop
//! costs less fuel than under 1.1.0. Public interface alone; the same file was run with wasmi 1.1.0 first, as the control.

use rcfd_api::udf::{Udf, ABI_VERSION, DEFAULT_FUEL};

const NOT_VALID: &str = "not a valid WebAssembly module";
const VISC: &str = "(func (export \"kinematic_viscosity\") (param f64 f64 f64 f64 f64 f64) (result f64)";

fn wasm(items: &str) -> Vec<u8> {
    let abi = format!("(func (export \"rcfd_abi_version\") (result i32) i32.const {ABI_VERSION})");
    wat::parse_str(format!("(module {items} {abi})")).unwrap_or_else(|e| panic!("{items}: {e}"))
}

fn load(items: &str, fuel: u64) -> Udf {
    Udf::load("w", &wasm(items), fuel).unwrap_or_else(|e| panic!("{items}: {e}"))
}

/// `kinematic_viscosity` with `n` as its fifth argument (the temperature).
fn call(u: &mut Udf, n: f64) -> Result<f64, String> {
    u.kinematic_viscosity([0.0; 3], 0.0, n, 1.0)
}

fn refused(what: &str, bytes: &[u8]) {
    let e = Udf::load("w", bytes, 10_000)
        .err()
        .unwrap_or_else(|| panic!("{what}: loaded"));
    assert!(e.contains(NOT_VALID), "{what}: {e}");
}

/// S1: one module for each proposal that is not in the accepted set.
#[test]
fn s1_every_proposal_outside_the_accepted_set_is_refused() {
    for (what, items) in [
        ("several memories", "(memory 1) (memory 1)"),
        ("64-bit memory", "(memory i64 1)"),
        ("64-bit table", "(table i64 1 funcref)"),
        (
            "tail call",
            "(func $f (result i32) i32.const 1) (func (result i32) return_call $f)",
        ),
        (
            "indirect tail call",
            "(table 1 funcref) (func (result i32) (return_call_indirect (result i32) (i32.const 0)))",
        ),
        (
            "extended constant",
            "(global i32 (i32.add (i32.const 1) (i32.const 2)))",
        ),
        ("custom page size", "(memory 1 (pagesize 1))"),
        (
            "wide arithmetic",
            "(func (result i64 i64) (i64.add128 (i64.const 1) (i64.const 2) (i64.const 3) (i64.const 4)))",
        ),
        (
            "wide multiplication",
            "(func (result i64 i64) (i64.mul_wide_u (i64.const 1) (i64.const 2)))",
        ),
        ("SIMD", "(func (drop (v128.const i64x2 0 0)))"),
        ("a SIMD parameter", "(func (param v128))"),
        (
            "relaxed SIMD",
            "(func (param i32) (drop (i8x16.relaxed_swizzle (i8x16.splat (local.get 0)) (i8x16.splat (local.get 0)))))",
        ),
        ("shared memory", "(memory 1 1 shared)"),
        (
            "atomic access",
            "(memory 1) (func (drop (i32.atomic.load (i32.const 0))))",
        ),
        ("exception tag", "(tag)"),
        ("exception block", "(func (block $b (try_table (catch_all $b))))"),
        ("typed function reference", "(type $t (func)) (func (param (ref $t)))"),
        (
            "call by reference",
            "(type $t (func)) (func (param (ref null $t)) (call_ref $t (local.get 0)))",
        ),
        ("structure type", "(type (struct (field i32)))"),
        ("array type", "(type (array i32))"),
        ("GC reference", "(func (param anyref))"),
        ("i31", "(func (drop (ref.i31 (i32.const 1))))"),
        ("recursive types", "(rec (type (func)) (type (func (param i32))))"),
        ("continuation", "(type $f (func)) (type (cont $f))"),
    ] {
        refused(what, &wasm(items));
    }
}

/// S2: the proposals of the accepted set, each with a value.
#[test]
fn s2_the_accepted_proposals_still_work() {
    for (what, items, want) in [
        (
            "sign extension",
            format!("{VISC} (f64.convert_i32_s (i32.sub (i32.const 0) (i32.extend8_s (i32.const 0xfe)))))"),
            2.0,
        ),
        (
            "saturating conversion",
            format!("{VISC} (f64.convert_i32_s (i32.trunc_sat_f64_s (f64.const 1e30))))"),
            f64::from(i32::MAX),
        ),
        (
            "bulk memory",
            format!(
                "(memory 1) {VISC} (memory.fill (i32.const 8) (i32.const 1) (i32.const 4)) \
                 (memory.copy (i32.const 100) (i32.const 8) (i32.const 4)) (f64.convert_i32_u (i32.load (i32.const 100))))"
            ),
            f64::from(0x0101_0101),
        ),
        (
            "reference types",
            format!(
                "(table $t 3 externref) {VISC} (table.set $t (i32.const 0) (ref.null extern)) \
                 (f64.convert_i32_u (i32.add (table.size $t) (ref.is_null (table.get $t (i32.const 0))))))"
            ),
            4.0,
        ),
        (
            "several values",
            format!("(func $two (result f64 f64) f64.const 7 f64.const 3) {VISC} call $two f64.sub)"),
            4.0,
        ),
        (
            "mutable global",
            format!("(global $g (export \"g\") (mut f64) (f64.const 1)) {VISC} (global.set $g (f64.const 5)) global.get $g)"),
            5.0,
        ),
    ] {
        let got = call(&mut load(&items, DEFAULT_FUEL), 1.0);
        assert_eq!(got, Ok(want), "{what}");
    }
}

/// S3: a function whose body goes on after its last `end` (the module of wasmi's issue 2047).
#[test]
fn s3_an_operator_behind_the_end_of_a_function_is_refused() {
    let bytes = [
        0x00, 0x61, 0x73, 0x6d, 0x01, 0x00, 0x00, 0x00, 0x01, 0x04, 0x01, 0x60, 0x00, 0x00, 0x03, 0x02, 0x01, 0x00,
        0x0a, 0x05, 0x01, 0x03, 0x00, 0x0b, 0x01,
    ];
    refused("trailing operator", &bytes);
}

/// S4: translation is not charged to the first call.
#[test]
fn s4_the_first_call_does_not_pay_for_translation() {
    let big = "local.get 0 f64.sqrt local.set 0 ".repeat(5000);
    let mut u = load(
        &format!("(func $big (param f64) {big}) {VISC} (if (f64.lt (local.get 4) (f64.const 0)) (then (call $big (local.get 0)))) f64.const 1)"),
        DEFAULT_FUEL,
    );
    assert_eq!(call(&mut u, 1.0), Ok(1.0));
    eprintln!("S4 first call: {}", u.max_fuel_per_call);
    assert!(u.max_fuel_per_call <= 100, "{}", u.max_fuel_per_call);
}

/// S5: tables, a memory's own maximum, recursion.
#[test]
fn s5_tables_growth_and_recursion_are_held() {
    assert!(Udf::load("w", &wasm("(table 10000 funcref)"), 10_000).is_ok());
    for items in ["(table 10001 funcref)", "(table 1 funcref) (table 1 funcref)"] {
        let e = Udf::load("w", &wasm(items), 10_000).err().unwrap();
        assert!(e.contains("cannot instantiate"), "{e}");
    }
    let grow = |pages: u32| {
        format!("(table $t {pages} funcref) {VISC} (drop (table.grow $t (ref.null func) (i32.const 1))) f64.const 1)")
    };
    assert_eq!(call(&mut load(&grow(9999), DEFAULT_FUEL), 1.0), Ok(1.0));
    let e = call(&mut load(&grow(10_000), DEFAULT_FUEL), 1.0).unwrap_err();
    assert!(e.contains("kinematic_viscosity failed"), "{e}");
    let own = call(
        &mut load(
            &format!("(memory 1 2) {VISC} (drop (memory.grow (i32.const 2))) (f64.convert_i32_u (memory.size)))"),
            DEFAULT_FUEL,
        ),
        1.0,
    );
    eprintln!("S5 growth past the module's own maximum: {own:?}");
    assert!(own.is_err() || own == Ok(1.0), "{own:?}");
    let e = call(
        &mut load(
            &format!("(func $r (param i64) (result i64) (i64.add (call $r (local.get 0)) (i64.const 1))) {VISC} (f64.convert_i64_s (call $r (i64.const 1))))"),
            1_000_000_000,
        ),
        1.0,
    )
    .unwrap_err();
    eprintln!("S5 recursion: {e}");
    assert!(e.contains("kinematic_viscosity failed"), "{e}");
}

/// S6: a start function runs.
#[test]
fn s6_a_start_function_runs() {
    let mut u = load(
        &format!("(global $g (mut f64) (f64.const 1)) (func $s (global.set $g (f64.const 9))) (start $s) {VISC} global.get $g)"),
        10_000,
    );
    assert_eq!(call(&mut u, 1.0), Ok(9.0));
}

/// The arguments of a call: x, y, z, t, temperature, speed.
type Args = [f64; 6];
/// Name, body and the same expression in Rust.
type Example = (&'static str, &'static str, fn(Args) -> f64);

/// The modules with arithmetic of the committed tests (udf.rs, udf_hooks_w38a.rs, f302_common, laminar_restart_f1317.rs), their
/// parameters renumbered to those of `kinematic_viscosity`, and one with the other operators; each with the same expression in
/// Rust. 1e3 is added where the value may not be positive, which `kinematic_viscosity` refuses.
fn examples() -> Vec<Example> {
    vec![
        ("constant", "f64.const 0.1", |_| 0.1),
        (
            "linear source",
            "f64.const 3.0 local.get 0 f64.mul f64.const 1e3 f64.add",
            |a| 3.0 * a[0] + 1e3,
        ),
        (
            "source of one component",
            "local.get 0 f64.const 0 f64.gt if (result f64) f64.const 0.7 else f64.const 0.1 end",
            |a| if a[0] > 0.0 { 0.7 } else { 0.1 },
        ),
        (
            "parabolic profile",
            "f64.const 6.0 local.get 1 f64.mul f64.const 1.0 local.get 1 f64.sub f64.mul f64.const 1e3 f64.add",
            |a| 6.0 * a[1] * (1.0 - a[1]) + 1e3,
        ),
        (
            "temperature profile",
            "f64.const 300.0 f64.const 1000.0 local.get 1 f64.mul f64.add f64.const 1e4 f64.add",
            |a| 300.0 + 1000.0 * a[1] + 1e4,
        ),
        (
            "energy source",
            "f64.const 2e4 local.get 0 f64.mul f64.const 0.1 f64.div f64.const 1e7 f64.add",
            |a| 2e4 * a[0] / 0.1 + 1e7,
        ),
        (
            "viscosity of speed and temperature",
            "f64.const 0.0025 local.get 5 f64.const 1e-4 f64.mul f64.add local.get 4 f64.const 1e-7 f64.mul f64.add",
            |a| 0.0025 + a[5] * 1e-4 + a[4] * 1e-7,
        ),
        (
            "viscosity of speed and place",
            "f64.const 0.0025 local.get 5 f64.const 1e-4 f64.mul f64.add local.get 0 f64.const 1e-4 f64.mul f64.add",
            |a| 0.0025 + a[5] * 1e-4 + a[0] * 1e-4,
        ),
        (
            "scalar source",
            "(f64.add (f64.const 1e4) (f64.sub (f64.const 1) (f64.mul (f64.const 2) (local.get 4))))",
            |a| 1e4 + (1.0 - 2.0 * a[4]),
        ),
        (
            "other operators",
            "(f64.add (f64.const 1e4) (f64.add \
               (f64.add (f64.floor (local.get 0)) (f64.mul (f64.ceil (local.get 1)) (f64.trunc (local.get 2)))) \
               (f64.add (f64.div (f64.nearest (local.get 0)) (f64.sqrt (f64.abs (local.get 5)))) \
                 (f64.add (f64.min (local.get 1) (local.get 2)) \
                   (f64.add (f64.copysign (f64.max (local.get 1) (local.get 5)) (f64.neg (local.get 0))) \
                     (f64.add (f64.promote_f32 (f32.div (f32.demote_f64 (local.get 2)) (f32.const 3))) \
                       (f64.convert_i32_s (i32.trunc_f64_s (local.get 4)))))))))",
            |a| {
                let s = f64::from(a[2] as f32 / 3.0_f32) + f64::from(a[4] as i32);
                let s = a[1].max(a[5]).copysign(-a[0]) + s;
                let s = a[1].min(a[2]) + s;
                let s = a[0].round_ties_even() / a[5].abs().sqrt() + s;
                1e4 + ((a[0].floor() + a[1].ceil() * a[2].trunc()) + s)
            },
        ),
    ]
}

/// R1: the bits of each example at 1000 points. F2: what it costs.
#[test]
fn r1_results_keep_their_bits_and_f2_the_examples_fit() {
    for (name, body, exact) in examples() {
        let mut u = load(&format!("{VISC} {body})"), DEFAULT_FUEL);
        let mut s = 1536_u64;
        let mut next = |lo: f64, hi: f64| {
            s = s
                .wrapping_mul(6_364_136_223_846_793_005)
                .wrapping_add(1_442_695_040_888_963_407);
            lo + (hi - lo) * ((s >> 11) as f64 / (1_u64 << 53) as f64)
        };
        for _ in 0..1000 {
            let a: Args = [
                next(-9.0, 9.0),
                next(-9.0, 9.0),
                next(-9.0, 9.0),
                next(0.0, 9.0),
                next(250.0, 900.0),
                next(0.1, 40.0),
            ];
            let got = u.kinematic_viscosity([a[0], a[1], a[2]], a[3], a[4], a[5]).unwrap();
            assert_eq!(got.to_bits(), exact(a).to_bits(), "{name} at {a:?}: {got:e}");
        }
        eprintln!("F2 {name}: {}", u.max_fuel_per_call);
        assert!(
            u.max_fuel_per_call <= DEFAULT_FUEL / 1000,
            "{name}: {}",
            u.max_fuel_per_call
        );
    }
}

/// C1: the modules of three translation faults that wasmi corrected in 2.0.2 (its changes 2106, 2108, 2109).
#[test]
fn c1_blocks_with_parameters_and_branch_tables_follow_the_standard() {
    let table = "(func $clobber (param i64 i64 i64)) (func $f (param $i i32) (result i64 i64) \
        (call $clobber (i64.const -1) (i64.const -1) (i64.const -1)) \
        (block (result i64 i64) (i32.const 7) (i64.const 0x1111) (i64.const 0x2222) (br_table 0 1 0 (local.get $i))))";
    let then = "(func $f (param $a f64) (param $b i32) (result f64) (local.get $a) (local.get $b) \
        (if (param f64) (result f64) (then (drop (local.tee $a (f64.add (local.get $a) (f64.const 100)))))))";
    let tee = "(func $f (param $x f64) (param $y f64) (result f64) (local $l f64) \
        (local.tee $l (f64.add (local.get $x) (f64.const 1))) (local.get $y) (loop (param f64) (drop)))";
    let mut wrong = Vec::new();
    for (what, items, n, want) in [
        ("br_table 0", format!("{table} {VISC} (call $f (i32.trunc_f64_s (local.get 4))) i64.const 3 i64.mul i64.add f64.convert_i64_s)"), 0.0, f64::from(0x1111 + 3 * 0x2222)),
        ("br_table 1", format!("{table} {VISC} (call $f (i32.trunc_f64_s (local.get 4))) i64.const 3 i64.mul i64.add f64.convert_i64_s)"), 1.0, f64::from(0x1111 + 3 * 0x2222)),
        ("if, not taken", format!("{then} {VISC} (call $f (f64.const 42) (i32.trunc_f64_s (local.get 4))))"), 0.0, 42.0),
        ("if, taken", format!("{then} {VISC} (call $f (f64.const 42) (i32.trunc_f64_s (local.get 4))))"), 1.0, 42.0),
        ("loop after tee", format!("{tee} {VISC} (call $f (f64.const 41) (local.get 4)))"), 7.0, 42.0),
    ] {
        let got = call(&mut load(&items, DEFAULT_FUEL), n);
        eprintln!("C1 {what}: {got:?}, the standard gives {want}");
        if got != Ok(want) {
            wrong.push(what);
        }
    }
    assert!(wrong.is_empty(), "{wrong:?}");
}

/// The cost of one turn of each loop of `loops` under wasmi 1.1.0 (the control run of ADR 1536).
const TODAY: [(&str, u64); 12] = [
    ("count down", 4),
    ("polynomial", 6),
    ("sum of products in memory", 10),
    ("br that moves 1000 values", 129),
    ("br_if that moves 1000 values", 130),
    ("call that passes 1000 values", 7),
    ("64 empty calls", 196),
    ("64 empty ifs", 68),
    ("64 branches out of a block", 68),
    ("64 branch tables", 68),
    ("64 empty loops", 68),
    ("table.fill of 10000", 1257),
];

/// Function items and the body of one turn; a turn may leave nothing on the stack.
fn loops() -> Vec<(String, String)> {
    let many = "i64 ".repeat(1000);
    let zeros = "i64.const 0 ".repeat(1000);
    let gets: String = (0..1000).map(|i| format!("local.get {i} ")).collect();
    let drops = "drop ".repeat(1000);
    let turn = |items: &str, body: &str| {
        (
            items.to_string(),
            format!(
                "(block $done (loop $l (br_if $done (i32.eqz (local.get $i))) \
                 (local.set $i (i32.sub (local.get $i) (i32.const 1))) {body} (br $l)))"
            ),
        )
    };
    // the values enter the loop once; each turn puts one on top and moves the upper 1000 down by one place
    let shift = |back: &str| {
        (
            String::new(),
            format!(
                "{zeros} (loop $l (param {many}) (result {many}) \
                 (local.set $i (i32.sub (local.get $i) (i32.const 1))) i64.const 1 {back}) {drops}"
            ),
        )
    };
    vec![
        turn("", ""),
        turn(
            "",
            "(local.set $s (f64.add (f64.mul (local.get $s) (local.get 0)) (f64.const 0.5)))",
        ),
        turn(
            "(memory 1)",
            "(local.set $s (f64.add (local.get $s) (f64.mul \
             (f64.load (i32.shl (local.get $i) (i32.const 3))) (f64.load offset=8192 (i32.shl (local.get $i) (i32.const 3))))))",
        ),
        shift("(if (i32.eqz (local.get $i)) (then (return (f64.const 1)))) br $l"),
        // not taken, 1001 values stay: one is put away
        shift("local.get $i br_if $l local.set $k"),
        turn(
            &format!("(func $id (param {many}) (result {many}) {gets})"),
            &format!("{zeros} call $id {drops}"),
        ),
        turn("(func $e)", &"(call $e) ".repeat(64)),
        turn("", &"(if (local.get $k0) (then)) ".repeat(64)),
        turn("", &"(block $b (br $b)) ".repeat(64)),
        turn("", &"(block $b (br_table $b $b (local.get $i))) ".repeat(64)),
        turn("", &"(loop) ".repeat(64)),
        turn(
            "(table $t 10000 funcref)",
            "(table.fill $t (i32.const 0) (ref.null func) (i32.const 10000))",
        ),
    ]
}

/// F1: no loop costs less than under wasmi 1.1.0. The elements of a table shrank from 8 to 4 bytes, so filling one copies half
/// the bytes and costs half.
#[test]
fn f1_no_loop_costs_less_than_before() {
    let mut low = Vec::new();
    for ((name, today), (items, body)) in TODAY.into_iter().zip(loops()) {
        let text = format!(
            "{items} {VISC} (local $i i32) (local $k0 i32) (local $k i64) (local $s f64) \
             (local.set $i (i32.trunc_f64_s (local.get 4))) {body} f64.const 1)"
        );
        let mut u = load(&text, 100_000_000);
        call(&mut u, 100.0).unwrap_or_else(|e| panic!("{name}: {e}"));
        let c100 = u.max_fuel_per_call;
        call(&mut u, 200.0).unwrap_or_else(|e| panic!("{name}: {e}"));
        let cost = (u.max_fuel_per_call - c100) / 100;
        eprintln!("F1 {name}: {cost} a turn, {today} under wasmi 1.1.0");
        let least = if name.starts_with("table.fill") {
            today / 2
        } else {
            today
        };
        if cost < least {
            low.push(name);
        }
    }
    assert!(low.is_empty(), "{low:?}");
}
