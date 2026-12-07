//! Structural validation of a GLB (glTF 2.0 binary) byte buffer against the container and accessor rules of the
//! glTF 2.0 specification that matter for loading (rules G1-G8).
//!
//! Every failure is a [`GlbError`] with a JSON pointer into the document (`/accessors/3/count`) or a byte offset
//! (`@12`). The checker never panics and never allocates from counts declared in the file: all offsets use checked
//! arithmetic and all data reads are bounds checked against the BIN chunk. It is a self-check, not a replacement
//! for the Khronos validator, which is run separately (see docs/reference-data.md).

use serde_json::Value;
use std::fmt;

/// Largest GLB this checker reads.
pub const MAX_GLB_BYTES: usize = 1 << 30;

/// A validation failure with its location.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GlbError {
    /// JSON pointer (`/accessors/3/count`) or byte offset (`@16`) of the problem.
    pub pointer: String,
    /// What is wrong.
    pub message: String,
}

impl fmt::Display for GlbError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}: {}", self.pointer, self.message)
    }
}

type R<T> = std::result::Result<T, GlbError>;

fn fail(pointer: impl Into<String>, message: impl Into<String>) -> GlbError {
    GlbError {
        pointer: pointer.into(),
        message: message.into(),
    }
}

fn err<T>(pointer: impl Into<String>, message: impl Into<String>) -> R<T> {
    Err(fail(pointer, message))
}

/// `Err` at `pointer` unless `ok` holds.
fn ensure(ok: bool, pointer: impl Into<String>, message: impl Into<String>) -> R<()> {
    if ok {
        Ok(())
    } else {
        err(pointer, message)
    }
}

fn u32_at(b: &[u8], o: usize) -> Option<u32> {
    let s = b.get(o..o.checked_add(4)?)?;
    Some(u32::from_le_bytes([s[0], s[1], s[2], s[3]]))
}

/// Optional unsigned integer member; a present member of another type is an error.
fn opt_u64(v: &Value, key: &str, ptr: &str) -> R<Option<u64>> {
    match v.get(key) {
        None => Ok(None),
        Some(x) => x
            .as_u64()
            .map(Some)
            .ok_or_else(|| fail(format!("{ptr}/{key}"), "must be a non-negative integer")),
    }
}

fn req_u64(v: &Value, key: &str, ptr: &str) -> R<u64> {
    opt_u64(v, key, ptr)?.ok_or_else(|| fail(format!("{ptr}/{key}"), "required member is missing"))
}

fn opt_usize(v: &Value, key: &str, ptr: &str) -> R<Option<usize>> {
    Ok(opt_u64(v, key, ptr)?.map(to_usize))
}

fn req_usize(v: &Value, key: &str, ptr: &str) -> R<usize> {
    req_u64(v, key, ptr).map(to_usize)
}

/// A count or offset from the file; one beyond the address space saturates (and then fails a bounds check).
fn to_usize(x: u64) -> usize {
    usize::try_from(x).unwrap_or(usize::MAX)
}

/// `true` when the (checked) value is missing (overflow) or larger than the limit.
fn exceeds(x: Option<usize>, limit: usize) -> bool {
    x.map_or(true, |v| v > limit)
}

/// The array member `key` of `doc`, empty when absent.
fn arr<'a>(doc: &'a Value, key: &str) -> R<&'a [Value]> {
    match doc.get(key) {
        None => Ok(&[]),
        Some(Value::Array(a)) => Ok(a.as_slice()),
        Some(_) => err(format!("/{key}"), "must be an array"),
    }
}

/// An accessor component type.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Comp {
    I8,
    U8,
    I16,
    U16,
    U32,
    F32,
}

impl Comp {
    fn from_code(c: u64) -> Option<Self> {
        Some(match c {
            5120 => Self::I8,
            5121 => Self::U8,
            5122 => Self::I16,
            5123 => Self::U16,
            5125 => Self::U32,
            5126 => Self::F32,
            _ => return None,
        })
    }

    fn size(self) -> usize {
        match self {
            Self::I8 | Self::U8 => 1,
            Self::I16 | Self::U16 => 2,
            Self::U32 | Self::F32 => 4,
        }
    }

    /// The value of the little-endian bytes `s` (of [`Comp::size`] bytes).
    fn value(self, s: &[u8]) -> f64 {
        match self {
            Self::F32 => f64::from(f32::from_le_bytes([s[0], s[1], s[2], s[3]])),
            Self::U32 => f64::from(u32::from_le_bytes([s[0], s[1], s[2], s[3]])),
            Self::U16 => f64::from(u16::from_le_bytes([s[0], s[1]])),
            Self::I16 => f64::from(i16::from_le_bytes([s[0], s[1]])),
            Self::U8 => f64::from(s[0]),
            Self::I8 => f64::from(i8::from_le_bytes([s[0]])),
        }
    }
}

fn n_comp(t: &str) -> Option<usize> {
    match t {
        "SCALAR" => Some(1),
        "VEC2" => Some(2),
        "VEC3" => Some(3),
        "VEC4" => Some(4),
        _ => None,
    }
}

/// The `target` of a buffer view.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Target {
    Array,
    ElementArray,
}

struct View {
    offset: usize,
    len: usize,
    stride: Option<usize>,
    target: Option<Target>,
}

struct Acc {
    view: usize,
    offset: usize,
    comp: Comp,
    comps: usize,
    count: usize,
    normalized: bool,
    stride: usize,
}

/// The data the accessors read: the BIN chunk and the buffer views.
struct Data<'a> {
    bin: &'a [u8],
    views: Vec<View>,
}

impl Data<'_> {
    /// Element `e`, component `k` of an accessor as `f64` (`None` outside the buffer).
    fn read(&self, a: &Acc, e: usize, k: usize) -> Option<f64> {
        let cs = a.comp.size();
        let o = self.views[a.view]
            .offset
            .checked_add(a.offset)?
            .checked_add(e.checked_mul(a.stride)?)?
            .checked_add(k.checked_mul(cs)?)?;
        let s = self.bin.get(o..o.checked_add(cs)?)?;
        Some(a.comp.value(s))
    }

    fn read_at(&self, a: &Acc, e: usize, k: usize, ptr: &str) -> R<f64> {
        self.read(a, e, k)
            .ok_or_else(|| fail(ptr, "data read outside the buffer"))
    }
}

/// Validate a GLB. Returns the parsed JSON document when every rule holds.
///
/// # Errors
///
/// When the input is invalid; the error says which value and why.
pub fn validate_glb(bytes: &[u8]) -> R<Value> {
    let (json, bin) = chunks(bytes)?;
    let doc = document(json)?;
    let buf_len = buffers(arr(&doc, "buffers")?, bin)?;
    let views = arr(&doc, "bufferViews")?
        .iter()
        .enumerate()
        .map(|(i, v)| buffer_view(i, v, &buf_len))
        .collect::<R<Vec<_>>>()?;
    let data = Data {
        bin: bin.unwrap_or(&[]),
        views,
    };
    let accessors = arr(&doc, "accessors")?;
    let accs = accessors
        .iter()
        .enumerate()
        .map(|(i, a)| accessor(i, a, &data.views))
        .collect::<R<Vec<_>>>()?;
    for (i, (a, acc)) in accessors.iter().zip(&accs).enumerate() {
        accessor_data(&format!("/accessors/{i}"), a, acc, &data)?;
    }
    let materials = arr(&doc, "materials")?.len();
    let meshes = arr(&doc, "meshes")?;
    for (mi, m) in meshes.iter().enumerate() {
        let prims = match m.get("primitives") {
            Some(Value::Array(p)) if !p.is_empty() => p,
            _ => return err(format!("/meshes/{mi}/primitives"), "needs a non-empty array"),
        };
        for (pi, pr) in prims.iter().enumerate() {
            let pp = format!("/meshes/{mi}/primitives/{pi}");
            primitive(&pp, pr, accessors, &accs, &data, materials)?;
        }
    }
    nodes_and_scenes(&doc, meshes.len())?;
    Ok(doc)
}

/// G1: the header and the chunks; the JSON chunk and the BIN chunk (if any).
fn chunks(bytes: &[u8]) -> R<(&[u8], Option<&[u8]>)> {
    if bytes.len() > MAX_GLB_BYTES {
        return err(
            "@0",
            format!("file of {} bytes exceeds the {MAX_GLB_BYTES} byte limit", bytes.len()),
        );
    }
    ensure(bytes.get(0..4) == Some(b"glTF"), "@0", "bad magic (expected 'glTF')")?;
    match u32_at(bytes, 4) {
        Some(2) => {}
        Some(v) => return err("@4", format!("version {v}, only 2 is supported")),
        None => return err("@4", "truncated header"),
    }
    match u32_at(bytes, 8) {
        Some(l) if to_usize(u64::from(l)) == bytes.len() => {}
        Some(l) => {
            return err(
                "@8",
                format!("header length {l} differs from file length {}", bytes.len()),
            )
        }
        None => return err("@8", "truncated header"),
    }
    let mut pos = 12usize;
    let mut json: Option<&[u8]> = None;
    let mut bin: Option<&[u8]> = None;
    let mut idx = 0;
    while pos < bytes.len() {
        let truncated = || fail(format!("@{pos}"), "truncated chunk header");
        let len = to_usize(u64::from(u32_at(bytes, pos).ok_or_else(truncated)?));
        let ty = bytes.get(pos + 4..pos + 8).ok_or_else(truncated)?;
        let start = pos + 8;
        let Some(end) = start.checked_add(len).filter(|&e| e <= bytes.len()) else {
            return err(
                format!("@{pos}"),
                format!("chunk of {len} bytes runs past the end of the file"),
            );
        };
        ensure(
            len % 4 == 0,
            format!("@{pos}"),
            format!("chunk length {len} is not a multiple of 4"),
        )?;
        let at = format!("@{}", pos + 4);
        match (idx, ty) {
            (0, b"JSON") => json = Some(&bytes[start..end]),
            (0, _) => return err(at, "the first chunk must be JSON"),
            (_, b"BIN\0") if bin.is_none() => bin = Some(&bytes[start..end]),
            (_, b"JSON") => return err(at, "second JSON chunk"),
            (_, b"BIN\0") => return err(at, "second BIN chunk"),
            _ => {} // unknown chunk types are ignored by the specification
        }
        pos = end;
        idx += 1;
    }
    let json = json.ok_or_else(|| fail("@12", "no JSON chunk"))?;
    Ok((json, bin))
}

/// The JSON document: an object of asset version 2.0 that requires no extension.
fn document(json: &[u8]) -> R<Value> {
    let doc: Value = serde_json::from_slice(json).map_err(|e| fail("@20", format!("JSON: {e}")))?;
    ensure(doc.is_object(), "", "the glTF document must be a JSON object")?;
    ensure(
        doc["asset"]["version"].as_str() == Some("2.0"),
        "/asset/version",
        "must be the string \"2.0\"",
    )?;
    if let Some(req) = doc.get("extensionsRequired") {
        match req.as_array() {
            Some(a) if a.is_empty() => {}
            Some(a) => {
                return err(
                    "/extensionsRequired",
                    format!("requires extension(s) this checker does not know: {a:?}"),
                )
            }
            None => return err("/extensionsRequired", "must be an array"),
        }
    }
    Ok(doc)
}

/// The buffers: their byte lengths. Buffer 0 is the BIN chunk; external buffers are refused.
fn buffers(buffers: &[Value], bin: Option<&[u8]>) -> R<Vec<usize>> {
    let mut buf_len: Vec<usize> = Vec::new();
    for (i, b) in buffers.iter().enumerate() {
        let p = format!("/buffers/{i}");
        let l = req_usize(b, "byteLength", &p)?;
        ensure(l >= 1, format!("{p}/byteLength"), "must be at least 1")?;
        let has_uri = b.get("uri").is_some();
        if i == 0 {
            ensure(
                !has_uri,
                format!("{p}/uri"),
                "the GLB-stored buffer must not have a uri",
            )?;
            let bin = bin.ok_or_else(|| fail(p.as_str(), "buffer 0 needs a BIN chunk"))?;
            ensure(
                bin.len() >= l && bin.len() - l <= 3,
                format!("{p}/byteLength"),
                format!(
                    "{l} does not match the BIN chunk of {} bytes (padding of at most 3 allowed)",
                    bin.len()
                ),
            )?;
        } else {
            ensure(
                !has_uri,
                format!("{p}/uri"),
                "external buffers are not supported by this checker",
            )?;
        }
        buf_len.push(l);
    }
    Ok(buf_len)
}

fn buffer_view(i: usize, v: &Value, buf_len: &[usize]) -> R<View> {
    let p = format!("/bufferViews/{i}");
    let b = req_usize(v, "buffer", &p)?;
    let Some(&bl) = buf_len.get(b) else {
        return err(format!("{p}/buffer"), format!("buffer {b} does not exist"));
    };
    ensure(
        b == 0,
        format!("{p}/buffer"),
        "only the GLB-stored buffer 0 can be read",
    )?;
    let offset = opt_usize(v, "byteOffset", &p)?.unwrap_or(0);
    let len = req_usize(v, "byteLength", &p)?;
    ensure(len >= 1, format!("{p}/byteLength"), "must be at least 1")?;
    if exceeds(offset.checked_add(len), bl) {
        return err(
            p,
            format!("byteOffset {offset} + byteLength {len} exceeds buffer {b} of {bl} bytes"),
        );
    }
    let stride = opt_usize(v, "byteStride", &p)?;
    if let Some(s) = stride {
        ensure(
            (4..=252).contains(&s) && s % 4 == 0,
            format!("{p}/byteStride"),
            format!("{s} must be a multiple of 4 in 4..=252"),
        )?;
    }
    let target = match opt_u64(v, "target", &p)? {
        None => None,
        Some(34962) => Some(Target::Array),
        Some(34963) => Some(Target::ElementArray),
        Some(t) => return err(format!("{p}/target"), format!("{t} is neither 34962 nor 34963")),
    };
    Ok(View {
        offset,
        len,
        stride,
        target,
    })
}

fn accessor(i: usize, a: &Value, views: &[View]) -> R<Acc> {
    let p = format!("/accessors/{i}");
    ensure(
        a.get("sparse").is_none(),
        format!("{p}/sparse"),
        "sparse accessors are not supported by this checker",
    )?;
    let Some(view) = opt_usize(a, "bufferView", &p)? else {
        return err(
            format!("{p}/bufferView"),
            "accessors without a bufferView are not supported by this checker",
        );
    };
    let Some(v) = views.get(view) else {
        return err(format!("{p}/bufferView"), format!("bufferView {view} does not exist"));
    };
    let ctype = req_u64(a, "componentType", &p)?;
    let Some(comp) = Comp::from_code(ctype) else {
        return err(
            format!("{p}/componentType"),
            format!("{ctype} is not a valid component type"),
        );
    };
    let cs = comp.size();
    let ty = a.get("type").and_then(Value::as_str).unwrap_or("");
    let Some(comps) = n_comp(ty) else {
        return err(
            format!("{p}/type"),
            format!("'{ty}' is not SCALAR, VEC2, VEC3 or VEC4 (matrices are not used)"),
        );
    };
    let count = req_usize(a, "count", &p)?;
    ensure(count >= 1, format!("{p}/count"), "must be at least 1")?;
    let normalized = match a.get("normalized") {
        None => false,
        Some(Value::Bool(b)) => *b,
        Some(_) => return err(format!("{p}/normalized"), "must be a boolean"),
    };
    ensure(
        !(normalized && matches!(comp, Comp::F32 | Comp::U32)),
        format!("{p}/normalized"),
        "only 8 and 16 bit integer accessors can be normalized",
    )?;
    let offset = opt_usize(a, "byteOffset", &p)?.unwrap_or(0);
    ensure(
        offset % cs == 0,
        format!("{p}/byteOffset"),
        format!("{offset} is not a multiple of the component size {cs}"),
    )?;
    ensure(
        v.offset.saturating_add(offset) % cs == 0,
        format!("{p}/byteOffset"),
        format!(
            "bufferView byteOffset + accessor byteOffset = {} is not a multiple of {cs}",
            v.offset.saturating_add(offset)
        ),
    )?;
    let elem = comps * cs;
    let stride = v.stride.unwrap_or(elem);
    ensure(
        stride >= elem,
        format!("/bufferViews/{view}/byteStride"),
        format!("{stride} is smaller than the element size {elem} of {p}"),
    )?;
    let extent = (count - 1)
        .checked_mul(stride)
        .and_then(|x| x.checked_add(elem))
        .and_then(|x| x.checked_add(offset));
    if exceeds(extent, v.len) {
        return err(
            p,
            format!(
                "{count} elements at stride {stride} from offset {offset} exceed bufferView {view} of {} bytes",
                v.len
            ),
        );
    }
    Ok(Acc {
        view,
        offset,
        comp,
        comps,
        count,
        normalized,
        stride,
    })
}

/// G3/G4: finite float data, and `min`/`max` given together and equal to the data range.
fn accessor_data(p: &str, a: &Value, acc: &Acc, data: &Data) -> R<()> {
    if acc.comp == Comp::F32 {
        for e in 0..acc.count {
            for k in 0..acc.comps {
                let x = data.read_at(acc, e, k, p)?;
                ensure(
                    x.is_finite(),
                    p,
                    format!("non-finite value at element {e} component {k}"),
                )?;
            }
        }
    }
    let (mn, mx) = match (a.get("min"), a.get("max")) {
        (None, None) => return Ok(()),
        (Some(mn), Some(mx)) => (mn, mx),
        _ => return err(format!("{p}/min"), "min and max must be given together"),
    };
    let (Some(mn), Some(mx)) = (mn.as_array(), mx.as_array()) else {
        return err(format!("{p}/min"), "min and max must be arrays");
    };
    ensure(
        mn.len() == acc.comps && mx.len() == acc.comps,
        format!("{p}/min"),
        format!("min/max need {} entries", acc.comps),
    )?;
    for k in 0..acc.comps {
        let (Some(lo_j), Some(hi_j)) = (mn[k].as_f64(), mx[k].as_f64()) else {
            return err(format!("{p}/min/{k}"), "min and max entries must be numbers");
        };
        ensure(
            lo_j <= hi_j,
            format!("{p}/min/{k}"),
            format!("min {lo_j} exceeds max {hi_j}"),
        )?;
        let (mut lo, mut hi) = (f64::INFINITY, f64::NEG_INFINITY);
        for e in 0..acc.count {
            let x = data.read_at(acc, e, k, p)?;
            lo = lo.min(x);
            hi = hi.max(x);
        }
        #[allow(clippy::float_cmp)] // the declared bounds must equal the data's exactly
        {
            ensure(
                lo == lo_j,
                format!("{p}/min/{k}"),
                format!("{lo_j} differs from the data minimum {lo}"),
            )?;
            ensure(
                hi == hi_j,
                format!("{p}/max/{k}"),
                format!("{hi_j} differs from the data maximum {hi}"),
            )?;
        }
    }
    Ok(())
}

/// The accessor named by the index `v` (at `ptr`).
fn acc_of<'a>(accs: &'a [Acc], v: &Value, ptr: &str) -> R<&'a Acc> {
    let i = to_usize(v.as_u64().ok_or_else(|| fail(ptr, "must be an accessor index"))?);
    accs.get(i)
        .ok_or_else(|| fail(ptr, format!("accessor {i} does not exist")))
}

/// One mesh primitive: its attributes, its indices against its mode and its material.
fn primitive(pp: &str, pr: &Value, accessors: &[Value], accs: &[Acc], data: &Data, materials: usize) -> R<()> {
    let Some(attrs) = pr.get("attributes").and_then(Value::as_object) else {
        return err(format!("{pp}/attributes"), "required object is missing");
    };
    let mode = opt_u64(pr, "mode", pp)?.unwrap_or(4);
    ensure(mode <= 6, format!("{pp}/mode"), format!("{mode} is not in 0..=6"))?;
    let Some(pos_i) = attrs.get("POSITION") else {
        return err(format!("{pp}/attributes/POSITION"), "required attribute is missing");
    };
    let pos = acc_of(accs, pos_i, &format!("{pp}/attributes/POSITION"))?;
    let pos_idx = pos_i.as_u64().map_or(0, to_usize);
    ensure(
        pos.comp == Comp::F32 && pos.comps == 3,
        format!("{pp}/attributes/POSITION"),
        "POSITION must be float VEC3",
    )?;
    ensure(
        accessors[pos_idx].get("min").is_some(),
        format!("/accessors/{pos_idx}/min"),
        "POSITION accessors need min and max",
    )?;
    for (name, ai) in attrs {
        let ptr = format!("{pp}/attributes/{name}");
        let a = acc_of(accs, ai, &ptr)?;
        attribute(name, &ptr, a, pos.count, data)?;
    }
    let n_ind = match pr.get("indices") {
        Some(ii) => indices(
            &format!("{pp}/indices"),
            acc_of(accs, ii, &format!("{pp}/indices"))?,
            pos.count,
            data,
        )?,
        None => pos.count,
    };
    let ok = match mode {
        0 => n_ind >= 1,
        1 => n_ind % 2 == 0,
        2 | 3 => n_ind >= 2,
        4 => n_ind % 3 == 0,
        _ => n_ind >= 3,
    };
    ensure(
        ok,
        format!("{pp}/indices"),
        format!("{n_ind} indices do not suit primitive mode {mode}"),
    )?;
    if let Some(mat) = opt_usize(pr, "material", pp)? {
        ensure(
            mat < materials,
            format!("{pp}/material"),
            format!("material {mat} does not exist"),
        )?;
    }
    Ok(())
}

/// A vertex attribute: its count, its view and, for NORMAL and `COLOR_0`, its type and data.
// The negated form makes NaN fail the check.
#[allow(clippy::neg_cmp_op_on_partial_ord)]
fn attribute(name: &str, ptr: &str, a: &Acc, n_vertices: usize, data: &Data) -> R<()> {
    ensure(
        a.count == n_vertices,
        ptr,
        format!("count {} differs from POSITION count {n_vertices}", a.count),
    )?;
    ensure(
        data.views[a.view].target != Some(Target::ElementArray),
        ptr,
        "a vertex attribute must not use an ELEMENT_ARRAY_BUFFER view",
    )?;
    match name {
        "NORMAL" => {
            ensure(a.comp == Comp::F32 && a.comps == 3, ptr, "NORMAL must be float VEC3")?;
            for e in 0..a.count {
                let (x, y, z) = (data.read(a, e, 0), data.read(a, e, 1), data.read(a, e, 2));
                let (Some(x), Some(y), Some(z)) = (x, y, z) else {
                    return err(ptr, "data read outside the buffer");
                };
                let l = (x * x + y * y + z * z).sqrt();
                ensure(
                    !((l - 1.0).abs() > 1e-3),
                    ptr,
                    format!("normal {e} has length {l}, expected 1 within 1e-3"),
                )?;
            }
        }
        "COLOR_0" => {
            let ok_type = a.comps == 3 || a.comps == 4;
            let ok_comp = a.comp == Comp::F32 || (matches!(a.comp, Comp::U8 | Comp::U16) && a.normalized);
            ensure(
                ok_type && ok_comp,
                ptr,
                "COLOR_0 must be VEC3/VEC4 of float or normalized unsigned byte/short",
            )?;
        }
        _ => {}
    }
    Ok(())
}

/// The index accessor of a primitive: its type, view and values; returns the index count.
fn indices(ptr: &str, ia: &Acc, n_vertices: usize, data: &Data) -> R<usize> {
    let restart = match (ia.comps, ia.comp) {
        (1, Comp::U8) => 255.0,
        (1, Comp::U16) => 65535.0,
        (1, Comp::U32) => 4_294_967_295.0,
        _ => return err(ptr, "indices must be SCALAR of unsigned byte, short or int"),
    };
    ensure(
        data.views[ia.view].target != Some(Target::Array),
        ptr,
        "indices must not use an ARRAY_BUFFER view",
    )?;
    #[allow(clippy::cast_precision_loss)] // vertex counts are far below 2^52
    let n = n_vertices as f64;
    for e in 0..ia.count {
        let v = data.read_at(ia, e, 0, ptr)?;
        ensure(
            v < n,
            ptr,
            format!("index {e} = {v} is not below the vertex count {n_vertices}"),
        )?;
        #[allow(clippy::float_cmp)] // integer values read exactly
        let is_restart = v == restart;
        ensure(
            !is_restart,
            ptr,
            format!("index {e} equals the primitive restart value {restart}"),
        )?;
    }
    Ok(ia.count)
}

/// G7: node meshes and children (one parent each, no cycle), scene roots and the default scene.
fn nodes_and_scenes(doc: &Value, n_meshes: usize) -> R<()> {
    let nodes = arr(doc, "nodes")?;
    let mut parent: Vec<Option<usize>> = vec![None; nodes.len()];
    for (i, n) in nodes.iter().enumerate() {
        let p = format!("/nodes/{i}");
        if let Some(m) = opt_usize(n, "mesh", &p)? {
            ensure(m < n_meshes, format!("{p}/mesh"), format!("mesh {m} does not exist"))?;
        }
        let Some(ch) = n.get("children") else {
            continue;
        };
        let Some(ch) = ch.as_array() else {
            return err(format!("{p}/children"), "must be an array");
        };
        for (k, c) in ch.iter().enumerate() {
            let cp = format!("{p}/children/{k}");
            let Some(c) = c.as_u64().map(to_usize).filter(|&c| c < nodes.len()) else {
                return err(cp, "must be an existing node index");
            };
            ensure(c != i, cp.as_str(), "a node cannot be its own child")?;
            ensure(parent[c].is_none(), cp, format!("node {c} has more than one parent"))?;
            parent[c] = Some(i);
        }
    }
    for start in 0..nodes.len() {
        let (mut cur, mut steps) = (start, 0);
        while let Some(p) = parent[cur] {
            cur = p;
            steps += 1;
            ensure(
                steps <= nodes.len(),
                format!("/nodes/{start}"),
                "node hierarchy contains a cycle",
            )?;
        }
    }
    let scenes = arr(doc, "scenes")?;
    for (i, s) in scenes.iter().enumerate() {
        let Some(list) = s.get("nodes") else {
            continue;
        };
        let Some(list) = list.as_array() else {
            return err(format!("/scenes/{i}/nodes"), "must be an array");
        };
        for (k, n) in list.iter().enumerate() {
            let ptr = format!("/scenes/{i}/nodes/{k}");
            match n.as_u64().map(to_usize) {
                Some(n) if n < nodes.len() => {
                    ensure(parent[n].is_none(), ptr, "scene roots must not have a parent")?;
                }
                _ => return err(ptr, "must be an existing node index"),
            }
        }
    }
    if let Some(s) = opt_usize(doc, "scene", "")? {
        ensure(s < scenes.len(), "/scene", format!("scene {s} does not exist"))?;
    }
    Ok(())
}
