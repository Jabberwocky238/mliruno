//! amdgpu 方言自己的结构约束（`AMDGPUOps.cpp` 的手写校验），写在各 op 的 `traits(..)` 里（SPEC 6.4 / 12.17.3）。
//! 报错同上游 `Dialect/AMDGPU/invalid.mlir`。

use alloc::format;
use alloc::string::{String, ToString};
use alloc::vec::Vec;

use mlircontext::{Attribute, Context, Dim, FloatKind, MemRefType, OpId, ShapedKind, Type, ValueId};

use crate::{Constraint, Cursor, SsaCfg};

/// 整数属性的值
fn int(a: &Attribute<'_>) -> Option<i64> {
    i64::try_from(a.int_value()?).ok()
}

fn opt_int(a: &Option<Attribute<'static>>) -> i64 {
    a.as_ref().and_then(int).unwrap_or(0)
}

/// 枚举属性的取值名（`#amdgpu<load_temporal_hint NT>`、`#amdgpu.cache_scope<wgp>`、`quad_perm` 都取最后一个词）
fn case(a: &Attribute<'_>) -> String {
    let s = a.to_string();
    let s = s.trim_end_matches(['>', ' ']);
    let start = s.rfind(|c: char| !(c.is_ascii_alphanumeric() || c == '_')).map_or(0, |i| i + 1);
    String::from(&s[start..])
}

/// 内存空间：上游 `isGlobalMemorySpace` / `isWorkgroupMemorySpace` / `isFatRawBufferMemorySpace`（整数写法也认）
#[derive(Clone, Copy, PartialEq, Eq)]
enum Space {
    Global,
    Workgroup,
    FatRawBuffer,
}

fn space_is(ty: &Type<'_>, want: Space, allow_flat: bool) -> bool {
    let Ok(m) = MemRefType::try_from(ty) else { return false };
    let Some(a) = m.memory_space() else { return want == Space::Global && allow_flat };
    if let Some(n) = int(a) {
        return match want {
            Space::Global => n == 1 || (allow_flat && n == 0),
            Space::Workgroup => n == 3,
            Space::FatRawBuffer => n == 7,
        };
    }
    match want {
        Space::Global => a.case_of("gpu.address_space") == Some("global"),
        Space::Workgroup => a.case_of("gpu.address_space") == Some("workgroup"),
        Space::FatRawBuffer => a.case_of("amdgpu.address_space") == Some("fat_raw_buffer"),
    }
}

/// 上游 `verifyIndexCount`
fn index_count(ty: &Type<'_>, name: &str, n: usize) -> Result<(), String> {
    let rank = ty.dims().map_or(0, |d| d.len());
    if rank != n {
        return Err(format!("expected {rank} {name} indices, got {n}"));
    }
    Ok(())
}

fn elem_of<'t, 'a>(t: &'t Type<'a>) -> &'t Type<'a> {
    t.element_type()
}

/// 向量的元素个数（标量为 1）
fn len(t: &Type<'_>) -> i64 {
    match t.shaped().filter(|s| s.kind == ShapedKind::Vector) {
        Some(s) => s.shape.as_ref().map_or(1, |d| d.iter().map(|x| i64::from(x)).product()),
        None => 1,
    }
}

fn bits(t: &Type<'_>) -> u32 {
    t.bit_width().unwrap_or(0)
}

fn is_float(t: &Type<'_>) -> bool {
    matches!(t, Type::Float(_))
}

fn float_bits(t: &Type<'_>, w: u32) -> bool {
    matches!(t, Type::Float(k) if k.bits() == w)
}

fn is_int(t: &Type<'_>) -> bool {
    matches!(t, Type::Integer { .. })
}

fn int_bits(t: &Type<'_>, w: u32) -> bool {
    matches!(t, Type::Integer { width, .. } if *width == w)
}

fn is_kind(t: &Type<'_>, k: FloatKind) -> bool {
    *t == Type::Float(k)
}

/// 传输类型的位数（向量为元素个数 × 元素位宽）
fn transfer_bits(t: &Type<'_>) -> i64 {
    len(t) * i64::from(bits(t))
}

/// `existing` 与结果同类型（`PackedTrunc2xFp8Op` / `PackedStochRoundFp8Op` / `PackedScaledTruncOp::verify`）
pub struct ExistingMatches;

impl Constraint<(&Option<ValueId>, &Type<'static>)> for ExistingMatches {
    fn check(_: &Context, ssa: &SsaCfg<'_>, _: OpId, (existing, res): (&Option<ValueId>, &Type<'static>)) -> Result<(), String> {
        if existing.is_some_and(|e| ssa.value(e).ty() != res) {
            return Err(String::from("existing values must have same type as result"));
        }
        Ok(())
    }
}

/// 形状文字（`8x?x`）
fn shape_text(dims: &[i64]) -> String {
    dims.iter().map(|d| if *d == Dim::DYNAMIC { String::from("?") } else { d.to_string() }).map(|d| d + "x").collect()
}

/// `amdgpu.fat_raw_buffer_cast`（`FatRawBufferCastOp::verify`，结果类型同上游 `getFatRawBufferTypeLike`）
pub struct FatRawBufferCast;

impl Constraint<(&ValueId, &bool, &Type<'static>)> for FatRawBufferCast {
    fn check(_: &Context, ssa: &SsaCfg<'_>, _: OpId, (source, reset, result): (&ValueId, &bool, &Type<'static>)) -> Result<(), String> {
        let src = ssa.value(*source).ty();
        let Ok(m) = MemRefType::try_from(src) else { return Ok(()) };
        let Some(dims) = src.dims() else { return Ok(()) };
        let layout = m.layout().filter(|l| !l.is_identity_map());
        let layout_text = match layout {
            None => None,
            Some(l) if !*reset => Some(l.to_string()),
            Some(_) => {
                let Some(s) = m.strided() else { return Err(format!("source type '{src}' can't have its offset reset")) };
                let identity: Option<Vec<i64>> = if dims.iter().all(|d| *d != Dim::DYNAMIC) {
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
                    let st: Vec<String> = s.strides.iter().map(|d| if *d == Dim::DYNAMIC { String::from("?") } else { d.to_string() }).collect();
                    Some(format!("strided<[{}]>", st.join(", ")))
                }
            }
        };
        let mut text = format!("memref<{}{}", shape_text(&dims), elem_of(src));
        if let Some(l) = layout_text {
            text.push_str(", ");
            text.push_str(&l);
        }
        text.push_str(", #amdgpu.address_space<fat_raw_buffer>>");
        let want = Cursor::fixed_type(&text);
        if want != *result {
            return Err(format!("expected result type to be '{want}' but got '{result}'"));
        }
        Ok(())
    }
}

/// `raw_buffer_*`（`verifyRawBufferOp`）
pub struct RawBuffer;

impl Constraint<(&ValueId, &Vec<ValueId>)> for RawBuffer {
    fn check(_: &Context, ssa: &SsaCfg<'_>, _: OpId, (memref, indices): (&ValueId, &Vec<ValueId>)) -> Result<(), String> {
        let t = ssa.value(*memref).ty();
        if !space_is(t, Space::Global, true) {
            return Err(String::from("buffer ops must operate on a memref in global memory"));
        }
        if t.dims().is_none() {
            return Err(String::from("cannot meaningfully buffer_store to an unranked memref"));
        }
        index_count(t, "buffer", indices.len())
    }
}

/// `amdgpu.scaled_ext_packed_matrix`（`ScaledExtPackedMatrixOp::verify`）
pub struct ScaledExtPackedMatrix;

impl Constraint<(&ValueId, &Attribute<'static>, &Attribute<'static>, &Attribute<'static>)> for ScaledExtPackedMatrix {
    fn check(
        _: &Context,
        ssa: &SsaCfg<'_>,
        _: OpId,
        (source, block, lane, byte): (&ValueId, &Attribute<'static>, &Attribute<'static>, &Attribute<'static>),
    ) -> Result<(), String> {
        let (block, lane, byte) = (int(block).unwrap_or(0), int(lane).unwrap_or(0), int(byte).unwrap_or(0));
        let fp8 = bits(ssa.value(*source).ty()) == 8;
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

impl Constraint<(&ValueId, &ValueId, &ValueId, &bool, &bool, &bool)> for Wmma {
    fn check(_: &Context, ssa: &SsaCfg<'_>, _: OpId, (a, b, c, ua, ub, clamp): (&ValueId, &ValueId, &ValueId, &bool, &bool, &bool)) -> Result<(), String> {
        let (at, bt, ct) = (ssa.value(*a).ty(), ssa.value(*b).ty(), ssa.value(*c).ty());
        let (ae, be) = (elem_of(at), elem_of(bt));
        if len(at) != len(bt) {
            return Err(format!("source vectors have different lengths: '{at}' vs. '{bt}'"));
        }
        let (dest_float, src_float) = (is_float(elem_of(ct)), is_float(ae));
        if dest_float && !src_float {
            return Err(String::from("expected float sources with float destination"));
        }
        if !dest_float && src_float {
            return Err(String::from("expected int sources with int destination"));
        }
        if !float_bits(ae, 8) && ae != be {
            return Err(format!("source element types must match (except for fp8/bf8) but have '{at}' and '{bt}'"));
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

type ScaledWmmaArgs<'f> = (&'f Attribute<'static>, &'f ValueId, &'f ValueId, &'f ValueId, &'f ValueId, &'f Attribute<'static>, &'f ValueId);

impl Constraint<ScaledWmmaArgs<'_>> for ScaledWmma {
    fn check(_: &Context, ssa: &SsaCfg<'_>, _: OpId, (m, a, b, c, sa, a_lane, sb): ScaledWmmaArgs<'_>) -> Result<(), String> {
        use FloatKind as K;
        let is_f8 = |t: &Type<'_>| is_kind(t, K::F8E4M3FN) || is_kind(t, K::F8E5M2);
        let is_f6 = |t: &Type<'_>| is_kind(t, K::F6E2M3FN) || is_kind(t, K::F6E3M2FN);
        let is_f4 = |t: &Type<'_>| is_kind(t, K::F4E2M1FN);
        let is_scale = |t: &Type<'_>| is_kind(t, K::F8E8M0FNU) || is_kind(t, K::F8E4M3FN);
        let e8m0 = |t: &Type<'_>| is_kind(t, K::F8E8M0FNU);
        let e4m3 = |t: &Type<'_>| is_kind(t, K::F8E4M3FN);
        let (at, bt, ct) = (ssa.value(*a).ty(), ssa.value(*b).ty(), ssa.value(*c).ty());
        let (ae, be) = (elem_of(at), elem_of(bt));
        let m = int(m).unwrap_or(0);
        let (al, bl) = (len(at), len(bt));
        let out = if m == 16 { 8 } else { 16 };
        if len(ct) != out {
            return Err(format!("expected output vector of length {out} but got {}", len(ct)));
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
            if int(a_lane).unwrap_or(0) != 0 {
                return Err(String::from("for 32x16x128, a_first_scale_lane must be 0"));
            }
        }
        let (sae, sbe) = (elem_of(ssa.value(*sa).ty()), elem_of(ssa.value(*sb).ty()));
        if !is_scale(sae) || !is_scale(sbe) {
            return Err(String::from("scale operands must have f8 element types (E8M0FNU or E4M3FN)"));
        }
        let ok = (e8m0(sae) && e8m0(sbe))
            || ((is_f8(ae) || is_f6(ae)) && e8m0(sae) && is_f4(be) && e4m3(sbe))
            || (is_f4(ae) && e4m3(sae) && (is_f8(be) || is_f6(be)) && e8m0(sbe))
            || (is_f4(ae) && is_f4(be) && e4m3(sae) && e4m3(sbe));
        if !ok {
            return Err(format!("invalid combination of matrix and scale types: sourceA='{ae}', scaleA='{sae}', sourceB='{be}', scaleB='{sbe}'"));
        }
        Ok(())
    }
}

/// `amdgpu.mfma`（`MFMAOp::verify`）
pub struct Mfma;

type MfmaArgs<'f> = (
    &'f Attribute<'static>,
    &'f Attribute<'static>,
    &'f Attribute<'static>,
    &'f Option<Attribute<'static>>,
    &'f ValueId,
    &'f ValueId,
    &'f ValueId,
    &'f Option<Attribute<'static>>,
    &'f Option<Attribute<'static>>,
    &'f Option<Attribute<'static>>,
    &'f bool,
    &'f bool,
    &'f bool,
);

impl Constraint<MfmaArgs<'_>> for Mfma {
    fn check(_: &Context, ssa: &SsaCfg<'_>, _: OpId, (m, n, k, blocks, a, b, c, cbsz, abid, blgp, na, nb, nc): MfmaArgs<'_>) -> Result<(), String> {
        const WAVE: i64 = 64;
        let (at, bt, ct) = (ssa.value(*a).ty(), ssa.value(*b).ty(), ssa.value(*c).ty());
        let (mut src_len, mut src_elem) = (len(at), elem_of(at).clone());
        let (dst_len, dst_elem) = (len(ct), elem_of(ct));
        let small = |t: &Type<'_>| float_bits(t, 8) || float_bits(t, 6) || float_bits(t, 4);
        if small(&src_elem) {
            if !small(elem_of(bt)) {
                return Err(String::from("expected both source operands to have small-float elements if one does"));
            }
            if src_len != len(bt) {
                return Err(String::from("expected both small-float source vectors to have the same length"));
            }
        } else if at != bt {
            return Err(String::from("expected both non-small-float source operand types to match exactly"));
        }
        if int_bits(&src_elem, 32) {
            src_len *= 4;
            src_elem = Type::int(8);
        }
        if int_bits(&src_elem, 64) {
            src_len *= 8;
        }
        let (m, n, k) = (int(m).unwrap_or(0), int(n).unwrap_or(0), int(k).unwrap_or(0));
        let blocks = blocks.as_ref().and_then(int).unwrap_or(1);
        let want_src = m * k * blocks / WAVE;
        if src_len != want_src {
            return Err(format!("expected {want_src} source values for this operation but got {src_len}"));
        }
        let want_dst = m * n * blocks / WAVE;
        if dst_len != want_dst {
            return Err(format!("expected {want_dst} result values for this operation but got {dst_len}"));
        }
        let f64_ = is_kind(dst_elem, FloatKind::F64);
        if f64_ && blgp.as_ref().is_some_and(|b| case(b) != "none") {
            return Err(String::from("double-precision ops do not support permuting lanes of B"));
        }
        let cbsz = opt_int(cbsz);
        if f64_ && cbsz != 0 {
            return Err(String::from("double-precision ops do not support permuting lanes of A"));
        }
        if opt_int(abid) >= (1i64 << cbsz) {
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

type SparseMfmaArgs<'f> = (
    &'f Attribute<'static>,
    &'f Attribute<'static>,
    &'f Attribute<'static>,
    &'f ValueId,
    &'f ValueId,
    &'f ValueId,
    &'f ValueId,
    &'f Option<Attribute<'static>>,
    &'f Option<Attribute<'static>>,
);

impl Constraint<SparseMfmaArgs<'_>> for SparseMfma {
    fn check(_: &Context, ssa: &SsaCfg<'_>, _: OpId, (m, n, k, a, b, c, idx, cbsz, abid): SparseMfmaArgs<'_>) -> Result<(), String> {
        const WAVE: i64 = 64;
        let (at, bt, ct) = (ssa.value(*a).ty(), ssa.value(*b).ty(), ssa.value(*c).ty());
        let (se, de) = (elem_of(at), elem_of(bt));
        let (sl, dl, cl) = (len(at), len(bt), len(ct));
        if dl != 2 * sl {
            return Err(String::from("expected dense source operand to have exactly double the number of elements of the sparse source operand"));
        }
        if !(float_bits(se, 8) && float_bits(de, 8)) && se != de {
            return Err(String::from("expected source operands to have the same element type"));
        }
        let (m, n, k) = (int(m).unwrap_or(0), int(n).unwrap_or(0), int(k).unwrap_or(0));
        let src8 = float_bits(se, 8) || int_bits(se, 8);
        let gfx942_16 = !src8 && ((m == 16 && k == 32) || (m == 32 && k == 16));
        let gfx950_8 = src8 && ((m == 16 && k == 128) || (m == 32 && k == 64));
        let (cbsz, abid) = (opt_int(cbsz), opt_int(abid));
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
        let it = ssa.value(*idx).ty();
        if gfx950_8 {
            if !int_bits(it, 32) {
                return Err(format!("expected i32 sparse indices for this variant (no internal set structure), but got '{it}'"));
            }
        } else {
            let (elems, w) = if gfx942_16 { (4, 8) } else { (2, 16) };
            let ok = it.shaped().is_some_and(|s| s.kind == ShapedKind::Vector) && len(it) == elems && int_bits(elem_of(it), w);
            if !ok {
                return Err(format!("expected vector<{elems}xi{w}> sparse indices for this variant, but got '{it}'"));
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

type SparseWmmaArgs<'f> = (&'f Attribute<'static>, &'f Attribute<'static>, &'f Attribute<'static>, &'f ValueId, &'f ValueId, &'f ValueId, &'f bool);

impl Constraint<SparseWmmaArgs<'_>> for SparseWmma {
    fn check(_: &Context, ssa: &SsaCfg<'_>, _: OpId, (m, n, k, a, b, c, wave64): SparseWmmaArgs<'_>) -> Result<(), String> {
        let (at, bt, ct) = (ssa.value(*a).ty(), ssa.value(*b).ty(), ssa.value(*c).ty());
        let (se, de, ce) = (elem_of(at), elem_of(bt), elem_of(ct));
        let (sl, dl, cl) = (len(at), len(bt), len(ct));
        let (m, n, k) = (int(m).unwrap_or(0), int(n).unwrap_or(0), int(k).unwrap_or(0));
        if m != 16 || n != 16 {
            return Err(String::from("expected MxN to be exactly 16x16"));
        }
        let equal_ok = *wave64 && int_bits(se, 4) && int_bits(de, 4) && k == 32;
        if dl != 2 * sl && !equal_ok {
            return Err(String::from("expected dense source operand to have exactly double the number of elements of the sparse source operand"));
        }
        if equal_ok && dl != sl {
            return Err(String::from("expected dense source operand to have exactly the same the number of elements"));
        }
        if (is_int(ce) && !(is_int(se) && is_int(de))) || (is_float(ce) && !(is_float(se) && is_float(de))) {
            return Err(String::from("source operand and destination operands must all be either integer or float types"));
        }
        if !(float_bits(se, 8) && float_bits(de, 8)) && se != de {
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

impl Constraint<(&ValueId, &ValueId, &ValueId, &bool, &bool, &bool)> for Dot {
    fn check(_: &Context, ssa: &SsaCfg<'_>, _: OpId, (a, b, c, ua, ub, clamp): (&ValueId, &ValueId, &ValueId, &bool, &bool, &bool)) -> Result<(), String> {
        let (ae, be, dest) = (elem_of(ssa.value(*a).ty()), elem_of(ssa.value(*b).ty()), ssa.value(*c).ty());
        let (a8, b8, ai) = (float_bits(ae, 8), float_bits(be, 8), is_int(ae));
        if !(a8 && b8) && ae != be {
            return Err(String::from("expected source operands to have the same element type"));
        }
        let (f16, bf16, f32) = (Type::Float(FloatKind::F16), Type::Float(FloatKind::BF16), Type::Float(FloatKind::F32));
        if *ae == f16 {
            if *dest != f32 && *dest != f16 {
                return Err(String::from("expected f32 or f16 accumulator for f16 sources"));
            }
        } else if *ae == bf16 {
            if *dest != f32 && *dest != bf16 {
                return Err(String::from("expected f32 or bf16 accumulator for bf16 sources"));
            }
        } else if ai {
            if !int_bits(dest, 32) {
                return Err(String::from("expected i32 accumulator for integer sources"));
            }
        } else if a8 && *dest != f32 {
            return Err(String::from("expected f32 accumulator for fp8 sources"));
        }
        if (*ua || *ub) && !ai {
            return Err(String::from("unsignedA/unsignedB are only valid for integer source types"));
        }
        if int_bits(ae, 16) && ua != ub {
            return Err(String::from("mixed-sign dot is not supported for 16-bit integer sources"));
        }
        if *clamp && ((*ae == f16 && *dest == f16) || (*ae == bf16 && *dest == bf16) || a8) {
            return Err(String::from("clamp is not supported for this (source, accumulator) combination"));
        }
        Ok(())
    }
}

/// `amdgpu.dpp`（`DPPOp::verify`）
pub struct Dpp;

impl Constraint<(&Attribute<'static>, &Option<Attribute<'static>>)> for Dpp {
    fn check(_: &Context, _: &SsaCfg<'_>, _: OpId, (kind, arg): (&Attribute<'static>, &Option<Attribute<'static>>)) -> Result<(), String> {
        let kind = case(kind);
        match kind.as_str() {
            "quad_perm" => {
                let Some(Attribute::Array(xs)) = arg else { return Err(String::from("quad_perm attribute must have exactly 4 elements")) };
                if xs.len() != 4 {
                    return Err(String::from("quad_perm attribute must have exactly 4 elements"));
                }
                if xs.iter().any(|x| int(x).is_none_or(|n| !(0..=3).contains(&n))) {
                    return Err(String::from("Each element of quad_perm must be in the range [0, 3]"));
                }
            }
            "row_shl" | "row_shr" | "row_ror" => {
                let Some(a) = arg else { return Err(format!("Attribute '{kind}' value not specified")) };
                if int(a).is_some_and(|n| !(1..=15).contains(&(n as u32))) {
                    return Err(String::from("Attribute value must be between 1 and 15"));
                }
            }
            _ => {
                if arg.as_ref().is_some_and(|a| *a != Attribute::Unit) {
                    return Err(String::from("Expected unit attribute for permArgument, but found non-trivial argument"));
                }
            }
        }
        Ok(())
    }
}

/// `amdgpu.permlane_swap`（`PermlaneSwapOp::verify`）
pub struct PermlaneSwap;

impl Constraint<(&Attribute<'static>,)> for PermlaneSwap {
    fn check(_: &Context, _: &SsaCfg<'_>, _: OpId, (row,): (&Attribute<'static>,)) -> Result<(), String> {
        if !matches!(int(row), Some(16 | 32)) {
            return Err(String::from("row_length attribute must either be 16 or 32."));
        }
        Ok(())
    }
}

/// 最内维连续（上游 `areTrailingDimsContiguous(1)`：没有布局，或最内维步长为 1）
fn inner_contiguous(ty: &Type<'_>) -> bool {
    let Ok(m) = MemRefType::try_from(ty) else { return true };
    m.strides_and_offset().is_none_or(|(s, _)| s.last().is_none_or(|x| *x == 1))
}

/// `amdgpu.gather_to_lds`（`GatherToLDSOp::verify`）
pub struct GatherToLds;

impl Constraint<(&ValueId, &Vec<ValueId>, &ValueId, &Vec<ValueId>, &Type<'static>)> for GatherToLds {
    fn check(_: &Context, ssa: &SsaCfg<'_>, _: OpId, (src, si, dst, di, transfer): (&ValueId, &Vec<ValueId>, &ValueId, &Vec<ValueId>, &Type<'static>)) -> Result<(), String> {
        let (st, dt) = (ssa.value(*src).ty(), ssa.value(*dst).ty());
        index_count(st, "source", si.len())?;
        index_count(dt, "destination", di.len())?;
        if dt.dims().is_some_and(|d| !d.is_empty()) && !inner_contiguous(dt) {
            return Err(String::from("destination type inner most dim must be contiguous"));
        }
        if elem_of(st) != elem_of(dt) {
            return Err(String::from("source and destination element types must match"));
        }
        if ![8, 16, 32, 96, 128].contains(&transfer_bits(transfer)) {
            return Err(String::from("Transfering type size must be 8, 16, 32, 96 or 128 bits"));
        }
        if !space_is(st, Space::Global, true) && !space_is(st, Space::FatRawBuffer, false) {
            return Err(String::from("source memory address space must be global or fat raw buffer"));
        }
        if !space_is(dt, Space::Workgroup, false) {
            return Err(String::from("destination memory address space must be Workgroup"));
        }
        Ok(())
    }
}

/// `amdgpu.global_load_async_to_lds`（`GlobalLoadAsyncToLDSOp::verify`）
pub struct GlobalLoadAsyncToLds;

impl Constraint<(&ValueId, &Vec<ValueId>, &ValueId, &Vec<ValueId>, &Type<'static>)> for GlobalLoadAsyncToLds {
    fn check(_: &Context, ssa: &SsaCfg<'_>, _: OpId, (src, si, dst, di, transfer): (&ValueId, &Vec<ValueId>, &ValueId, &Vec<ValueId>, &Type<'static>)) -> Result<(), String> {
        let (st, dt) = (ssa.value(*src).ty(), ssa.value(*dst).ty());
        index_count(st, "source", si.len())?;
        index_count(dt, "destination", di.len())?;
        if elem_of(st) != elem_of(dt) {
            return Err(String::from("source and destination element types must match"));
        }
        if ![8, 32, 64, 128].contains(&transfer_bits(transfer)) {
            return Err(String::from("transfer type size must be 8, 32, 64, or 128 bits"));
        }
        if !space_is(st, Space::Global, false) {
            return Err(String::from("source memory address space must be global"));
        }
        if !space_is(dt, Space::Workgroup, false) {
            return Err(String::from("destination memory address space must be Workgroup"));
        }
        Ok(())
    }
}

/// `amdgpu.transpose_load`（`TransposeLoadOp::verify`）
pub struct TransposeLoad;

impl Constraint<(&ValueId, &Vec<ValueId>, &Type<'static>)> for TransposeLoad {
    fn check(_: &Context, ssa: &SsaCfg<'_>, _: OpId, (src, si, result): (&ValueId, &Vec<ValueId>, &Type<'static>)) -> Result<(), String> {
        let st = ssa.value(*src).ty();
        index_count(st, "source", si.len())?;
        if !space_is(st, Space::Workgroup, false) {
            return Err(String::from("source memory address space must be Workgroup"));
        }
        let (n, w) = (len(result), bits(result));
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

impl Constraint<(&ValueId, &Vec<ValueId>, &Type<'static>)> for GlobalTransposeLoad {
    fn check(_: &Context, ssa: &SsaCfg<'_>, _: OpId, (src, si, result): (&ValueId, &Vec<ValueId>, &Type<'static>)) -> Result<(), String> {
        let st = ssa.value(*src).ty();
        index_count(st, "source", si.len())?;
        if !space_is(st, Space::Global, false) {
            return Err(String::from("source memory address space must be Global"));
        }
        let (n, w) = (len(result), bits(result));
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

impl Constraint<(&ValueId, &Vec<ValueId>, &ValueId, &Vec<ValueId>)> for DmaBase {
    fn check(_: &Context, ssa: &SsaCfg<'_>, _: OpId, (global, gi, lds, li): (&ValueId, &Vec<ValueId>, &ValueId, &Vec<ValueId>)) -> Result<(), String> {
        let (gt, lt) = (ssa.value(*global).ty(), ssa.value(*lds).ty());
        index_count(gt, "global", gi.len())?;
        index_count(lt, "lds", li.len())?;
        if !space_is(lt, Space::Workgroup, false) {
            return Err(String::from("lds memref must have workgroup address space attribute."));
        }
        if !space_is(gt, Space::Global, false) {
            return Err(String::from("global memref must have global address space attribute."));
        }
        let w = bits(lt);
        if ![8, 16, 32, 64].contains(&w) {
            return Err(format!("element type must be 1, 2, 4, or 8 bytes long but type was {w} bits long."));
        }
        Ok(())
    }
}

/// 方言类型的类型参数（`!amdgpu.tdm_base<i32>`、`!amdgpu.tdm_gather_base<i32, i16>`），按打印出的文字取 `<..>` 里逗号分开的各项
fn type_params(t: &Type<'_>) -> Vec<Type<'static>> {
    if t.extended().is_none() {
        return Vec::new();
    }
    let s = t.to_string();
    let (Some(i), Some(j)) = (s.find('<'), s.rfind('>')) else { return Vec::new() };
    if i >= j {
        return Vec::new();
    }
    s[i + 1..j].split(',').map(str::trim).filter(|x| !x.is_empty()).map(Cursor::fixed_type).collect()
}

/// 稠密数组属性的值
fn dense(a: &Attribute<'_>) -> Vec<i64> {
    a.dense_values().unwrap_or_default()
}

/// `make_dma_descriptor` / `make_gather_dma_descriptor`（`verifyDescriptorOp`）
pub struct DmaDescriptor;

type DescArgs<'f> = (
    &'f ValueId,
    &'f Attribute<'static>,
    &'f Attribute<'static>,
    &'f Attribute<'static>,
    &'f Option<ValueId>,
    &'f Option<ValueId>,
    &'f Option<ValueId>,
    &'f Vec<ValueId>,
);

impl Constraint<DescArgs<'_>> for DmaDescriptor {
    fn check(_: &Context, ssa: &SsaCfg<'_>, _: OpId, (base, gsizes, gstrides, ssizes, wg_mask, early, barrier, bidx): DescArgs<'_>) -> Result<(), String> {
        let (gsizes, gstrides, ssizes) = (dense(gsizes), dense(gstrides), dense(ssizes));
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
        let w = type_params(ssa.value(*base).ty()).first().map_or(0, bits);
        if ![8, 16, 32, 64].contains(&w) {
            return Err(format!("element type width must be 1, 2, 4 or 8 bytes, but was {w} bits long"));
        }
        if barrier.is_none() && !bidx.is_empty() {
            return Err(String::from("atomic barrier indices require an atomic barrier address"));
        }
        if let Some(b) = barrier {
            let bt = ssa.value(*b).ty();
            index_count(bt, "atomic barrier", bidx.len())?;
            if !space_is(bt, Space::Workgroup, false) {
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

impl Constraint<(&ValueId, &ValueId, &Attribute<'static>)> for GatherDmaDescriptor {
    fn check(_: &Context, ssa: &SsaCfg<'_>, _: OpId, (base, indices, gsizes): (&ValueId, &ValueId, &Attribute<'static>)) -> Result<(), String> {
        if dense(gsizes).len() > 2 {
            return Err(String::from("tensor and tile must be at most of rank two in gather mode."));
        }
        let idx = type_params(ssa.value(*base).ty()).get(1).cloned();
        if idx.as_ref() != Some(elem_of(ssa.value(*indices).ty())) {
            return Err(String::from("indices' element type must match base's element type."));
        }
        Ok(())
    }
}

/// `ds_barrier_*`（`verifyDsBarrierOpCommon`）
pub struct DsBarrier;

impl Constraint<(&ValueId, &Vec<ValueId>)> for DsBarrier {
    fn check(_: &Context, ssa: &SsaCfg<'_>, _: OpId, (base, indices): (&ValueId, &Vec<ValueId>)) -> Result<(), String> {
        let t = ssa.value(*base).ty();
        index_count(t, "barrier", indices.len())?;
        if !space_is(t, Space::Workgroup, false) {
            return Err(String::from("barrier must be in workgroup (LDS) memory"));
        }
        Ok(())
    }
}

/// `amdgpu.global_prefetch`（`GlobalPrefetchOp::verify`）
pub struct GlobalPrefetch;

impl Constraint<(&ValueId, &Vec<ValueId>, &Attribute<'static>, &Attribute<'static>, &bool)> for GlobalPrefetch {
    fn check(
        _: &Context,
        ssa: &SsaCfg<'_>,
        _: OpId,
        (src, indices, hint, scope, speculative): (&ValueId, &Vec<ValueId>, &Attribute<'static>, &Attribute<'static>, &bool),
    ) -> Result<(), String> {
        let t = ssa.value(*src).ty();
        index_count(t, "source", indices.len())?;
        if MemRefType::try_from(t).ok().and_then(|m| m.memory_space().cloned()).is_none() {
            return Err(String::from("the source must have address space attribute"));
        }
        if !space_is(t, Space::Global, false) {
            return Err(String::from("the source must reside in global address space"));
        }
        let (hint, scope) = (case(hint), case(scope));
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
    fn holds(ty: &Type<'_>) -> bool {
        ty.extended().is_some_and(|e| &*e.name == "amdgpu.ds_barrier_state")
    }

    fn summary() -> String {
        String::from("State of an in-LDS barrier.")
    }
}

/// `AMDGPU_TDMBaseType`：`!amdgpu.tdm_base`
#[allow(non_camel_case_types)]
pub struct AMDGPU_TDMBaseType;

impl crate::TypeConstraint for AMDGPU_TDMBaseType {
    fn holds(ty: &Type<'_>) -> bool {
        ty.extended().is_some_and(|e| &*e.name == "amdgpu.tdm_base")
    }

    fn summary() -> String {
        String::from("Pair of base addresses that move data between LDS and global storage.")
    }
}

/// `AMDGPU_TDMGatherBaseType`：`!amdgpu.tdm_gather_base`
#[allow(non_camel_case_types)]
pub struct AMDGPU_TDMGatherBaseType;

impl crate::TypeConstraint for AMDGPU_TDMGatherBaseType {
    fn holds(ty: &Type<'_>) -> bool {
        ty.extended().is_some_and(|e| &*e.name == "amdgpu.tdm_gather_base")
    }

    fn summary() -> String {
        String::from("Pair of base addresses that move data between LDS and global storage.")
    }
}

/// `AMDGPU_TDMDescriptorType`：`!amdgpu.tdm_descriptor`
#[allow(non_camel_case_types)]
pub struct AMDGPU_TDMDescriptorType;

impl crate::TypeConstraint for AMDGPU_TDMDescriptorType {
    fn holds(ty: &Type<'_>) -> bool {
        ty.extended().is_some_and(|e| &*e.name == "amdgpu.tdm_descriptor")
    }

    fn summary() -> String {
        String::from("Descriptors used in tensor store/load operations.")
    }
}

/// 整数或浮点
fn int_or_float(t: &Type<'_>) -> bool {
    is_int(t) || is_float(t)
}

/// `AnyIntegerOrFloat`：无符号性整数或浮点
fn signless_int_or_float(t: &Type<'_>) -> bool {
    matches!(t, Type::Integer { signedness: mlircontext::Signedness::Signless, .. }) || is_float(t)
}

/// 秩为 1 的定长 vector，元素满足 `elem`
fn fixed_1d(t: &Type<'_>, elem: impl Fn(&Type<'_>) -> bool) -> bool {
    t.shaped().is_some_and(|s| s.kind == ShapedKind::Vector && s.shape.as_ref().is_some_and(|d| d.len() == 1 && !matches!(d[0], Dim::Scalable(_))) && elem(&s.elem))
}

/// `AnyIntegerOrFloatOr1DVector`
#[allow(non_camel_case_types)]
pub struct AnyIntegerOrFloatOr1DVector;

impl crate::TypeConstraint for AnyIntegerOrFloatOr1DVector {
    fn holds(ty: &Type<'_>) -> bool {
        signless_int_or_float(ty) || fixed_1d(ty, signless_int_or_float)
    }

    fn summary() -> String {
        String::from("Integer or Float or fixed-length vector of Integer or Float values of ranks 1")
    }
}

/// `AMDGPU_IntOrFloatOr1DVectorWidthLeq64`
#[allow(non_camel_case_types)]
pub struct AMDGPU_IntOrFloatOr1DVectorWidthLeq64;

impl crate::TypeConstraint for AMDGPU_IntOrFloatOr1DVectorWidthLeq64 {
    fn holds(ty: &Type<'_>) -> bool {
        let leq64 = |t: &Type<'_>| int_or_float(t) && bits(t) <= 64;
        leq64(ty) || fixed_1d(ty, leq64)
    }

    fn summary() -> String {
        String::from("integer or float with element bitwidth <= 64 or fixed-length vector of integer or float with element bitwidth <= 64 values of ranks 1")
    }
}

/// `VectorOfMinMaxLengthAndType<MIN, MAX, [T]>`：秩为 1、元素个数在 [MIN, MAX] 的 vector
#[allow(non_camel_case_types)]
pub struct VectorOfMinMaxLengthAndType<const MIN: i64, const MAX: i64, T>(core::marker::PhantomData<T>);

impl<const MIN: i64, const MAX: i64, T: crate::TypeConstraint> crate::TypeConstraint for VectorOfMinMaxLengthAndType<MIN, MAX, T> {
    fn holds(ty: &Type<'_>) -> bool {
        ty.shaped().is_some_and(|s| s.kind == ShapedKind::Vector && s.shape.as_ref().is_some_and(|d| d.len() == 1) && (MIN..=MAX).contains(&len(ty)) && T::holds(&s.elem))
    }

    fn summary() -> String {
        format!("vector of {} values of at least length {MIN} of at most length {MAX}", T::summary())
    }
}

/// `ROCDL_SchedGroupMaskAttr`（`amdgpu.sched_barrier` 的 `opts`）：`#rocdl<sched_group_mask ..>` / `#amdgpu<sched_barrier_opt ..>`
#[allow(non_camel_case_types)]
pub struct ROCDL_SchedGroupMaskAttr;

impl crate::AttrConstraint for ROCDL_SchedGroupMaskAttr {
    fn holds(a: &Attribute<'_>) -> bool {
        let Attribute::Extended { ext, .. } = a else { return false };
        let inner = ext.inner().unwrap_or("");
        ext.name.ends_with("sched_group_mask") || ext.name.ends_with("sched_barrier_opt") || inner.starts_with("sched_group_mask") || inner.starts_with("sched_barrier_opt")
    }

    fn summary() -> String {
        String::from("instruction type mask for scheduling barriers")
    }
}
