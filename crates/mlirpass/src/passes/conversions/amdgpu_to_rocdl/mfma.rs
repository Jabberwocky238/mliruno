//! 矩阵乘：`amdgpu.mfma`、`scaled_mfma`、`sparse_mfma` → `rocdl.mfma.*` / `mfma.scale.*` / `smfmac.*`

use crate::consts::IrBuild;
use mlircontext::At;
use alloc::boxed::Box;
use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

use mlircontext::{Attr, AttrData, TypeData, FloatKind, OpId, Sym, Ty, ValueId};
use mlirformat::dialects::{amdgpu, llvm, rocdl};

use super::{I32, bitcast, i32_attr, int, make};
use crate::passes::conversions::{Cast, LlvmTypes};
use crate::{Chipset, Rewriter, Rule, RuleTable};

pub(super) fn register(t: &mut RuleTable, types: LlvmTypes, chipset: Chipset) {
    t.add(Mfma(types, chipset)).add(ScaledMfma(types, chipset)).add(SparseMfma(types, chipset));
}

const GFX908: Chipset = Chipset::new(9, 0, 8);
const GFX90A: Chipset = Chipset::new(9, 0, 0xa);
const GFX942: Chipset = Chipset::new(9, 4, 2);
const GFX950: Chipset = Chipset::new(9, 5, 0);

/// 元素类型（标量就是自己）
fn elem(t: Ty) -> Ty {
    use IntoStatic;
    t.element_type().clone().into_static()
}

fn is(t: Ty, k: FloatKind) -> bool {
    matches!(t, TypeData::Float(x) if *x == k)
}

fn ocp_fp8(c: Chipset) -> bool {
    (c.major == 9 && c.minor >= 5) || c.major >= 12
}

/// `_bf8` 指令的 E5M2 变体（MLIR `typeIsExpectedBf8ForChipset`）
fn bf8(c: Chipset, t: Ty) -> bool {
    (c == GFX942 && is(t, FloatKind::F8E5M2FNUZ)) || (ocp_fp8(c) && is(t, FloatKind::F8E5M2))
}

/// `_fp8` 指令的 E4M3 变体（MLIR `typeIsExpectedFp8ForChipset`）
fn fp8(c: Chipset, t: Ty) -> bool {
    (c == GFX942 && is(t, FloatKind::F8E4M3FNUZ)) || (ocp_fp8(c) && is(t, FloatKind::F8E4M3FN))
}

/// `#rocdl<mnemonic value>` 形式的枚举属性
fn rocdl_enum(mnemonic: &str, value: &str) -> Attr {
    let ext = Extended { name: Str::from("rocdl"), body: Some(Str::from(format!("<{mnemonic} {value}>"))), params: Vec::new() };
    AttrData::Extended { ext: Box::new(ext), ty: None }
}

/// 方言枚举属性的取值名（`#rocdl<mfma_perm_b none>` → `none`）
fn enum_case(a: &Option<Attr>) -> String {
    match a {
        Some(AttrData::Extended { ext, .. }) => {
            let b = ext.body.as_deref().unwrap_or("").trim_matches(|c| c == '<' || c == '>');
            String::from(b.rsplit(' ').next().unwrap_or("none"))
        }
        _ => String::from("none"),
    }
}

const PERM_B: [&str; 8] = ["none", "bcast_first_32", "bcast_second_32", "rotate_16_right", "bcast_first_16", "bcast_second_16", "bcast_third_16", "bcast_fourth_16"];

/// MFMA 内建名（MLIR `mfmaOpToIntrinsic`）
#[allow(clippy::too_many_arguments)]
fn mfma_name(c: Chipset, m: i64, n: i64, k: i64, b: i64, a: Ty, bt: Ty, d: Ty, reduce: bool) -> Option<&'static str> {
    let is_ = |mm, nn, kk, bb| m == mm && n == nn && k == kk && b == bb;
    if is(a, FloatKind::F32) && is(d, FloatKind::F32) {
        if reduce && c >= GFX942 {
            if is_(32, 32, 4, 1) { return Some("rocdl.mfma.f32.32x32x4.xf32"); }
            if is_(16, 16, 8, 1) { return Some("rocdl.mfma.f32.16x16x8.xf32"); }
        }
        if is_(32, 32, 1, 2) { return Some("rocdl.mfma.f32.32x32x1f32"); }
        if is_(16, 16, 1, 4) { return Some("rocdl.mfma.f32.16x16x1f32"); }
        if is_(4, 4, 1, 16) { return Some("rocdl.mfma.f32.4x4x1f32"); }
        if is_(32, 32, 2, 1) { return Some("rocdl.mfma.f32.32x32x2f32"); }
        if is_(16, 16, 4, 1) { return Some("rocdl.mfma.f32.16x16x4f32"); }
    }
    if is(a, FloatKind::F16) && is(d, FloatKind::F32) {
        if c >= GFX950 {
            if is_(32, 32, 16, 1) { return Some("rocdl.mfma.f32.32x32x16.f16"); }
            if is_(16, 16, 32, 1) { return Some("rocdl.mfma.f32.16x16x32.f16"); }
        }
        if is_(32, 32, 4, 2) { return Some("rocdl.mfma.f32.32x32x4f16"); }
        if is_(16, 16, 4, 4) { return Some("rocdl.mfma.f32.16x16x4f16"); }
        if is_(4, 4, 4, 16) { return Some("rocdl.mfma.f32.4x4x4f16"); }
        if is_(32, 32, 8, 1) { return Some("rocdl.mfma.f32.32x32x8f16"); }
        if is_(16, 16, 16, 1) { return Some("rocdl.mfma.f32.16x16x16f16"); }
    }
    if is(a, FloatKind::BF16) && is(d, FloatKind::F32) {
        if c >= GFX950 {
            if is_(32, 32, 16, 1) { return Some("rocdl.mfma.f32.32x32x16.bf16"); }
            if is_(16, 16, 32, 1) { return Some("rocdl.mfma.f32.16x16x32.bf16"); }
        }
        if c >= GFX90A {
            if is_(32, 32, 4, 2) { return Some("rocdl.mfma.f32.32x32x4bf16.1k"); }
            if is_(16, 16, 4, 4) { return Some("rocdl.mfma.f32.16x16x4bf16.1k"); }
            if is_(4, 4, 4, 16) { return Some("rocdl.mfma.f32.4x4x4bf16.1k"); }
            if is_(32, 32, 8, 1) { return Some("rocdl.mfma.f32.32x32x8bf16.1k"); }
            if is_(16, 16, 16, 1) { return Some("rocdl.mfma.f32.16x16x16bf16.1k"); }
        }
        if is_(32, 32, 2, 2) { return Some("rocdl.mfma.f32.32x32x2bf16"); }
        if is_(16, 16, 2, 4) { return Some("rocdl.mfma.f32.16x16x2bf16"); }
        if is_(4, 4, 2, 16) { return Some("rocdl.mfma.f32.4x4x2bf16"); }
        if is_(32, 32, 4, 1) { return Some("rocdl.mfma.f32.32x32x4bf16"); }
        if is_(16, 16, 8, 1) { return Some("rocdl.mfma.f32.16x16x8bf16"); }
    }
    if a.is_int(8) && d.is_int(32) {
        if c >= GFX950 {
            if is_(32, 32, 32, 1) { return Some("rocdl.mfma.i32.32x32x32.i8"); }
            if is_(16, 16, 64, 1) { return Some("rocdl.mfma.i32.16x16x64.i8"); }
        }
        if is_(32, 32, 4, 2) { return Some("rocdl.mfma.i32.32x32x4i8"); }
        if is_(16, 16, 4, 4) { return Some("rocdl.mfma.i32.16x16x4i8"); }
        if is_(4, 4, 4, 16) { return Some("rocdl.mfma.i32.4x4x4i8"); }
        if is_(32, 32, 8, 1) { return Some("rocdl.mfma.i32.32x32x8i8"); }
        if is_(16, 16, 16, 1) { return Some("rocdl.mfma.i32.16x16x16i8"); }
        if is_(32, 32, 16, 1) && c >= GFX942 { return Some("rocdl.mfma.i32.32x32x16.i8"); }
        if is_(16, 16, 32, 1) && c >= GFX942 { return Some("rocdl.mfma.i32.16x16x32.i8"); }
    }
    if is(a, FloatKind::F64) && is(d, FloatKind::F64) && c >= GFX90A {
        if is_(16, 16, 4, 1) { return Some("rocdl.mfma.f64.16x16x4f64"); }
        if is_(4, 4, 4, 4) { return Some("rocdl.mfma.f64.4x4x4f64"); }
    }
    if is(d, FloatKind::F32) && bf8(c, a) {
        if is_(16, 16, 32, 1) {
            if bf8(c, bt) { return Some("rocdl.mfma.f32.16x16x32.bf8.bf8"); }
            if fp8(c, bt) { return Some("rocdl.mfma.f32.16x16x32.bf8.fp8"); }
        }
        if is_(32, 32, 16, 1) {
            if bf8(c, bt) { return Some("rocdl.mfma.f32.32x32x16.bf8.bf8"); }
            if fp8(c, bt) { return Some("rocdl.mfma.f32.32x32x16.bf8.fp8"); }
        }
    }
    if is(d, FloatKind::F32) && fp8(c, a) {
        if is_(16, 16, 32, 1) {
            if bf8(c, bt) { return Some("rocdl.mfma.f32.16x16x32.fp8.bf8"); }
            if fp8(c, bt) { return Some("rocdl.mfma.f32.16x16x32.fp8.fp8"); }
        }
        if is_(32, 32, 16, 1) {
            if bf8(c, bt) { return Some("rocdl.mfma.f32.32x32x16.fp8.bf8"); }
            if fp8(c, bt) { return Some("rocdl.mfma.f32.32x32x16.fp8.fp8"); }
        }
    }
    None
}

/// 小浮点的矩阵格式名（MLIR `smallFloatTypeToMatrixFormat`）
fn matrix_format(t: Ty) -> Option<&'static str> {
    match t {
        TypeData::Float(FloatKind::F8E4M3FN) => Some("fp8_e4m3"),
        TypeData::Float(FloatKind::F8E5M2) => Some("fp8_e5m2"),
        TypeData::Float(FloatKind::F6E2M3FN) => Some("fp6_e2m3"),
        TypeData::Float(FloatKind::F6E3M2FN) => Some("fp6_e3m2"),
        TypeData::Float(FloatKind::F4E2M1FN) => Some("fp4_e2m1"),
        _ => None,
    }
}

/// 带缩放的 MFMA：内建名与 A、B 的矩阵格式（MLIR `mfmaOpToScaledIntrinsic`）
#[allow(clippy::too_many_arguments)]
fn scaled_name(c: Chipset, m: i64, n: i64, k: i64, b: i64, a: Ty, bt: Ty, d: Ty) -> Option<(&'static str, &'static str, &'static str)> {
    if c < GFX950 || !is(d, FloatKind::F32) {
        return None;
    }
    let (fa, fb) = (matrix_format(a)?, matrix_format(bt)?);
    match (m, n, k, b) {
        (32, 32, 64, 1) => Some(("rocdl.mfma.scale.f32.32x32x64.f8f6f4", fa, fb)),
        (16, 16, 128, 1) => Some(("rocdl.mfma.scale.f32.16x16x128.f8f6f4", fa, fb)),
        _ => None,
    }
}

/// 小浮点向量操作数打包（MLIR `packSmallFloatVectorOperand`）：bf16 不允许时转 i16，
/// ≤ 8 个 i8 转成整数，更窄 / 更多的转成 i32 向量
fn pack_small(rw: &mut Rewriter<'_, '_>, op: OpId, v: ValueId, allow_bf16: bool) -> ValueId {
    let t = rw.ty_of(v);
    if t.shaped().is_none() {
        return v;
    }
    let n = t.element_count().unwrap_or(0) as i64;
    let e = t.element_type().clone();
    if is(&e, FloatKind::BF16) && !allow_bf16 {
        return bitcast(rw, op, v, Type::vector(&[n], &[], int(16)));
    }
    if e.is_int(8) && n <= 8 {
        return bitcast(rw, op, v, int((n * 8) as u32));
    }
    if let TypeData::Integer { width, .. } = e
        && width <= 8
    {
        let words = (n * i64::from(width) + 31) / 32;
        return bitcast(rw, op, v, Type::vector(&[words], &[], I32));
    }
    v
}

/// 按名字建 `rocdl.mfma.*`
#[allow(clippy::too_many_arguments)]
fn build_mfma(rw: &mut Rewriter<'_, '_>, op: OpId, name: &str, a: ValueId, b: ValueId, c: ValueId, cbsz: Attr, abid: Attr, blgp: Attr, res: Ty) -> Option<ValueId> {
    Some(match name {
        "rocdl.mfma.f32.16x16x16bf16.1k" => make(rw, op, &rocdl::MfmaF3216x16x16bf161kOp { a, b, c, cbsz, abid, blgp, res: rw.ssa().cfg().interners().legacy_ty(&res), ..Default::default() }),
        "rocdl.mfma.f32.16x16x16f16" => make(rw, op, &rocdl::MfmaF3216x16x16f16Op { a, b, c, cbsz, abid, blgp, res: rw.ssa().cfg().interners().legacy_ty(&res), ..Default::default() }),
        "rocdl.mfma.f32.16x16x1f32" => make(rw, op, &rocdl::MfmaF3216x16x1f32Op { a, b, c, cbsz, abid, blgp, res: rw.ssa().cfg().interners().legacy_ty(&res), ..Default::default() }),
        "rocdl.mfma.f32.16x16x2bf16" => make(rw, op, &rocdl::MfmaF3216x16x2bf16Op { a, b, c, cbsz, abid, blgp, res: rw.ssa().cfg().interners().legacy_ty(&res), ..Default::default() }),
        "rocdl.mfma.f32.16x16x32.bf16" => make(rw, op, &rocdl::MfmaF3216x16x32Bf16Op { a, b, c, cbsz, abid, blgp, res: rw.ssa().cfg().interners().legacy_ty(&res), ..Default::default() }),
        "rocdl.mfma.f32.16x16x32.bf8.bf8" => make(rw, op, &rocdl::MfmaF3216x16x32Bf8Bf8Op { a, b, c, cbsz, abid, blgp, res: rw.ssa().cfg().interners().legacy_ty(&res), ..Default::default() }),
        "rocdl.mfma.f32.16x16x32.bf8.fp8" => make(rw, op, &rocdl::MfmaF3216x16x32Bf8Fp8Op { a, b, c, cbsz, abid, blgp, res: rw.ssa().cfg().interners().legacy_ty(&res), ..Default::default() }),
        "rocdl.mfma.f32.16x16x32.f16" => make(rw, op, &rocdl::MfmaF3216x16x32F16Op { a, b, c, cbsz, abid, blgp, res: rw.ssa().cfg().interners().legacy_ty(&res), ..Default::default() }),
        "rocdl.mfma.f32.16x16x32.fp8.bf8" => make(rw, op, &rocdl::MfmaF3216x16x32Fp8Bf8Op { a, b, c, cbsz, abid, blgp, res: rw.ssa().cfg().interners().legacy_ty(&res), ..Default::default() }),
        "rocdl.mfma.f32.16x16x32.fp8.fp8" => make(rw, op, &rocdl::MfmaF3216x16x32Fp8Fp8Op { a, b, c, cbsz, abid, blgp, res: rw.ssa().cfg().interners().legacy_ty(&res), ..Default::default() }),
        "rocdl.mfma.f32.16x16x4bf16.1k" => make(rw, op, &rocdl::MfmaF3216x16x4bf161kOp { a, b, c, cbsz, abid, blgp, res: rw.ssa().cfg().interners().legacy_ty(&res), ..Default::default() }),
        "rocdl.mfma.f32.16x16x4f16" => make(rw, op, &rocdl::MfmaF3216x16x4f16Op { a, b, c, cbsz, abid, blgp, res: rw.ssa().cfg().interners().legacy_ty(&res), ..Default::default() }),
        "rocdl.mfma.f32.16x16x4f32" => make(rw, op, &rocdl::MfmaF3216x16x4f32Op { a, b, c, cbsz, abid, blgp, res: rw.ssa().cfg().interners().legacy_ty(&res), ..Default::default() }),
        "rocdl.mfma.f32.16x16x8.xf32" => make(rw, op, &rocdl::MfmaF3216x16x8Xf32Op { a, b, c, cbsz, abid, blgp, res: rw.ssa().cfg().interners().legacy_ty(&res), ..Default::default() }),
        "rocdl.mfma.f32.16x16x8bf16" => make(rw, op, &rocdl::MfmaF3216x16x8bf16Op { a, b, c, cbsz, abid, blgp, res: rw.ssa().cfg().interners().legacy_ty(&res), ..Default::default() }),
        "rocdl.mfma.f32.32x32x16.bf16" => make(rw, op, &rocdl::MfmaF3232x32x16Bf16Op { a, b, c, cbsz, abid, blgp, res: rw.ssa().cfg().interners().legacy_ty(&res), ..Default::default() }),
        "rocdl.mfma.f32.32x32x16.bf8.bf8" => make(rw, op, &rocdl::MfmaF3232x32x16Bf8Bf8Op { a, b, c, cbsz, abid, blgp, res: rw.ssa().cfg().interners().legacy_ty(&res), ..Default::default() }),
        "rocdl.mfma.f32.32x32x16.bf8.fp8" => make(rw, op, &rocdl::MfmaF3232x32x16Bf8Fp8Op { a, b, c, cbsz, abid, blgp, res: rw.ssa().cfg().interners().legacy_ty(&res), ..Default::default() }),
        "rocdl.mfma.f32.32x32x16.f16" => make(rw, op, &rocdl::MfmaF3232x32x16F16Op { a, b, c, cbsz, abid, blgp, res: rw.ssa().cfg().interners().legacy_ty(&res), ..Default::default() }),
        "rocdl.mfma.f32.32x32x16.fp8.bf8" => make(rw, op, &rocdl::MfmaF3232x32x16Fp8Bf8Op { a, b, c, cbsz, abid, blgp, res: rw.ssa().cfg().interners().legacy_ty(&res), ..Default::default() }),
        "rocdl.mfma.f32.32x32x16.fp8.fp8" => make(rw, op, &rocdl::MfmaF3232x32x16Fp8Fp8Op { a, b, c, cbsz, abid, blgp, res: rw.ssa().cfg().interners().legacy_ty(&res), ..Default::default() }),
        "rocdl.mfma.f32.32x32x1f32" => make(rw, op, &rocdl::MfmaF3232x32x1f32Op { a, b, c, cbsz, abid, blgp, res: rw.ssa().cfg().interners().legacy_ty(&res), ..Default::default() }),
        "rocdl.mfma.f32.32x32x2bf16" => make(rw, op, &rocdl::MfmaF3232x32x2bf16Op { a, b, c, cbsz, abid, blgp, res: rw.ssa().cfg().interners().legacy_ty(&res), ..Default::default() }),
        "rocdl.mfma.f32.32x32x2f32" => make(rw, op, &rocdl::MfmaF3232x32x2f32Op { a, b, c, cbsz, abid, blgp, res: rw.ssa().cfg().interners().legacy_ty(&res), ..Default::default() }),
        "rocdl.mfma.f32.32x32x4.xf32" => make(rw, op, &rocdl::MfmaF3232x32x4Xf32Op { a, b, c, cbsz, abid, blgp, res: rw.ssa().cfg().interners().legacy_ty(&res), ..Default::default() }),
        "rocdl.mfma.f32.32x32x4bf16" => make(rw, op, &rocdl::MfmaF3232x32x4bf16Op { a, b, c, cbsz, abid, blgp, res: rw.ssa().cfg().interners().legacy_ty(&res), ..Default::default() }),
        "rocdl.mfma.f32.32x32x4bf16.1k" => make(rw, op, &rocdl::MfmaF3232x32x4bf161kOp { a, b, c, cbsz, abid, blgp, res: rw.ssa().cfg().interners().legacy_ty(&res), ..Default::default() }),
        "rocdl.mfma.f32.32x32x4f16" => make(rw, op, &rocdl::MfmaF3232x32x4f16Op { a, b, c, cbsz, abid, blgp, res: rw.ssa().cfg().interners().legacy_ty(&res), ..Default::default() }),
        "rocdl.mfma.f32.32x32x8bf16.1k" => make(rw, op, &rocdl::MfmaF3232x32x8bf161kOp { a, b, c, cbsz, abid, blgp, res: rw.ssa().cfg().interners().legacy_ty(&res), ..Default::default() }),
        "rocdl.mfma.f32.32x32x8f16" => make(rw, op, &rocdl::MfmaF3232x32x8f16Op { a, b, c, cbsz, abid, blgp, res: rw.ssa().cfg().interners().legacy_ty(&res), ..Default::default() }),
        "rocdl.mfma.f32.4x4x1f32" => make(rw, op, &rocdl::MfmaF324x4x1f32Op { a, b, c, cbsz, abid, blgp, res: rw.ssa().cfg().interners().legacy_ty(&res), ..Default::default() }),
        "rocdl.mfma.f32.4x4x2bf16" => make(rw, op, &rocdl::MfmaF324x4x2bf16Op { a, b, c, cbsz, abid, blgp, res: rw.ssa().cfg().interners().legacy_ty(&res), ..Default::default() }),
        "rocdl.mfma.f32.4x4x4bf16.1k" => make(rw, op, &rocdl::MfmaF324x4x4bf161kOp { a, b, c, cbsz, abid, blgp, res: rw.ssa().cfg().interners().legacy_ty(&res), ..Default::default() }),
        "rocdl.mfma.f32.4x4x4f16" => make(rw, op, &rocdl::MfmaF324x4x4f16Op { a, b, c, cbsz, abid, blgp, res: rw.ssa().cfg().interners().legacy_ty(&res), ..Default::default() }),
        "rocdl.mfma.f64.16x16x4f64" => make(rw, op, &rocdl::MfmaF6416x16x4f64Op { a, b, c, cbsz, abid, blgp, res: rw.ssa().cfg().interners().legacy_ty(&res), ..Default::default() }),
        "rocdl.mfma.f64.4x4x4f64" => make(rw, op, &rocdl::MfmaF644x4x4f64Op { a, b, c, cbsz, abid, blgp, res: rw.ssa().cfg().interners().legacy_ty(&res), ..Default::default() }),
        "rocdl.mfma.i32.16x16x16i8" => make(rw, op, &rocdl::MfmaI3216x16x16i8Op { a, b, c, cbsz, abid, blgp, res: rw.ssa().cfg().interners().legacy_ty(&res), ..Default::default() }),
        "rocdl.mfma.i32.16x16x32.i8" => make(rw, op, &rocdl::MfmaI3216x16x32I8Op { a, b, c, cbsz, abid, blgp, res: rw.ssa().cfg().interners().legacy_ty(&res), ..Default::default() }),
        "rocdl.mfma.i32.16x16x4i8" => make(rw, op, &rocdl::MfmaI3216x16x4i8Op { a, b, c, cbsz, abid, blgp, res: rw.ssa().cfg().interners().legacy_ty(&res), ..Default::default() }),
        "rocdl.mfma.i32.16x16x64.i8" => make(rw, op, &rocdl::MfmaI3216x16x64I8Op { a, b, c, cbsz, abid, blgp, res: rw.ssa().cfg().interners().legacy_ty(&res), ..Default::default() }),
        "rocdl.mfma.i32.32x32x16.i8" => make(rw, op, &rocdl::MfmaI3232x32x16I8Op { a, b, c, cbsz, abid, blgp, res: rw.ssa().cfg().interners().legacy_ty(&res), ..Default::default() }),
        "rocdl.mfma.i32.32x32x32.i8" => make(rw, op, &rocdl::MfmaI3232x32x32I8Op { a, b, c, cbsz, abid, blgp, res: rw.ssa().cfg().interners().legacy_ty(&res), ..Default::default() }),
        "rocdl.mfma.i32.32x32x4i8" => make(rw, op, &rocdl::MfmaI3232x32x4i8Op { a, b, c, cbsz, abid, blgp, res: rw.ssa().cfg().interners().legacy_ty(&res), ..Default::default() }),
        "rocdl.mfma.i32.32x32x8i8" => make(rw, op, &rocdl::MfmaI3232x32x8i8Op { a, b, c, cbsz, abid, blgp, res: rw.ssa().cfg().interners().legacy_ty(&res), ..Default::default() }),
        "rocdl.mfma.i32.4x4x4i8" => make(rw, op, &rocdl::MfmaI324x4x4i8Op { a, b, c, cbsz, abid, blgp, res: rw.ssa().cfg().interners().legacy_ty(&res), ..Default::default() }),
        _ => return None,
    })
}

/// 按名字建 `rocdl.smfmac.*`
#[allow(clippy::too_many_arguments)]
fn build_smfmac(rw: &mut Rewriter<'_, '_>, op: OpId, name: &str, a: ValueId, b: ValueId, c: ValueId, index: ValueId, cbsz: Attr, abid: Attr, res: Ty) -> Option<ValueId> {
    Some(match name {
        "rocdl.smfmac.f32.16x16x128.bf8.bf8" => make(rw, op, &rocdl::SmfmacF3216x16x128Bf8Bf8Op { a, b, c, index, cbsz, abid, res: rw.ssa().cfg().interners().legacy_ty(&res), ..Default::default() }),
        "rocdl.smfmac.f32.16x16x128.bf8.fp8" => make(rw, op, &rocdl::SmfmacF3216x16x128Bf8Fp8Op { a, b, c, index, cbsz, abid, res: rw.ssa().cfg().interners().legacy_ty(&res), ..Default::default() }),
        "rocdl.smfmac.f32.16x16x128.fp8.bf8" => make(rw, op, &rocdl::SmfmacF3216x16x128Fp8Bf8Op { a, b, c, index, cbsz, abid, res: rw.ssa().cfg().interners().legacy_ty(&res), ..Default::default() }),
        "rocdl.smfmac.f32.16x16x128.fp8.fp8" => make(rw, op, &rocdl::SmfmacF3216x16x128Fp8Fp8Op { a, b, c, index, cbsz, abid, res: rw.ssa().cfg().interners().legacy_ty(&res), ..Default::default() }),
        "rocdl.smfmac.f32.16x16x32.bf16" => make(rw, op, &rocdl::SmfmacF3216x16x32Bf16Op { a, b, c, index, cbsz, abid, res: rw.ssa().cfg().interners().legacy_ty(&res), ..Default::default() }),
        "rocdl.smfmac.f32.16x16x32.f16" => make(rw, op, &rocdl::SmfmacF3216x16x32F16Op { a, b, c, index, cbsz, abid, res: rw.ssa().cfg().interners().legacy_ty(&res), ..Default::default() }),
        "rocdl.smfmac.f32.16x16x64.bf16" => make(rw, op, &rocdl::SmfmacF3216x16x64Bf16Op { a, b, c, index, cbsz, abid, res: rw.ssa().cfg().interners().legacy_ty(&res), ..Default::default() }),
        "rocdl.smfmac.f32.16x16x64.bf8.bf8" => make(rw, op, &rocdl::SmfmacF3216x16x64Bf8Bf8Op { a, b, c, index, cbsz, abid, res: rw.ssa().cfg().interners().legacy_ty(&res), ..Default::default() }),
        "rocdl.smfmac.f32.16x16x64.bf8.fp8" => make(rw, op, &rocdl::SmfmacF3216x16x64Bf8Fp8Op { a, b, c, index, cbsz, abid, res: rw.ssa().cfg().interners().legacy_ty(&res), ..Default::default() }),
        "rocdl.smfmac.f32.16x16x64.f16" => make(rw, op, &rocdl::SmfmacF3216x16x64F16Op { a, b, c, index, cbsz, abid, res: rw.ssa().cfg().interners().legacy_ty(&res), ..Default::default() }),
        "rocdl.smfmac.f32.16x16x64.fp8.bf8" => make(rw, op, &rocdl::SmfmacF3216x16x64Fp8Bf8Op { a, b, c, index, cbsz, abid, res: rw.ssa().cfg().interners().legacy_ty(&res), ..Default::default() }),
        "rocdl.smfmac.f32.16x16x64.fp8.fp8" => make(rw, op, &rocdl::SmfmacF3216x16x64Fp8Fp8Op { a, b, c, index, cbsz, abid, res: rw.ssa().cfg().interners().legacy_ty(&res), ..Default::default() }),
        "rocdl.smfmac.f32.32x32x16.bf16" => make(rw, op, &rocdl::SmfmacF3232x32x16Bf16Op { a, b, c, index, cbsz, abid, res: rw.ssa().cfg().interners().legacy_ty(&res), ..Default::default() }),
        "rocdl.smfmac.f32.32x32x16.f16" => make(rw, op, &rocdl::SmfmacF3232x32x16F16Op { a, b, c, index, cbsz, abid, res: rw.ssa().cfg().interners().legacy_ty(&res), ..Default::default() }),
        "rocdl.smfmac.f32.32x32x32.bf16" => make(rw, op, &rocdl::SmfmacF3232x32x32Bf16Op { a, b, c, index, cbsz, abid, res: rw.ssa().cfg().interners().legacy_ty(&res), ..Default::default() }),
        "rocdl.smfmac.f32.32x32x32.bf8.bf8" => make(rw, op, &rocdl::SmfmacF3232x32x32Bf8Bf8Op { a, b, c, index, cbsz, abid, res: rw.ssa().cfg().interners().legacy_ty(&res), ..Default::default() }),
        "rocdl.smfmac.f32.32x32x32.bf8.fp8" => make(rw, op, &rocdl::SmfmacF3232x32x32Bf8Fp8Op { a, b, c, index, cbsz, abid, res: rw.ssa().cfg().interners().legacy_ty(&res), ..Default::default() }),
        "rocdl.smfmac.f32.32x32x32.f16" => make(rw, op, &rocdl::SmfmacF3232x32x32F16Op { a, b, c, index, cbsz, abid, res: rw.ssa().cfg().interners().legacy_ty(&res), ..Default::default() }),
        "rocdl.smfmac.f32.32x32x32.fp8.bf8" => make(rw, op, &rocdl::SmfmacF3232x32x32Fp8Bf8Op { a, b, c, index, cbsz, abid, res: rw.ssa().cfg().interners().legacy_ty(&res), ..Default::default() }),
        "rocdl.smfmac.f32.32x32x32.fp8.fp8" => make(rw, op, &rocdl::SmfmacF3232x32x32Fp8Fp8Op { a, b, c, index, cbsz, abid, res: rw.ssa().cfg().interners().legacy_ty(&res), ..Default::default() }),
        "rocdl.smfmac.f32.32x32x64.bf8.bf8" => make(rw, op, &rocdl::SmfmacF3232x32x64Bf8Bf8Op { a, b, c, index, cbsz, abid, res: rw.ssa().cfg().interners().legacy_ty(&res), ..Default::default() }),
        "rocdl.smfmac.f32.32x32x64.bf8.fp8" => make(rw, op, &rocdl::SmfmacF3232x32x64Bf8Fp8Op { a, b, c, index, cbsz, abid, res: rw.ssa().cfg().interners().legacy_ty(&res), ..Default::default() }),
        "rocdl.smfmac.f32.32x32x64.fp8.bf8" => make(rw, op, &rocdl::SmfmacF3232x32x64Fp8Bf8Op { a, b, c, index, cbsz, abid, res: rw.ssa().cfg().interners().legacy_ty(&res), ..Default::default() }),
        "rocdl.smfmac.f32.32x32x64.fp8.fp8" => make(rw, op, &rocdl::SmfmacF3232x32x64Fp8Fp8Op { a, b, c, index, cbsz, abid, res: rw.ssa().cfg().interners().legacy_ty(&res), ..Default::default() }),
        "rocdl.smfmac.i32.16x16x128.i8" => make(rw, op, &rocdl::SmfmacI3216x16x128I8Op { a, b, c, index, cbsz, abid, res: rw.ssa().cfg().interners().legacy_ty(&res), ..Default::default() }),
        "rocdl.smfmac.i32.16x16x64.i8" => make(rw, op, &rocdl::SmfmacI3216x16x64I8Op { a, b, c, index, cbsz, abid, res: rw.ssa().cfg().interners().legacy_ty(&res), ..Default::default() }),
        "rocdl.smfmac.i32.32x32x32.i8" => make(rw, op, &rocdl::SmfmacI3232x32x32I8Op { a, b, c, index, cbsz, abid, res: rw.ssa().cfg().interners().legacy_ty(&res), ..Default::default() }),
        "rocdl.smfmac.i32.32x32x64.i8" => make(rw, op, &rocdl::SmfmacI3232x32x64I8Op { a, b, c, index, cbsz, abid, res: rw.ssa().cfg().interners().legacy_ty(&res), ..Default::default() }),
        _ => return None,
    })
}

/// 按名字建 `rocdl.mfma.scale.*`
#[allow(clippy::too_many_arguments)]
fn build_scaled(rw: &mut Rewriter<'_, '_>, op: OpId, name: &str, a: ValueId, b: ValueId, c: ValueId, fa: &str, fb: &str, scale: [(ValueId, i64); 2], res: Ty) -> ValueId {
    let (cbsz, blgp) = (rocdl_enum("matrix_format", fa), rocdl_enum("matrix_format", fb));
    let (sa, sb) = (scale[0].0, scale[1].0);
    let (opsel_a, opsel_b) = (i32_attr(scale[0].1), i32_attr(scale[1].1));
    if name == "rocdl.mfma.scale.f32.32x32x64.f8f6f4" {
        make(rw, op, &rocdl::MfmaScaleF3232x32x64F8f6f4Op { a, b, c, cbsz, blgp, opsel_a, scale_a: sa, opsel_b, scale_b: sb, res: rw.ssa().cfg().interners().legacy_ty(&res), ..Default::default() })
    } else {
        make(rw, op, &rocdl::MfmaScaleF3216x16x128F8f6f4Op { a, b, c, cbsz, blgp, opsel_a, scale_a: sa, opsel_b, scale_b: sb, res: rw.ssa().cfg().interners().legacy_ty(&res), ..Default::default() })
    }
}

/// `amdgpu.mfma` → `rocdl.mfma.*`（或 gfx950 上按缩放 0 走 `mfma.scale.*`）
struct Mfma(LlvmTypes, Chipset);

impl<'a> Rule<'a> for Mfma {
    type Root = amdgpu::MFMAOp;

    fn rewrite(&self, r: &amdgpu::MFMAOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let (t, c) = (&self.0, self.1);
        if c.major != 9 || c < GFX908 {
            return false;
        }
        let (at, bt) = (elem(rw.ty_of(r.source_a)), elem(rw.ty_of(r.source_b)));
        let dt = elem(rw.ssa().cfg().interners().legacy_type(r.dest_d));
        let out = t.convert(rw.ssa().cfg().interners().legacy_type(r.dest_d));
        let out_i = if out.shaped().is_some() && is(out.element_type(), FloatKind::BF16) {
            Type::vector(&[out.element_count().unwrap_or(0) as i64], &[], int(16))
        } else {
            out.clone()
        };
        let mut blgp_bits = PERM_B.iter().position(|&p| p == enum_case(&r.blgp)).unwrap_or(0) as i64;
        if r.negate_a || r.negate_b || r.negate_c {
            if c < GFX942 {
                return false;
            }
            blgp_bits |= i64::from(r.negate_a) | (i64::from(r.negate_b) << 1) | (i64::from(r.negate_c) << 2);
        }
        let (m, n, k) = (r.m.as_i64().unwrap_or(0), r.n.as_i64().unwrap_or(0), r.k.as_i64().unwrap_or(0));
        let b = r.blocks.as_ref().map_or(1, |a| a.as_i64().unwrap_or(0));
        let cbsz = r.cbsz.as_ref().map_or(0, |a| a.as_i64().unwrap_or(0));
        let abid = r.abid.as_ref().map_or(0, |a| a.as_i64().unwrap_or(0));
        let plain = mfma_name(c, m, n, k, b, &at, &bt, &dt, r.reduce_precision);
        let scaled = scaled_name(c, m, n, k, b, &at, &bt, &dt);
        let name = match (plain, scaled) {
            (Some(p), _) => p,
            (None, Some((s, ..))) => {
                if abid > 0 || blgp_bits > 0 || cbsz > 0 {
                    return false;
                }
                s
            }
            (None, None) => return false,
        };
        let is_scaled = plain.is_none();
        let allow_bf16 = c >= GFX950 && (is_scaled || name.contains("16x16x32.bf16") || name.contains("32x32x16.bf16"));
        let a = Cast::operand(rw, t, r.source_a, op);
        let a = pack_small(rw, op, a, allow_bf16);
        let bv = Cast::operand(rw, t, r.source_b, op);
        let bv = pack_small(rw, op, bv, allow_bf16);
        let cv = Cast::operand(rw, t, r.dest_c, op);
        let v = if let (true, Some((_, fa, fb))) = (is_scaled, scaled) {
            let zero = rw.llvm_const_bits(32, (0) as u64, At::Before(op));
            build_scaled(rw, op, name, a, bv, cv, fa, fb, [(zero, 0), (zero, 0)], out_i.clone())
        } else {
            let blgp = if is(&dt, FloatKind::F64) {
                let mut names = Vec::new();
                for (bit, s) in [(1, "neg_a"), (2, "neg_b"), (4, "neg_c")] {
                    if blgp_bits & bit != 0 {
                        names.push(s);
                    }
                }
                rocdl_enum("mfma_neg_modifier", &if names.is_empty() { String::from("none") } else { names.join("|") })
            } else {
                rocdl_enum("mfma_perm_b", PERM_B.get(blgp_bits as usize).copied().unwrap_or("none"))
            };
            let Some(v) = build_mfma(rw, op, name, a, bv, cv, i32_attr(cbsz), i32_attr(abid), blgp, out_i.clone()) else { return false };
            v
        };
        let v = if out != out_i { bitcast(rw, op, v, out) } else { v };
        Cast::replace(rw, op, &[v]);
        true
    }
}

/// 缩放操作数（MLIR `castScaleOperand`）：i8 零扩展成 i32，4 / 8 个 i8 的向量转成 i32 / i64
fn cast_scale(rw: &mut Rewriter<'_, '_>, op: OpId, v: ValueId) -> ValueId {
    let t = rw.ty_of(v);
    if t.shaped().is_none() {
        let h_res = rw.ssa().cfg().interners().legacy_ty(&I32);
        return make(rw, op, &llvm::ZExtOp { arg: v, res: h_res, ..Default::default() });
    }
    let w = if t.element_count() == Some(4) { 32 } else { 64 };
    bitcast(rw, op, v, int(w))
}

/// `amdgpu.scaled_mfma` → `rocdl.mfma.scale.*`
struct ScaledMfma(LlvmTypes, Chipset);

impl<'a> Rule<'a> for ScaledMfma {
    type Root = amdgpu::ScaledMFMAOp;

    fn rewrite(&self, r: &amdgpu::ScaledMFMAOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let (t, c) = (&self.0, self.1);
        if c.major != 9 || c < GFX950 {
            return false;
        }
        let (at, bt) = (elem(rw.ty_of(r.source_a)), elem(rw.ty_of(r.source_b)));
        let dt = elem(rw.ssa().cfg().interners().legacy_type(r.dest_d));
        let Some((name, fa, fb)) = scaled_name(c, r.m.as_i64().unwrap_or(0), r.n.as_i64().unwrap_or(0), r.k.as_i64().unwrap_or(0), 1, &at, &bt, &dt) else { return false };
        let out = t.convert(rw.ssa().cfg().interners().legacy_type(r.dest_d));
        let a = Cast::operand(rw, t, r.source_a, op);
        let a = pack_small(rw, op, a, true);
        let b = Cast::operand(rw, t, r.source_b, op);
        let b = pack_small(rw, op, b, true);
        let cv = Cast::operand(rw, t, r.dest_c, op);
        let sa = Cast::operand(rw, t, r.scales_a, op);
        let sa = cast_scale(rw, op, sa);
        let sb = Cast::operand(rw, t, r.scales_b, op);
        let sb = cast_scale(rw, op, sb);
        let v = build_scaled(rw, op, name, a, b, cv, fa, fb, [(sa, r.scales_idx_a.as_i64().unwrap_or(0)), (sb, r.scales_idx_b.as_i64().unwrap_or(0))], out);
        Cast::replace(rw, op, &[v]);
        true
    }
}

/// 稀疏 MFMA 内建名（MLIR `smfmacOpToIntrinsic`）
fn smfmac_name(c: Chipset, m: i64, n: i64, k: i64, a: Ty, b: Ty, d: Ty) -> Option<&'static str> {
    let g950 = c >= GFX950;
    let f32d = is(d, FloatKind::F32);
    let both = |k: FloatKind| is(a, k) && is(b, k);
    let i8i32 = a.is_int(8) && b.is_int(8) && d.is_int(32);
    let f8 = |sa: bool, sb: bool| f32d && (if sa { fp8(c, a) } else { bf8(c, a) }) && (if sb { fp8(c, b) } else { bf8(c, b) });
    match (m, n, k) {
        (16, 16, 32) if both(FloatKind::F16) && f32d => Some("rocdl.smfmac.f32.16x16x32.f16"),
        (16, 16, 32) if both(FloatKind::BF16) && f32d => Some("rocdl.smfmac.f32.16x16x32.bf16"),
        (16, 16, 64) if g950 && both(FloatKind::F16) && f32d => Some("rocdl.smfmac.f32.16x16x64.f16"),
        (16, 16, 64) if g950 && both(FloatKind::BF16) && f32d => Some("rocdl.smfmac.f32.16x16x64.bf16"),
        (16, 16, 64) if i8i32 => Some("rocdl.smfmac.i32.16x16x64.i8"),
        (16, 16, 64) if f8(true, true) => Some("rocdl.smfmac.f32.16x16x64.fp8.fp8"),
        (16, 16, 64) if f8(true, false) => Some("rocdl.smfmac.f32.16x16x64.fp8.bf8"),
        (16, 16, 64) if f8(false, true) => Some("rocdl.smfmac.f32.16x16x64.bf8.fp8"),
        (16, 16, 64) if f8(false, false) => Some("rocdl.smfmac.f32.16x16x64.bf8.bf8"),
        (16, 16, 128) if g950 && i8i32 => Some("rocdl.smfmac.i32.16x16x128.i8"),
        (16, 16, 128) if g950 && f8(true, true) => Some("rocdl.smfmac.f32.16x16x128.fp8.fp8"),
        (16, 16, 128) if g950 && f8(true, false) => Some("rocdl.smfmac.f32.16x16x128.fp8.bf8"),
        (16, 16, 128) if g950 && f8(false, true) => Some("rocdl.smfmac.f32.16x16x128.bf8.fp8"),
        (16, 16, 128) if g950 && f8(false, false) => Some("rocdl.smfmac.f32.16x16x128.bf8.bf8"),
        (32, 32, 16) if both(FloatKind::F16) && f32d => Some("rocdl.smfmac.f32.32x32x16.f16"),
        (32, 32, 16) if both(FloatKind::BF16) && f32d => Some("rocdl.smfmac.f32.32x32x16.bf16"),
        (32, 32, 32) if g950 && both(FloatKind::F16) && f32d => Some("rocdl.smfmac.f32.32x32x32.f16"),
        (32, 32, 32) if g950 && both(FloatKind::BF16) && f32d => Some("rocdl.smfmac.f32.32x32x32.bf16"),
        (32, 32, 32) if i8i32 => Some("rocdl.smfmac.i32.32x32x32.i8"),
        (32, 32, 32) if f8(true, true) => Some("rocdl.smfmac.f32.32x32x32.fp8.fp8"),
        (32, 32, 32) if f8(true, false) => Some("rocdl.smfmac.f32.32x32x32.fp8.bf8"),
        (32, 32, 32) if f8(false, true) => Some("rocdl.smfmac.f32.32x32x32.bf8.fp8"),
        (32, 32, 32) if f8(false, false) => Some("rocdl.smfmac.f32.32x32x32.bf8.bf8"),
        (32, 32, 64) if g950 && i8i32 => Some("rocdl.smfmac.i32.32x32x64.i8"),
        (32, 32, 64) if g950 && f8(true, true) => Some("rocdl.smfmac.f32.32x32x64.fp8.fp8"),
        (32, 32, 64) if g950 && f8(true, false) => Some("rocdl.smfmac.f32.32x32x64.fp8.bf8"),
        (32, 32, 64) if g950 && f8(false, true) => Some("rocdl.smfmac.f32.32x32x64.bf8.fp8"),
        (32, 32, 64) if g950 && f8(false, false) => Some("rocdl.smfmac.f32.32x32x64.bf8.bf8"),
        _ => None,
    }
}

/// 打包向量操作数（MLIR `convertPackedVectorOperand`）：bf16 不允许时转 i16，≤ 8 位整数转成 i32（多个字时 i32 向量）
fn pack_vector(rw: &mut Rewriter<'_, '_>, op: OpId, v: ValueId, allow_bf16: bool) -> ValueId {
    let t = rw.ty_of(v);
    let n = t.element_count().unwrap_or(0) as i64;
    let e = t.element_type().clone();
    if is(&e, FloatKind::BF16) && !allow_bf16 {
        return bitcast(rw, op, v, Type::vector(&[n], &[], int(16)));
    }
    if let TypeData::Integer { width, .. } = e
        && width <= 8
    {
        let words = (n * i64::from(width) + 31) / 32;
        let to = if words > 1 { Type::vector(&[words], &[], I32) } else { I32 };
        return bitcast(rw, op, v, to);
    }
    v
}

/// `amdgpu.sparse_mfma` → `rocdl.smfmac.*`（gfx942+）
struct SparseMfma(LlvmTypes, Chipset);

impl<'a> Rule<'a> for SparseMfma {
    type Root = amdgpu::SparseMFMAOp;

    fn rewrite(&self, r: &amdgpu::SparseMFMAOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let (t, c) = (&self.0, self.1);
        if c.major != 9 || c < GFX942 {
            return false;
        }
        let (at, bt) = (elem(rw.ty_of(r.source_a)), elem(rw.ty_of(r.source_b)));
        let dc = rw.ty_of(r.dest_c);
        let Some(name) = smfmac_name(c, r.m.as_i64().unwrap_or(0), r.n.as_i64().unwrap_or(0), r.k.as_i64().unwrap_or(0), &at, &bt, &elem(&dc)) else { return false };
        let out = t.convert(&dc);
        let bf16_942 = name == "rocdl.smfmac.f32.16x16x32.bf16" || name == "rocdl.smfmac.f32.32x32x16.bf16";
        let g950 = c >= GFX950 && !bf16_942;
        let a = Cast::operand(rw, t, r.source_a, op);
        let a = pack_vector(rw, op, a, g950);
        let b = Cast::operand(rw, t, r.source_b, op);
        let b = pack_vector(rw, op, b, g950);
        let cv = Cast::operand(rw, t, r.dest_c, op);
        let mut idx = Cast::operand(rw, t, r.sparse_idx, op);
        if *rw.ty_of(idx) != I32 {
            idx = bitcast(rw, op, idx, I32);
        }
        let cbsz = i32_attr(r.cbsz.as_ref().map_or(0, |a| a.as_i64().unwrap_or(0)));
        let abid = i32_attr(r.abid.as_ref().map_or(0, |a| a.as_i64().unwrap_or(0)));
        let Some(v) = build_smfmac(rw, op, name, a, b, cv, idx, cbsz, abid, out) else { return false };
        Cast::replace(rw, op, &[v]);
        true
    }
}
