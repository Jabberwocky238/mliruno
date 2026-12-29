//! amdgpu 方言自己的结构约束（`AMDGPUOps.cpp` 的手写校验），写在各 op 的 `traits(..)` 里（SPEC 6.4 / 12.17.3）。
//! 报错同上游 `Dialect/AMDGPU/invalid.mlir`。

use alloc::format;
use alloc::string::{String, ToString};
use alloc::vec::Vec;

use mlircontext::{Attr, AttrData, Dim, FloatKind, Interners, ShapedKind, Ty, TypeData};

use crate::shaped::{Shaped, dialect_type};
use crate::{Body, Const, Constraint, Cursor, Printer};

/// 整数属性的值
fn int(itn: &Interners, a: Attr) -> Option<i64> {
    itn.attr_data(a).as_i64()
}

fn opt_int(itn: &Interners, a: Option<Attr>) -> i64 {
    a.and_then(|a| int(itn, a)).unwrap_or(0)
}

/// 方言枚举属性 `#name<取值>` 的取值
fn case_of<'t>(itn: &'t Interners, a: Attr, name: &str) -> Option<&'t str> {
    Body::of(itn, a, name)?.strip_prefix('<')?.strip_suffix('>')
}

/// 枚举属性的取值名（`#amdgpu<load_temporal_hint NT>`、`#amdgpu.cache_scope<wgp>`、`quad_perm` 都取最后一个词）
fn case(itn: &Interners, a: Attr) -> String {
    let inner = Body::text(itn, a).and_then(|b| b.trim().strip_prefix('<')?.strip_suffix('>'));
    let w = inner.and_then(|b| b.split_whitespace().last()).unwrap_or("");
    let start = w.rfind(|c: char| !(c.is_ascii_alphanumeric() || c == '_')).map_or(0, |i| i + 1);
    String::from(&w[start..])
}

/// 内存空间：上游 `isGlobalMemorySpace` / `isWorkgroupMemorySpace` / `isFatRawBufferMemorySpace`（整数写法也认）
#[derive(Clone, Copy, PartialEq, Eq)]
enum Space {
    Global,
    Workgroup,
    FatRawBuffer,
}

fn space_is(itn: &Interners, ty: Ty, want: Space, allow_flat: bool) -> bool {
    let Some(m) = Shaped::memref(ty, itn) else { return false };
    let Some(a) = m.memory_space(itn) else { return want == Space::Global && allow_flat };
    if let Some(n) = int(itn, a) {
        return match want {
            Space::Global => n == 1 || (allow_flat && n == 0),
            Space::Workgroup => n == 3,
            Space::FatRawBuffer => n == 7,
        };
    }
    match want {
        Space::Global => case_of(itn, a, "gpu.address_space") == Some("global"),
        Space::Workgroup => case_of(itn, a, "gpu.address_space") == Some("workgroup"),
        Space::FatRawBuffer => case_of(itn, a, "amdgpu.address_space") == Some("fat_raw_buffer"),
    }
}

/// 上游 `verifyIndexCount`
fn index_count(itn: &Interners, ty: Ty, name: &str, n: usize) -> Result<(), String> {
    let rank = Shaped::dims_of(ty, itn).map_or(0, |d| d.len());
    if rank != n {
        return Err(format!("expected {rank} {name} indices, got {n}"));
    }
    Ok(())
}

fn elem_of(itn: &Interners, t: Ty) -> Ty {
    Shaped::elem_of(t, itn)
}

/// 向量的元素个数（标量为 1）
fn len(itn: &Interners, t: Ty) -> i64 {
    match Shaped::vector(t, itn) {
        Some(s) => s.shape.map_or(1, |d| d.iter().map(Shaped::dim_len).product()),
        None => 1,
    }
}

fn bits(itn: &Interners, t: Ty) -> u32 {
    Shaped::bit_width_of(t, itn).unwrap_or(0)
}

fn is_float(itn: &Interners, t: Ty) -> bool {
    matches!(itn.ty_data(t), TypeData::Float(_))
}

fn float_bits(itn: &Interners, t: Ty, w: u32) -> bool {
    matches!(itn.ty_data(t), TypeData::Float(k) if k.bits() == w)
}

fn is_int(itn: &Interners, t: Ty) -> bool {
    matches!(itn.ty_data(t), TypeData::Integer { .. })
}

fn int_bits(itn: &Interners, t: Ty, w: u32) -> bool {
    matches!(itn.ty_data(t), TypeData::Integer { width, .. } if *width == w)
}

fn is_kind(itn: &Interners, t: Ty, k: FloatKind) -> bool {
    *itn.ty_data(t) == TypeData::Float(k)
}

/// 传输类型的位数（向量为元素个数 × 元素位宽）
fn transfer_bits(itn: &Interners, t: Ty) -> i64 {
    len(itn, t) * i64::from(bits(itn, t))
}

/// `existing` 与结果同类型（`PackedTrunc2xFp8Op` / `PackedStochRoundFp8Op` / `PackedScaledTruncOp::verify`）
pub struct ExistingMatches;

impl Constraint<(Option<Ty>, Ty)> for ExistingMatches {
    fn check(_: &Interners, (existing, res): (Option<Ty>, Ty)) -> Result<(), String> {
        if existing.is_some_and(|e| e != res) {
            return Err(String::from("existing values must have same type as result"));
        }
        Ok(())
    }
}

/// 形状文字（`8x?x`）
fn shape_text(dims: &[i64]) -> String {
    dims.iter().map(|d| if *d == Shaped::DYNAMIC { String::from("?") } else { d.to_string() }).map(|d| d + "x").collect()
}

/// `amdgpu.fat_raw_buffer_cast`（`FatRawBufferCastOp::verify`，结果类型同上游 `getFatRawBufferTypeLike`）
pub struct FatRawBufferCast;

impl Constraint<(Ty, &bool, Ty)> for FatRawBufferCast {
    fn check(itn: &Interners, (source, reset, result): (Ty, &bool, Ty)) -> Result<(), String> {
        let src = source;
        let Some(m) = Shaped::memref(src, itn) else { return Ok(()) };
        let Some(dims) = m.dims() else { return Ok(()) };
        let layout = m.layout(itn).filter(|&l| !Body::is_identity_map(itn, l));
        let layout_text = match layout {
            None => None,
            Some(l) if !*reset => Some(Printer::attr_text(itn, l)),
            Some(_) => {
                let Some(s) = m.strided(itn) else { return Err(format!("source type '{src}' can't have its offset reset", src = Printer::type_text(itn, src))) };
                let identity: Option<Vec<i64>> = if dims.iter().all(|d| *d != Shaped::DYNAMIC) {
                    let mut acc = 1i64;
                    let mut v: Vec<i64> = dims.iter().rev().map(|d| {
                        let s = acc;
                        acc *= d;
                        s
                    }).collect();
                    v.reverse();
                    Some(v)
                } else if dims.len() <= 1 {
                    Some(alloc::vec![1; dims.len()])
                } else {
                    None
                };
                if identity.as_ref() == Some(&s.strides) {
                    None
                } else {
                    let st: Vec<String> = s.strides.iter().map(|d| if *d == Shaped::DYNAMIC { String::from("?") } else { d.to_string() }).collect();
                    Some(format!("strided<[{}]>", st.join(", ")))
                }
            }
        };
        let mut text = format!("memref<{}{}", shape_text(&dims), Printer::type_text(itn, elem_of(itn, src)));
        if let Some(l) = layout_text {
            text.push_str(", ");
            text.push_str(&l);
        }
        text.push_str(", #amdgpu.address_space<fat_raw_buffer>>");
        let want = Cursor::fixed_type(itn, &text);
        if want != result {
            return Err(format!("expected result type to be '{want}' but got '{result}'", want = Printer::type_text(itn, want), result = Printer::type_text(itn, result)));
        }
        Ok(())
    }
}

/// `raw_buffer_*`（`verifyRawBufferOp`）
pub struct RawBuffer;

impl Constraint<(Ty, &[Ty])> for RawBuffer {
    fn check(itn: &Interners, (memref, indices): (Ty, &[Ty])) -> Result<(), String> {
        let t = memref;
        if !space_is(itn, t, Space::Global, true) {
            return Err(String::from("buffer ops must operate on a memref in global memory"));
        }
        if Shaped::dims_of(t, itn).is_none() {
            return Err(String::from("cannot meaningfully buffer_store to an unranked memref"));
        }
        index_count(itn, t, "buffer", indices.len())
    }
}

/// `amdgpu.scaled_ext_packed_matrix`（`ScaledExtPackedMatrixOp::verify`）
pub struct ScaledExtPackedMatrix;

impl Constraint<(Ty, &Attr, &Attr, &Attr)> for ScaledExtPackedMatrix {
    fn check(itn: &Interners, (source, &block, &lane, &byte): (Ty, &Attr, &Attr, &Attr)) -> Result<(), String> {
        let (block, lane, byte) = (int(itn, block).unwrap_or(0), int(itn, lane).unwrap_or(0), int(itn, byte).unwrap_or(0));
        let fp8 = bits(itn, source) == 8;
        if !fp8 {
            if block == 16 && ![0, 1].contains(&byte) {
                return Err(String::from("blockSize of 16 can only have firstScaleByte be 0 or 1 for f4 and f6."));
            }
            if block != 16 && ![0, 2].contains(&byte) {
                return Err(String::from("blockSize of 32 can only have firstScaleByte be 0 or 2 for f4 and f6."));
            }
        } else if block == 16 && !((lane == 0 && byte == 0) || (lane == 16 && byte == 2)) {
            return Err(String::from("blockSize of 16 can only have (firstScaleLane, firstScaleByte) be (0, 0) or (16, 2) for f8."));
        }
        Ok(())
    }
}

/// `amdgpu.wmma`（`WMMAOp::verify`）
pub struct Wmma;

impl Constraint<(Ty, Ty, Ty, &bool, &bool, &bool)> for Wmma {
    fn check(itn: &Interners, (a, b, c, ua, ub, clamp): (Ty, Ty, Ty, &bool, &bool, &bool)) -> Result<(), String> {
        let (at, bt, ct) = (a, b, c);
        let (ae, be) = (elem_of(itn, at), elem_of(itn, bt));
        if len(itn, at) != len(itn, bt) {
            return Err(format!("source vectors have different lengths: '{at}' vs. '{bt}'", at = Printer::type_text(itn, at), bt = Printer::type_text(itn, bt)));
        }
        let (dest_float, src_float) = (is_float(itn, elem_of(itn, ct)), is_float(itn, ae));
        if dest_float && !src_float {
            return Err(String::from("expected float sources with float destination"));
        }
        if !dest_float && src_float {
            return Err(String::from("expected int sources with int destination"));
        }
        if !float_bits(itn, ae, 8) && ae != be {
            return Err(format!("source element types must match (except for fp8/bf8) but have '{at}' and '{bt}'", at = Printer::type_text(itn, at), bt = Printer::type_text(itn, bt)));
        }
        if src_float {
            if *clamp {
                return Err(String::from("clamp flag is not supported for float types"));
            }
            if *ua || *ub {
                return Err(String::from("unsigned flags are not supported for float types"));
            }
        }
        Ok(())
    }
}

/// `amdgpu.scaled_wmma`（`ScaledWMMAOp::verify`）
pub struct ScaledWmma;

type ScaledWmmaArgs<'f> = (&'f Attr, Ty, Ty, Ty, Ty, &'f Attr, Ty);

impl Constraint<ScaledWmmaArgs<'_>> for ScaledWmma {
    fn check(itn: &Interners, (&m, a, b, c, sa, &a_lane, sb): ScaledWmmaArgs<'_>) -> Result<(), String> {
        use FloatKind as K;
        let is_f8 = |t: Ty| is_kind(itn, t, K::F8E4M3FN) || is_kind(itn, t, K::F8E5M2);
        let is_f6 = |t: Ty| is_kind(itn, t, K::F6E2M3FN) || is_kind(itn, t, K::F6E3M2FN);
        let is_f4 = |t: Ty| is_kind(itn, t, K::F4E2M1FN);
        let is_scale = |t: Ty| is_kind(itn, t, K::F8E8M0FNU) || is_kind(itn, t, K::F8E4M3FN);
        let e8m0 = |t: Ty| is_kind(itn, t, K::F8E8M0FNU);
        let e4m3 = |t: Ty| is_kind(itn, t, K::F8E4M3FN);
        let (at, bt, ct) = (a, b, c);
        let (ae, be) = (elem_of(itn, at), elem_of(itn, bt));
        let m = int(itn, m).unwrap_or(0);
        let (al, bl) = (len(itn, at), len(itn, bt));
        let out = if m == 16 { 8 } else { 16 };
        if len(itn, ct) != out {
            return Err(format!("expected output vector of length {out} but got {}", len(itn, ct)));
        }
        if m == 16 {
            if al != 64 {
                return Err(format!("for 16x16x128, sourceA must have 64 elements but got {al}"));
            }
            if bl != 64 {
                return Err(format!("for 16x16x128, sourceB must have 64 elements but got {bl}"));
            }
        } else {
            if !is_f4(ae) && !is_f4(be) {
                return Err(String::from("32x16x128 only supports fp4 element types"));
            }
            if al != 128 {
                return Err(format!("for 32x16x128, sourceA must have 128 elements but got {al}"));
            }
            if bl != 64 {
                return Err(format!("for 32x16x128, sourceB must have 64 elements but got {bl}"));
            }
            if int(itn, a_lane).unwrap_or(0) != 0 {
                return Err(String::from("for 32x16x128, a_first_scale_lane must be 0"));
            }
        }
        let (sae, sbe) = (elem_of(itn, sa), elem_of(itn, sb));
        if !is_scale(sae) || !is_scale(sbe) {
            return Err(String::from("scale operands must have f8 element types (E8M0FNU or E4M3FN)"));
        }
        let ok = (e8m0(sae) && e8m0(sbe))
            || ((is_f8(ae) || is_f6(ae)) && e8m0(sae) && is_f4(be) && e4m3(sbe))
            || (is_f4(ae) && e4m3(sae) && (is_f8(be) || is_f6(be)) && e8m0(sbe))
            || (is_f4(ae) && is_f4(be) && e4m3(sae) && e4m3(sbe));
        if !ok {
            return Err(format!("invalid combination of matrix and scale types: sourceA='{ae}', scaleA='{sae}', sourceB='{be}', scaleB='{sbe}'", ae = Printer::type_text(itn, ae), sae = Printer::type_text(itn, sae), be = Printer::type_text(itn, be), sbe = Printer::type_text(itn, sbe)));
        }
        Ok(())
    }
}

/// `amdgpu.mfma`（`MFMAOp::verify`）
pub struct Mfma;

type MfmaArgs<'f> = (&'f Attr, &'f Attr, &'f Attr, &'f Option<Attr>, Ty, Ty, Ty, &'f Option<Attr>, &'f Option<Attr>, &'f Option<Attr>, &'f bool, &'f bool, &'f bool);

impl Constraint<MfmaArgs<'_>> for Mfma {
    fn check(itn: &Interners, (&m, &n, &k, &blocks, a, b, c, &cbsz, &abid, &blgp, na, nb, nc): MfmaArgs<'_>) -> Result<(), String> {
        const WAVE: i64 = 64;
        let (at, bt, ct) = (a, b, c);
        let (mut src_len, mut src_elem) = (len(itn, at), elem_of(itn, at));
        let (dst_len, dst_elem) = (len(itn, ct), elem_of(itn, ct));
        let small = |t: Ty| float_bits(itn, t, 8) || float_bits(itn, t, 6) || float_bits(itn, t, 4);
        if small(src_elem) {
            if !small(elem_of(itn, bt)) {
                return Err(String::from("expected both source operands to have small-float elements if one does"));
            }
            if src_len != len(itn, bt) {
                return Err(String::from("expected both small-float source vectors to have the same length"));
            }
        } else if at != bt {
            return Err(String::from("expected both non-small-float source operand types to match exactly"));
        }
        if int_bits(itn, src_elem, 32) {
            src_len *= 4;
            src_elem = Ty::I8;
        }
        if int_bits(itn, src_elem, 64) {
            src_len *= 8;
        }
        let (m, n, k) = (int(itn, m).unwrap_or(0), int(itn, n).unwrap_or(0), int(itn, k).unwrap_or(0));
        let blocks = blocks.and_then(|a| int(itn, a)).unwrap_or(1);
        let want_src = m * k * blocks / WAVE;
        if src_len != want_src {
            return Err(format!("expected {want_src} source values for this operation but got {src_len}"));
        }
        let want_dst = m * n * blocks / WAVE;
        if dst_len != want_dst {
            return Err(format!("expected {want_dst} result values for this operation but got {dst_len}"));
        }
        let f64_ = is_kind(itn, dst_elem, FloatKind::F64);
        if f64_ && blgp.is_some_and(|b| case(itn, b) != "none") {
            return Err(String::from("double-precision ops do not support permuting lanes of B"));
        }
        let cbsz = opt_int(itn, cbsz);
        if f64_ && cbsz != 0 {
            return Err(String::from("double-precision ops do not support permuting lanes of A"));
        }
        if opt_int(itn, abid) >= (1i64 << cbsz) {
            return Err(String::from("block ID for permuting A (abid) must be below 2 ** cbsz"));
        }
        if (*na || *nb || *nc) && !f64_ {
            return Err(String::from("negation flags only available for double-precision operations"));
        }
        Ok(())
    }
}

/// `amdgpu.sparse_mfma`（`SparseMFMAOp::verify`）
pub struct SparseMfma;

type SparseMfmaArgs<'f> = (&'f Attr, &'f Attr, &'f Attr, Ty, Ty, Ty, Ty, &'f Option<Attr>, &'f Option<Attr>);

impl Constraint<SparseMfmaArgs<'_>> for SparseMfma {
    fn check(itn: &Interners, (&m, &n, &k, a, b, c, idx, &cbsz, &abid): SparseMfmaArgs<'_>) -> Result<(), String> {
        const WAVE: i64 = 64;
        let (at, bt, ct) = (a, b, c);
        let (se, de) = (elem_of(itn, at), elem_of(itn, bt));
        let (sl, dl, cl) = (len(itn, at), len(itn, bt), len(itn, ct));
        if dl != 2 * sl {
            return Err(String::from("expected dense source operand to have exactly double the number of elements of the sparse source operand"));
        }
        if !(float_bits(itn, se, 8) && float_bits(itn, de, 8)) && se != de {
            return Err(String::from("expected source operands to have the same element type"));
        }
        let (m, n, k) = (int(itn, m).unwrap_or(0), int(itn, n).unwrap_or(0), int(itn, k).unwrap_or(0));
        let src8 = float_bits(itn, se, 8) || int_bits(itn, se, 8);
        let gfx942_16 = !src8 && ((m == 16 && k == 32) || (m == 32 && k == 16));
        let gfx950_8 = src8 && ((m == 16 && k == 128) || (m == 32 && k == 64));
        let (cbsz, abid) = (opt_int(itn, cbsz), opt_int(itn, abid));
        if gfx950_8 {
            if cbsz != 0 {
                return Err(String::from("CBSZ must be 0 for this variant (field is ignored by hardware)"));
            }
            if abid != 0 {
                return Err(String::from("ABID must be 0 for this variant (field is ignored by hardware)"));
            }
        } else if cbsz == 0 {
            let max = if gfx942_16 { 3 } else { 1 };
            if abid > max {
                return Err(format!("ABID must be in [0, {max}] for this variant"));
            }
        }
        let it = idx;
        if gfx950_8 {
            if !int_bits(itn, it, 32) {
                return Err(format!("expected i32 sparse indices for this variant (no internal set structure), but got '{it}'", it = Printer::type_text(itn, it)));
            }
        } else {
            let (elems, w) = if gfx942_16 { (4, 8) } else { (2, 16) };
            let ok = Shaped::of(it, itn).is_some_and(|s| s.kind == ShapedKind::Vector) && len(itn, it) == elems && int_bits(itn, elem_of(itn, it), w);
            if !ok {
                return Err(format!("expected vector<{elems}xi{w}> sparse indices for this variant, but got '{it}'", it = Printer::type_text(itn, it)));
            }
        }
        let want_src = m * k / WAVE;
        if dl != want_src {
            return Err(format!("expected {want_src} source values for this operation but got {dl}"));
        }
        let want_dst = m * n / WAVE;
        if cl != want_dst {
            return Err(format!("expected {want_dst} result values for this operation but got {cl}"));
        }
        Ok(())
    }
}

/// `amdgpu.sparse_wmma`（`SparseWMMAOp::verify`）
pub struct SparseWmma;

type SparseWmmaArgs<'f> = (&'f Attr, &'f Attr, &'f Attr, Ty, Ty, Ty, &'f bool);

impl Constraint<SparseWmmaArgs<'_>> for SparseWmma {
    fn check(itn: &Interners, (&m, &n, &k, a, b, c, wave64): SparseWmmaArgs<'_>) -> Result<(), String> {
        let (at, bt, ct) = (a, b, c);
        let (se, de, ce) = (elem_of(itn, at), elem_of(itn, bt), elem_of(itn, ct));
        let (sl, dl, cl) = (len(itn, at), len(itn, bt), len(itn, ct));
        let (m, n, k) = (int(itn, m).unwrap_or(0), int(itn, n).unwrap_or(0), int(itn, k).unwrap_or(0));
        if m != 16 || n != 16 {
            return Err(String::from("expected MxN to be exactly 16x16"));
        }
        let equal_ok = *wave64 && int_bits(itn, se, 4) && int_bits(itn, de, 4) && k == 32;
        if dl != 2 * sl && !equal_ok {
            return Err(String::from("expected dense source operand to have exactly double the number of elements of the sparse source operand"));
        }
        if equal_ok && dl != sl {
            return Err(String::from("expected dense source operand to have exactly the same the number of elements"));
        }
        if (is_int(itn, ce) && !(is_int(itn, se) && is_int(itn, de))) || (is_float(itn, ce) && !(is_float(itn, se) && is_float(itn, de))) {
            return Err(String::from("source operand and destination operands must all be either integer or float types"));
        }
        if !(float_bits(itn, se, 8) && float_bits(itn, de, 8)) && se != de {
            return Err(String::from("expected source operands to have the same element type"));
        }
        let wave = if *wave64 { 64 } else { 32 };
        let want_src = m * k / wave;
        if dl != want_src {
            return Err(format!("expected {want_src} source values for this operation but got {dl}"));
        }
        let want_dst = m * n / wave;
        if cl != want_dst {
            return Err(format!("expected {want_dst} result values for this operation but got {cl}"));
        }
        Ok(())
    }
}

/// `amdgpu.dot`（`DotOp::verify`）
pub struct Dot;

impl Constraint<(Ty, Ty, Ty, &bool, &bool, &bool)> for Dot {
    fn check(itn: &Interners, (a, b, c, ua, ub, clamp): (Ty, Ty, Ty, &bool, &bool, &bool)) -> Result<(), String> {
        let (ae, be, dest) = (elem_of(itn, a), elem_of(itn, b), c);
        let (a8, b8, ai) = (float_bits(itn, ae, 8), float_bits(itn, be, 8), is_int(itn, ae));
        if !(a8 && b8) && ae != be {
            return Err(String::from("expected source operands to have the same element type"));
        }
        let (f16, bf16, f32) = (Ty::F16, Ty::BF16, Ty::F32);
        if ae == f16 {
            if dest != f32 && dest != f16 {
                return Err(String::from("expected f32 or f16 accumulator for f16 sources"));
            }
        } else if ae == bf16 {
            if dest != f32 && dest != bf16 {
                return Err(String::from("expected f32 or bf16 accumulator for bf16 sources"));
            }
        } else if ai {
            if !int_bits(itn, dest, 32) {
                return Err(String::from("expected i32 accumulator for integer sources"));
            }
        } else if a8 && dest != f32 {
            return Err(String::from("expected f32 accumulator for fp8 sources"));
        }
        if (*ua || *ub) && !ai {
            return Err(String::from("unsignedA/unsignedB are only valid for integer source types"));
        }
        if int_bits(itn, ae, 16) && ua != ub {
            return Err(String::from("mixed-sign dot is not supported for 16-bit integer sources"));
        }
        if *clamp && ((ae == f16 && dest == f16) || (ae == bf16 && dest == bf16) || a8) {
            return Err(String::from("clamp is not supported for this (source, accumulator) combination"));
        }
        Ok(())
    }
}

/// `amdgpu.dpp`（`DPPOp::verify`）
pub struct Dpp;

impl Constraint<(&Attr, &Option<Attr>)> for Dpp {
    fn check(itn: &Interners, (&kind, &arg): (&Attr, &Option<Attr>)) -> Result<(), String> {
        let kind = case(itn, kind);
        match kind.as_str() {
            "quad_perm" => {
                let Some(AttrData::Array(xs)) = arg.map(|a| itn.attr_data(a)) else { return Err(String::from("quad_perm attribute must have exactly 4 elements")) };
                if xs.len() != 4 {
                    return Err(String::from("quad_perm attribute must have exactly 4 elements"));
                }
                if xs.iter().any(|&x| int(itn, x).is_none_or(|n| !(0..=3).contains(&n))) {
                    return Err(String::from("Each element of quad_perm must be in the range [0, 3]"));
                }
            }
            "row_shl" | "row_shr" | "row_ror" => {
                let Some(a) = arg else { return Err(format!("Attribute '{kind}' value not specified")) };
                if int(itn, a).is_some_and(|n| !(1..=15).contains(&(n as u32))) {
                    return Err(String::from("Attribute value must be between 1 and 15"));
                }
            }
            _ => {
                if arg.is_some_and(|a| a != Attr::UNIT) {
                    return Err(String::from("Expected unit attribute for permArgument, but found non-trivial argument"));
                }
            }
        }
        Ok(())
    }
}

/// `amdgpu.permlane_swap`（`PermlaneSwapOp::verify`）
pub struct PermlaneSwap;

impl Constraint<(&Attr,)> for PermlaneSwap {
    fn check(itn: &Interners, (&row,): (&Attr,)) -> Result<(), String> {
        if !matches!(int(itn, row), Some(16 | 32)) {
            return Err(String::from("row_length attribute must either be 16 or 32."));
        }
        Ok(())
    }
}

/// 最内维连续（上游 `areTrailingDimsContiguous(1)`：没有布局，或最内维步长为 1）
fn inner_contiguous(itn: &Interners, ty: Ty) -> bool {
    let Some(m) = Shaped::memref(ty, itn) else { return true };
    m.strides_and_offset(itn).is_none_or(|(s, _)| s.last().is_none_or(|x| *x == 1))
}

/// `amdgpu.gather_to_lds`（`GatherToLDSOp::verify`）
pub struct GatherToLds;

impl Constraint<(Ty, &[Ty], Ty, &[Ty], Ty)> for GatherToLds {
    fn check(itn: &Interners, (src, si, dst, di, transfer): (Ty, &[Ty], Ty, &[Ty], Ty)) -> Result<(), String> {
        let (st, dt) = (src, dst);
        index_count(itn, st, "source", si.len())?;
        index_count(itn, dt, "destination", di.len())?;
        if Shaped::dims_of(dt, itn).is_some_and(|d| !d.is_empty()) && !inner_contiguous(itn, dt) {
            return Err(String::from("destination type inner most dim must be contiguous"));
        }
        if elem_of(itn, st) != elem_of(itn, dt) {
            return Err(String::from("source and destination element types must match"));
        }
        if ![8, 16, 32, 96, 128].contains(&transfer_bits(itn, transfer)) {
            return Err(String::from("Transfering type size must be 8, 16, 32, 96 or 128 bits"));
        }
        if !space_is(itn, st, Space::Global, true) && !space_is(itn, st, Space::FatRawBuffer, false) {
            return Err(String::from("source memory address space must be global or fat raw buffer"));
        }
        if !space_is(itn, dt, Space::Workgroup, false) {
            return Err(String::from("destination memory address space must be Workgroup"));
        }
        Ok(())
    }
}

/// `amdgpu.global_load_async_to_lds`（`GlobalLoadAsyncToLDSOp::verify`）
pub struct GlobalLoadAsyncToLds;

impl Constraint<(Ty, &[Ty], Ty, &[Ty], Ty)> for GlobalLoadAsyncToLds {
    fn check(itn: &Interners, (src, si, dst, di, transfer): (Ty, &[Ty], Ty, &[Ty], Ty)) -> Result<(), String> {
        let (st, dt) = (src, dst);
        index_count(itn, st, "source", si.len())?;
        index_count(itn, dt, "destination", di.len())?;
        if elem_of(itn, st) != elem_of(itn, dt) {
            return Err(String::from("source and destination element types must match"));
        }
        if ![8, 32, 64, 128].contains(&transfer_bits(itn, transfer)) {
            return Err(String::from("transfer type size must be 8, 32, 64, or 128 bits"));
        }
        if !space_is(itn, st, Space::Global, false) {
            return Err(String::from("source memory address space must be global"));
        }
        if !space_is(itn, dt, Space::Workgroup, false) {
            return Err(String::from("destination memory address space must be Workgroup"));
        }
        Ok(())
    }
}

/// `amdgpu.transpose_load`（`TransposeLoadOp::verify`）
pub struct TransposeLoad;

impl Constraint<(Ty, &[Ty], Ty)> for TransposeLoad {
    fn check(itn: &Interners, (src, si, result): (Ty, &[Ty], Ty)) -> Result<(), String> {
        let st = src;
        index_count(itn, st, "source", si.len())?;
        if !space_is(itn, st, Space::Workgroup, false) {
            return Err(String::from("source memory address space must be Workgroup"));
        }
        let (n, w) = (len(itn, result), bits(itn, result));
        let want = match w {
            4 | 6 => (n == 16, "16"),
            8 => (n == 8, "8"),
            16 => (n == 4 || n == 8, "4 or 8"),
            _ => return Err(format!("Unsupported element type size for transpose load: {w} bits")),
        };
        if !want.0 {
            return Err(format!("Transferring type size mismatch: expected num of elements: {}", want.1));
        }
        Ok(())
    }
}

/// `amdgpu.global_transpose_load`（`GlobalTransposeLoadOp::verify`）
pub struct GlobalTransposeLoad;

impl Constraint<(Ty, &[Ty], Ty)> for GlobalTransposeLoad {
    fn check(itn: &Interners, (src, si, result): (Ty, &[Ty], Ty)) -> Result<(), String> {
        let st = src;
        index_count(itn, st, "source", si.len())?;
        if !space_is(itn, st, Space::Global, false) {
            return Err(String::from("source memory address space must be Global"));
        }
        let (n, w) = (len(itn, result), bits(itn, result));
        let want = match w {
            4 | 6 => 16,
            8 | 16 => 8,
            _ => return Err(format!("unsupported element type size for global transpose load: {w} bits")),
        };
        if n != want {
            return Err(format!("transferring type size mismatch: expected num of elements: {want}"));
        }
        Ok(())
    }
}

/// `make_dma_base` / `make_gather_dma_base`（`verifyBase`）
pub struct DmaBase;

impl Constraint<(Ty, &[Ty], Ty, &[Ty])> for DmaBase {
    fn check(itn: &Interners, (global, gi, lds, li): (Ty, &[Ty], Ty, &[Ty])) -> Result<(), String> {
        let (gt, lt) = (global, lds);
        index_count(itn, gt, "global", gi.len())?;
        index_count(itn, lt, "lds", li.len())?;
        if !space_is(itn, lt, Space::Workgroup, false) {
            return Err(String::from("lds memref must have workgroup address space attribute."));
        }
        if !space_is(itn, gt, Space::Global, false) {
            return Err(String::from("global memref must have global address space attribute."));
        }
        let w = bits(itn, lt);
        if ![8, 16, 32, 64].contains(&w) {
            return Err(format!("element type must be 1, 2, 4, or 8 bytes long but type was {w} bits long."));
        }
        Ok(())
    }
}

/// 方言类型的类型参数（`!amdgpu.tdm_base<i32>`、`!amdgpu.tdm_gather_base<i32, i16>`），按打印出的文字取 `<..>` 里逗号分开的各项
fn type_params(itn: &Interners, t: Ty) -> Vec<Ty> {
    let Some(body) = Body::text_ty(itn, t).and_then(|b| b.strip_prefix('<')?.strip_suffix('>')) else { return Vec::new() };
    body.split(',').map(str::trim).filter(|x| !x.is_empty()).map(|x| Cursor::fixed_type(itn, x)).collect()
}

/// 稠密数组属性的值
fn dense(itn: &Interners, a: Attr) -> Vec<i64> {
    Const::ints_of(itn, a).unwrap_or_default()
}

/// `make_dma_descriptor` / `make_gather_dma_descriptor`（`verifyDescriptorOp`）
pub struct DmaDescriptor;

type DescArgs<'f> = (Ty, &'f Attr, &'f Attr, &'f Attr, Option<Ty>, Option<Ty>, Option<Ty>, &'f [Ty]);

impl Constraint<DescArgs<'_>> for DmaDescriptor {
    fn check(itn: &Interners, (base, &gsizes, &gstrides, &ssizes, wg_mask, early, barrier, bidx): DescArgs<'_>) -> Result<(), String> {
        let (gsizes, gstrides, ssizes) = (dense(itn, gsizes), dense(itn, gstrides), dense(itn, ssizes));
        if gstrides.is_empty() {
            return Err(String::from("strides must not be empty."));
        }
        if gstrides.last() != Some(&1) {
            return Err(String::from("strides for the innermost dimension must be 1."));
        }
        let rank = gsizes.len();
        if rank > 5 {
            return Err(String::from("tensor and tile must be at most of rank 5."));
        }
        if rank != gstrides.len() {
            return Err(String::from("strides and sizes must have same rank."));
        }
        if rank != ssizes.len() {
            return Err(String::from("tensor must have same rank as tile."));
        }
        let w = type_params(itn, base).first().map_or(0, |&t| bits(itn, t));
        if ![8, 16, 32, 64].contains(&w) {
            return Err(format!("element type width must be 1, 2, 4 or 8 bytes, but was {w} bits long"));
        }
        if barrier.is_none() && !bidx.is_empty() {
            return Err(String::from("atomic barrier indices require an atomic barrier address"));
        }
        if let Some(b) = barrier {
            let bt = b;
            index_count(itn, bt, "atomic barrier", bidx.len())?;
            if !space_is(itn, bt, Space::Workgroup, false) {
                return Err(String::from("atomic barrier address must be in LDS."));
            }
        }
        if early.is_some() && wg_mask.is_none() {
            return Err(String::from("early timeout does not apply when workgroup_mask is not set."));
        }
        Ok(())
    }
}

/// `make_gather_dma_descriptor` 自己的部分（`MakeGatherDmaDescriptorOp::verify` 在通用检查之前）
pub struct GatherDmaDescriptor;

impl Constraint<(Ty, Ty, &Attr)> for GatherDmaDescriptor {
    fn check(itn: &Interners, (base, indices, &gsizes): (Ty, Ty, &Attr)) -> Result<(), String> {
        if dense(itn, gsizes).len() > 2 {
            return Err(String::from("tensor and tile must be at most of rank two in gather mode."));
        }
        let idx = type_params(itn, base).get(1).copied();
        if idx != Some(elem_of(itn, indices)) {
            return Err(String::from("indices' element type must match base's element type."));
        }
        Ok(())
    }
}

/// `ds_barrier_*`（`verifyDsBarrierOpCommon`）
pub struct DsBarrier;

impl Constraint<(Ty, &[Ty])> for DsBarrier {
    fn check(itn: &Interners, (base, indices): (Ty, &[Ty])) -> Result<(), String> {
        let t = base;
        index_count(itn, t, "barrier", indices.len())?;
        if !space_is(itn, t, Space::Workgroup, false) {
            return Err(String::from("barrier must be in workgroup (LDS) memory"));
        }
        Ok(())
    }
}

/// `amdgpu.global_prefetch`（`GlobalPrefetchOp::verify`）
pub struct GlobalPrefetch;

impl Constraint<(Ty, &[Ty], &Attr, &Attr, &bool)> for GlobalPrefetch {
    fn check(itn: &Interners, (src, indices, &hint, &scope, speculative): (Ty, &[Ty], &Attr, &Attr, &bool)) -> Result<(), String> {
        let t = src;
        index_count(itn, t, "source", indices.len())?;
        if Shaped::memref(t, itn).and_then(|m| m.memory_space(itn)).is_none() {
            return Err(String::from("the source must have address space attribute"));
        }
        if !space_is(itn, t, Space::Global, false) {
            return Err(String::from("the source must reside in global address space"));
        }
        let (hint, scope) = (case(itn, hint), case(itn, scope));
        if *speculative && scope.eq_ignore_ascii_case("wgp") {
            return Err(String::from("does not support speculative prefetch in WGP scope"));
        }
        if ["NT", "LU"].contains(&hint.as_str()) {
            return Err(String::from("does not support NT and LU modes"));
        }
        if ["NT_RT", "RT_NT", "NT_HT"].contains(&hint.as_str()) && !*speculative {
            return Err(String::from("operates only in the speculative mode"));
        }
        Ok(())
    }
}

// 方言自己的类型约束（`AMDGPUTypes.td` / `AMDGPUOps.td`），在 `traits(..)` 里写 `AnyTypeOf<名字>(字段)`，名字同 ODS。

/// `AMDGPU_DsBarrierStateType`：`!amdgpu.ds_barrier_state`
#[allow(non_camel_case_types)]
pub struct AMDGPU_DsBarrierStateType;

impl crate::TypeConstraint for AMDGPU_DsBarrierStateType {
    fn holds(itn: &Interners, ty: Ty) -> bool {
        dialect_type(itn, ty) == Some("amdgpu.ds_barrier_state")
    }

    fn summary() -> String {
        String::from("State of an in-LDS barrier.")
    }
}

/// `AMDGPU_TDMBaseType`：`!amdgpu.tdm_base`
#[allow(non_camel_case_types)]
pub struct AMDGPU_TDMBaseType;

impl crate::TypeConstraint for AMDGPU_TDMBaseType {
    fn holds(itn: &Interners, ty: Ty) -> bool {
        dialect_type(itn, ty) == Some("amdgpu.tdm_base")
    }

    fn summary() -> String {
        String::from("Pair of base addresses that move data between LDS and global storage.")
    }
}

/// `AMDGPU_TDMGatherBaseType`：`!amdgpu.tdm_gather_base`
#[allow(non_camel_case_types)]
pub struct AMDGPU_TDMGatherBaseType;

impl crate::TypeConstraint for AMDGPU_TDMGatherBaseType {
    fn holds(itn: &Interners, ty: Ty) -> bool {
        dialect_type(itn, ty) == Some("amdgpu.tdm_gather_base")
    }

    fn summary() -> String {
        String::from("Pair of base addresses that move data between LDS and global storage.")
    }
}

/// `AMDGPU_TDMDescriptorType`：`!amdgpu.tdm_descriptor`
#[allow(non_camel_case_types)]
pub struct AMDGPU_TDMDescriptorType;

impl crate::TypeConstraint for AMDGPU_TDMDescriptorType {
    fn holds(itn: &Interners, ty: Ty) -> bool {
        dialect_type(itn, ty) == Some("amdgpu.tdm_descriptor")
    }

    fn summary() -> String {
        String::from("Descriptors used in tensor store/load operations.")
    }
}

/// 整数或浮点
fn int_or_float(itn: &Interners, t: Ty) -> bool {
    is_int(itn, t) || is_float(itn, t)
}

/// `AnyIntegerOrFloat`：无符号性整数或浮点
fn signless_int_or_float(itn: &Interners, t: Ty) -> bool {
    matches!(itn.ty_data(t), TypeData::Integer { signedness: mlircontext::Signedness::Signless, .. }) || is_float(itn, t)
}

/// 秩为 1 的定长 vector，元素满足 `elem`
fn fixed_1d(itn: &Interners, t: Ty, elem: impl Fn(Ty) -> bool) -> bool {
    Shaped::of(t, itn).is_some_and(|s| s.kind == ShapedKind::Vector && s.shape.is_some_and(|d| d.len() == 1 && !matches!(d[0], Dim::Scalable(_))) && elem(s.elem))
}

/// `AnyIntegerOrFloatOr1DVector`
#[allow(non_camel_case_types)]
pub struct AnyIntegerOrFloatOr1DVector;

impl crate::TypeConstraint for AnyIntegerOrFloatOr1DVector {
    fn holds(itn: &Interners, ty: Ty) -> bool {
        signless_int_or_float(itn, ty) || fixed_1d(itn, ty, |t| signless_int_or_float(itn, t))
    }

    fn summary() -> String {
        String::from("Integer or Float or fixed-length vector of Integer or Float values of ranks 1")
    }
}

/// `AMDGPU_IntOrFloatOr1DVectorWidthLeq64`
#[allow(non_camel_case_types)]
pub struct AMDGPU_IntOrFloatOr1DVectorWidthLeq64;

impl crate::TypeConstraint for AMDGPU_IntOrFloatOr1DVectorWidthLeq64 {
    fn holds(itn: &Interners, ty: Ty) -> bool {
        let leq64 = |t: Ty| int_or_float(itn, t) && bits(itn, t) <= 64;
        leq64(ty) || fixed_1d(itn, ty, leq64)
    }

    fn summary() -> String {
        String::from("integer or float with element bitwidth <= 64 or fixed-length vector of integer or float with element bitwidth <= 64 values of ranks 1")
    }
}

/// `VectorOfMinMaxLengthAndType<MIN, MAX, [T]>`：秩为 1、元素个数在 [MIN, MAX] 的 vector
#[allow(non_camel_case_types)]
pub struct VectorOfMinMaxLengthAndType<const MIN: i64, const MAX: i64, T>(core::marker::PhantomData<T>);

impl<const MIN: i64, const MAX: i64, T: crate::TypeConstraint> crate::TypeConstraint for VectorOfMinMaxLengthAndType<MIN, MAX, T> {
    fn holds(itn: &Interners, ty: Ty) -> bool {
        Shaped::of(ty, itn).is_some_and(|s| s.kind == ShapedKind::Vector && s.rank() == Some(1) && (MIN..=MAX).contains(&len(itn, ty)) && T::holds(itn, s.elem))
    }

    fn summary() -> String {
        format!("vector of {} values of at least length {MIN} of at most length {MAX}", T::summary())
    }
}

/// `ROCDL_SchedGroupMaskAttr`（`amdgpu.sched_barrier` 的 `opts`）：`#rocdl<sched_group_mask ..>` / `#amdgpu<sched_barrier_opt ..>`
#[allow(non_camel_case_types)]
pub struct ROCDL_SchedGroupMaskAttr;

impl crate::AttrConstraint for ROCDL_SchedGroupMaskAttr {
    fn holds(itn: &Interners, a: Attr) -> bool {
        let Some(name) = Body::name(itn, a) else { return false };
        let inner = Body::text(itn, a).and_then(|b| b.strip_prefix('<')?.strip_suffix('>')).unwrap_or("");
        name.ends_with("sched_group_mask") || name.ends_with("sched_barrier_opt") || inner.starts_with("sched_group_mask") || inner.starts_with("sched_barrier_opt")
    }

    fn summary() -> String {
        String::from("instruction type mask for scheduling barriers")
    }
}
