//! 窄浮点打包转换：`amdgpu.ext_packed_fp8`、`packed_trunc_2xfp8`、`packed_stoch_round_fp8`、
//! `scaled_ext_packed`、`packed_scaled_trunc`、`scaled_ext_packed_matrix`

use crate::consts::IrBuild;
use mlircontext::At;
use mlircontext::{FloatKind, OpId, Ty, TypeData, ValueId};
use mlirformat::dialects::{amdgpu, llvm, rocdl};

use super::{I32, bitcast, i1, i32_attr, int, make};
use crate::passes::conversions::{Cast, LlvmTypes};
use crate::{Chipset, Rewriter, Rule, RuleTable};

pub(super) fn register(t: &mut RuleTable, types: LlvmTypes, chipset: Chipset) {
    t.add(ExtPackedFp8(types, chipset))
        .add(PackedTrunc2xFp8(types, chipset))
        .add(PackedStochRoundFp8(types, chipset))
        .add(ScaledExtPacked(types, chipset))
        .add(PackedScaledTrunc(types, chipset))
        .add(ScaledExtPackedMatrix(types, chipset));
}

const GFX942: Chipset = Chipset::new(9, 4, 2);
const GFX950: Chipset = Chipset::new(9, 5, 0);
const GFX1250: Chipset = Chipset::new(12, 5, 0);
const F32: Ty = Ty::F32;

/// 有 OCP fp8 指令（gfx95x、gfx12+）
fn ocp_fp8(c: Chipset) -> bool {
    (c.major == 9 && c.minor >= 5) || c.major >= 12
}

/// 有 fp8 打包转换指令（gfx942 或 OCP）
fn has_fp8(c: Chipset) -> bool {
    c == GFX942 || ocp_fp8(c)
}

/// `_bf8` 指令对应的 E5M2 变体（MLIR `typeIsExpectedBf8ForChipset`）
fn is_bf8(c: Chipset, k: FloatKind) -> bool {
    (c == GFX942 && k == FloatKind::F8E5M2FNUZ) || (ocp_fp8(c) && k == FloatKind::F8E5M2)
}

/// `_fp8` 指令对应的 E4M3 变体（MLIR `typeIsExpectedFp8ForChipset`）
fn is_fp8(c: Chipset, k: FloatKind) -> bool {
    (c == GFX942 && k == FloatKind::F8E4M3FNUZ) || (ocp_fp8(c) && k == FloatKind::F8E4M3FN)
}

/// 把 `src`（原类型 `src_ty`，标量或向量）逐元素放进 `base` 类型 `wide` 的长向量
fn widen(rw: &mut Rewriter<'_, '_>, op: OpId, src: ValueId, src_ty: Ty, wide: Ty, zero: bool) -> ValueId {
    let mut v = if zero {
        make(rw, op, &llvm::ZeroOp { res: rw.ssa().cfg().interners().legacy_ty(&wide), ..Default::default() })
    } else {
        make(rw, op, &llvm::UndefOp { res: rw.ssa().cfg().interners().legacy_ty(&wide), ..Default::default() })
    };
    if src_ty.shaped().is_none() {
        let c0 = rw.llvm_const_bits(32, (0) as u64, At::Before(op));
        let h_res = rw.ssa().cfg().interners().legacy_ty(&wide);
        return make(rw, op, &llvm::InsertElementOp { vector: v, value: src, position: c0, res: h_res, ..Default::default() });
    }
    let elem = wide.element_type().clone();
    for i in 0..src_ty.element_count().unwrap_or(0) {
        let idx = rw.llvm_const_bits(32, (i as i64) as u64, At::Before(op));
        let h_res = rw.ssa().cfg().interners().legacy_ty(&elem);
        let e = make(rw, op, &llvm::ExtractElementOp { vector: src, position: idx, res: h_res, ..Default::default() });
        let h_res = rw.ssa().cfg().interners().legacy_ty(&wide);
        v = make(rw, op, &llvm::InsertElementOp { vector: v, value: e, position: idx, res: h_res, ..Default::default() });
    }
    v
}

/// `existing` 操作数：有就 bitcast 成 `to`，没有就补 undef / zero
fn existing(rw: &mut Rewriter<'_, '_>, types: &LlvmTypes, op: OpId, e: Option<ValueId>, to: Ty, zero: bool) -> ValueId {
    match e {
        Some(e) => {
            let e = Cast::operand(rw, types, e, op);
            bitcast(rw, op, e, to.clone())
        }
        None if zero => make(rw, op, &llvm::ZeroOp { res: rw.ssa().cfg().interners().legacy_ty(&to), ..Default::default() }),
        None => make(rw, op, &llvm::UndefOp { res: rw.ssa().cfg().interners().legacy_ty(&to), ..Default::default() }),
    }
}

/// 结果 bitcast 回转换后的结果类型并替换
fn finish(rw: &mut Rewriter<'_, '_>, types: &LlvmTypes, op: OpId, v: ValueId, res: Ty) -> bool {
    let rt = types.convert(res);
    let v = bitcast(rw, op, v, rt);
    Cast::replace(rw, op, &[v]);
    true
}

/// `amdgpu.ext_packed_fp8` → `rocdl.cvt.f32.{bf8,fp8}` / `cvt.pk.f32.{bf8,fp8}`
struct ExtPackedFp8(LlvmTypes, Chipset);

impl<'a> Rule<'a> for ExtPackedFp8 {
    type Root = amdgpu::ExtPackedFp8Op;

    fn rewrite(&self, r: &amdgpu::ExtPackedFp8Op, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        if !has_fp8(self.1) {
            return false;
        }
        let st = rw.ty_of(r.source);
        let Some(k) = st.elem_float_kind() else { return false };
        let (bf8, fp8) = (is_bf8(self.1, k), is_fp8(self.1, k));
        if !bf8 && !fp8 {
            return false;
        }
        let mut src = Cast::operand(rw, &self.0, r.source, op);
        if st.shaped().is_none() || st.element_count().unwrap_or(0) < 4 {
            let v4i8 = Type::vector(&[4], &[], int(8));
            src = widen(rw, op, src, &st, &v4i8, false);
        }
        let src = bitcast(rw, op, src, I32);
        let res = self.0.convert(rw.ssa().cfg().interners().legacy_type(r.res));
        let idx = r.index.as_i64().unwrap_or(0);
        let v = match (rw.ssa().cfg().interners().legacy_type(r.res).shaped().is_some(), bf8) {
            (true, true) => make(rw, op, &rocdl::CvtPkF32Bf8Op { src, word_sel: i1(idx != 0), res: rw.ssa().cfg().interners().legacy_ty(&res), ..Default::default() }),
            (true, false) => make(rw, op, &rocdl::CvtPkF32Fp8Op { src, word_sel: i1(idx != 0), res: rw.ssa().cfg().interners().legacy_ty(&res), ..Default::default() }),
            (false, true) => make(rw, op, &rocdl::CvtF32Bf8Op { src_a: src, byte_sel: i32_attr(idx), res: rw.ssa().cfg().interners().legacy_ty(&res), ..Default::default() }),
            (false, false) => make(rw, op, &rocdl::CvtF32Fp8Op { src_a: src, byte_sel: i32_attr(idx), res: rw.ssa().cfg().interners().legacy_ty(&res), ..Default::default() }),
        };
        Cast::replace(rw, op, &[v]);
        true
    }
}

/// `amdgpu.packed_trunc_2xfp8` → `rocdl.cvt.pk.{bf8,fp8}.f32`
struct PackedTrunc2xFp8(LlvmTypes, Chipset);

impl<'a> Rule<'a> for PackedTrunc2xFp8 {
    type Root = amdgpu::PackedTrunc2xFp8Op;

    fn rewrite(&self, r: &amdgpu::PackedTrunc2xFp8Op, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        if !has_fp8(self.1) {
            return false;
        }
        let Some(k) = rw.ssa().cfg().interners().legacy_type(r.res).elem_float_kind() else { return false };
        let (bf8, fp8) = (is_bf8(self.1, k), is_fp8(self.1, k));
        if !bf8 && !fp8 {
            return false;
        }
        let a = Cast::operand(rw, &self.0, r.source_a, op);
        let b = match r.source_b {
            Some(b) => Cast::operand(rw, &self.0, b, op),
            None => {
                let at = rw.ty_of(a);
                make(rw, op, &llvm::UndefOp { res: rw.ssa().cfg().interners().legacy_ty(&at), ..Default::default() })
            }
        };
        let old = existing(rw, &self.0, op, r.existing, &I32, false);
        let sel = i1(r.word_index.as_i64().unwrap_or(0) != 0);
        let v = if bf8 {
            make(rw, op, &rocdl::CvtPkBf8F32Op { src_a: a, src_b: b, old, word_sel: sel, res: rw.ssa().cfg().interners().legacy_ty(&I32), ..Default::default() })
        } else {
            make(rw, op, &rocdl::CvtPkFp8F32Op { src_a: a, src_b: b, old, word_sel: sel, res: rw.ssa().cfg().interners().legacy_ty(&I32), ..Default::default() })
        };
        let res = rw.ssa().cfg().interners().legacy_type(r.res).clone();
        finish(rw, &self.0, op, v, &res)
    }
}

/// `amdgpu.packed_stoch_round_fp8` → `rocdl.cvt.sr.{bf8,fp8}.f32`
struct PackedStochRoundFp8(LlvmTypes, Chipset);

impl<'a> Rule<'a> for PackedStochRoundFp8 {
    type Root = amdgpu::PackedStochRoundFp8Op;

    fn rewrite(&self, r: &amdgpu::PackedStochRoundFp8Op, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        if !has_fp8(self.1) {
            return false;
        }
        let Some(k) = rw.ssa().cfg().interners().legacy_type(r.res).elem_float_kind() else { return false };
        let (bf8, fp8) = (is_bf8(self.1, k), is_fp8(self.1, k));
        if !bf8 && !fp8 {
            return false;
        }
        let a = Cast::operand(rw, &self.0, r.source, op);
        let stoch = Cast::operand(rw, &self.0, r.stochiastic_param, op);
        let old = existing(rw, &self.0, op, r.existing, &I32, false);
        let sel = i32_attr(r.store_index.as_i64().unwrap_or(0));
        let v = if bf8 {
            make(rw, op, &rocdl::CvtSrBf8F32Op { src_a: a, src_b: stoch, old, byte_sel: sel, res: rw.ssa().cfg().interners().legacy_ty(&I32), ..Default::default() })
        } else {
            make(rw, op, &rocdl::CvtSrFp8F32Op { src_a: a, src_b: stoch, old, byte_sel: sel, res: rw.ssa().cfg().interners().legacy_ty(&I32), ..Default::default() })
        };
        let res = rw.ssa().cfg().interners().legacy_type(r.res).clone();
        finish(rw, &self.0, op, v, &res)
    }
}

/// 结果元素：f32 / f16 / bf16
#[derive(Clone, Copy, PartialEq, Eq)]
enum Wide {
    F32,
    F16,
    Bf16,
}

fn wide(t: Ty) -> Option<Wide> {
    match t.elem_float_kind()? {
        FloatKind::F32 => Some(Wide::F32),
        FloatKind::F16 => Some(Wide::F16),
        FloatKind::BF16 => Some(Wide::Bf16),
        _ => None,
    }
}

/// `amdgpu.scaled_ext_packed` → `rocdl.cvt.scalef32.pk.*`（只有 gfx950）
struct ScaledExtPacked(LlvmTypes, Chipset);

impl<'a> Rule<'a> for ScaledExtPacked {
    type Root = amdgpu::ScaledExtPackedOp;

    fn rewrite(&self, r: &amdgpu::ScaledExtPackedOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        if self.1 != GFX950 {
            return false;
        }
        let st = rw.ty_of(r.source);
        let (Some(k), Some(w)) = (st.elem_float_kind(), wide(rw.ssa().cfg().interners().legacy_type(r.res))) else { return false };
        let packed = match k {
            FloatKind::F8E5M2 | FloatKind::F8E4M3FN => Type::vector(&[4], &[], int(8)),
            FloatKind::F4E2M1FN => Type::vector(&[8], &[], int(4)),
            _ => return false,
        };
        let mut src = Cast::operand(rw, &self.0, r.source, op);
        if st.element_count().unwrap_or(0) < packed.element_count().unwrap_or(0) {
            src = widen(rw, op, src, &st, &packed, true);
        }
        let src = bitcast(rw, op, src, I32);
        let scale = Cast::operand(rw, &self.0, r.scale, op);
        let res = self.0.convert(rw.ssa().cfg().interners().legacy_type(r.res));
        let idx = r.index.as_i64().unwrap_or(0);
        let (b, i) = (i1(idx != 0), i32_attr(idx));
        let v = match (k, w) {
            (FloatKind::F8E5M2, Wide::F32) => make(rw, op, &rocdl::CvtScaleF32PkF32Bf8Op { src, scale, src_lo_hi_sel: b, res: rw.ssa().cfg().interners().legacy_ty(&res), ..Default::default() }),
            (FloatKind::F8E5M2, Wide::F16) => make(rw, op, &rocdl::CvtScaleF32PkF16Bf8Op { src, scale, src_lo_hi_sel: b, res: rw.ssa().cfg().interners().legacy_ty(&res), ..Default::default() }),
            (FloatKind::F8E5M2, Wide::Bf16) => make(rw, op, &rocdl::CvtScaleF32PkBf16Bf8Op { src, scale, src_lo_hi_sel: b, res: rw.ssa().cfg().interners().legacy_ty(&res), ..Default::default() }),
            (FloatKind::F8E4M3FN, Wide::F32) => make(rw, op, &rocdl::CvtScaleF32PkF32Fp8Op { src, scale, src_lo_hi_sel: b, res: rw.ssa().cfg().interners().legacy_ty(&res), ..Default::default() }),
            (FloatKind::F8E4M3FN, Wide::F16) => make(rw, op, &rocdl::CvtScaleF32PkF16Fp8Op { src, scale, src_lo_hi_sel: b, res: rw.ssa().cfg().interners().legacy_ty(&res), ..Default::default() }),
            (FloatKind::F8E4M3FN, Wide::Bf16) => make(rw, op, &rocdl::CvtScaleF32PkBf16Fp8Op { src, scale, src_lo_hi_sel: b, res: rw.ssa().cfg().interners().legacy_ty(&res), ..Default::default() }),
            (_, Wide::F32) => make(rw, op, &rocdl::CvtScaleF32PkF32Fp4Op { src, scale, src_sel_index: i, res: rw.ssa().cfg().interners().legacy_ty(&res), ..Default::default() }),
            (_, Wide::F16) => make(rw, op, &rocdl::CvtScaleF32PkF16Fp4Op { src, scale, src_sel_index: i, res: rw.ssa().cfg().interners().legacy_ty(&res), ..Default::default() }),
            (_, Wide::Bf16) => make(rw, op, &rocdl::CvtScaleF32PkBf16Fp4Op { src, scale, src_sel_index: i, res: rw.ssa().cfg().interners().legacy_ty(&res), ..Default::default() }),
        };
        Cast::replace(rw, op, &[v]);
        true
    }
}

/// `amdgpu.packed_scaled_trunc` → `rocdl.cvt.scalef32.pk.{bf8,fp8,fp4}.*`（只有 gfx950）
struct PackedScaledTrunc(LlvmTypes, Chipset);

impl<'a> Rule<'a> for PackedScaledTrunc {
    type Root = amdgpu::PackedScaledTruncOp;

    fn rewrite(&self, r: &amdgpu::PackedScaledTruncOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        if self.1 != GFX950 {
            return false;
        }
        let st = rw.ty_of(r.source);
        let (Some(k), Some(w)) = (rw.ssa().cfg().interners().legacy_type(r.res).elem_float_kind(), wide(&st)) else { return false };
        if !matches!(k, FloatKind::F8E5M2 | FloatKind::F8E4M3FN | FloatKind::F4E2M1FN) {
            return false;
        }
        let int_res = if k == FloatKind::F4E2M1FN { I32 } else { Type::vector(&[2], &[], int(16)) };
        let old = existing(rw, &self.0, op, r.existing, &int_res, true);
        let mut src = Cast::operand(rw, &self.0, r.source, op);
        let scale = Cast::operand(rw, &self.0, r.scale, op);
        if st.element_count().unwrap_or(0) < 2 {
            let c0 = rw.llvm_const_bits(32, (0) as u64, At::Before(op));
            let elem = st.element_type().clone();
            let h_res = rw.ssa().cfg().interners().legacy_ty(&elem);
            let e0 = make(rw, op, &llvm::ExtractElementOp { vector: src, position: c0, res: h_res, ..Default::default() });
            let v2 = Type::vector(&[2], &[], elem);
            let z = make(rw, op, &llvm::ZeroOp { res: rw.ssa().cfg().interners().legacy_ty(&v2), ..Default::default() });
            let h_res = rw.ssa().cfg().interners().legacy_ty(&v2);
            src = make(rw, op, &llvm::InsertElementOp { vector: z, value: e0, position: c0, res: h_res, ..Default::default() });
        }
        let (a, b) = if w == Wide::F32 {
            let c0 = rw.llvm_const_bits(32, (0) as u64, At::Before(op));
            let c1 = rw.llvm_const_bits(32, (1) as u64, At::Before(op));
            let h_res = rw.ssa().cfg().interners().legacy_ty(&F32);
            let a = make(rw, op, &llvm::ExtractElementOp { vector: src, position: c0, res: h_res, ..Default::default() });
            let h_res = rw.ssa().cfg().interners().legacy_ty(&F32);
            let b = make(rw, op, &llvm::ExtractElementOp { vector: src, position: c1, res: h_res, ..Default::default() });
            (a, b)
        } else {
            (src, src)
        };
        let idx = r.index.as_i64().unwrap_or(0);
        let (bs, is) = (i1(idx != 0), i32_attr(idx));
        let res = int_res;
        let v = match (k, w) {
            (FloatKind::F8E5M2, Wide::F32) => make(rw, op, &rocdl::CvtScaleF32PkBf8F32Op { old_vdst: old, src0: a, src1: b, scale, dst_lo_hi_sel: bs, res: rw.ssa().cfg().interners().legacy_ty(&res), ..Default::default() }),
            (FloatKind::F8E5M2, Wide::F16) => make(rw, op, &rocdl::CvtScaleF32PkBf8F16Op { old_vdst: old, src0: src, scale, dst_lo_hi_sel: bs, res: rw.ssa().cfg().interners().legacy_ty(&res), ..Default::default() }),
            (FloatKind::F8E5M2, Wide::Bf16) => make(rw, op, &rocdl::CvtScaleF32PkBf8Bf16Op { old_vdst: old, src0: src, scale, dst_lo_hi_sel: bs, res: rw.ssa().cfg().interners().legacy_ty(&res), ..Default::default() }),
            (FloatKind::F8E4M3FN, Wide::F32) => make(rw, op, &rocdl::CvtScaleF32PkFp8F32Op { old_vdst: old, src0: a, src1: b, scale, dst_lo_hi_sel: bs, res: rw.ssa().cfg().interners().legacy_ty(&res), ..Default::default() }),
            (FloatKind::F8E4M3FN, Wide::F16) => make(rw, op, &rocdl::CvtScaleF32PkFp8F16Op { old_vdst: old, src0: src, scale, dst_lo_hi_sel: bs, res: rw.ssa().cfg().interners().legacy_ty(&res), ..Default::default() }),
            (FloatKind::F8E4M3FN, Wide::Bf16) => make(rw, op, &rocdl::CvtScaleF32PkFp8Bf16Op { old_vdst: old, src0: src, scale, dst_lo_hi_sel: bs, res: rw.ssa().cfg().interners().legacy_ty(&res), ..Default::default() }),
            (_, Wide::F32) => make(rw, op, &rocdl::CvtScaleF32PkFp4F32Op { old_vdst: old, src0: a, src1: b, scale, dst_sel_index: is, res: rw.ssa().cfg().interners().legacy_ty(&res), ..Default::default() }),
            (_, Wide::F16) => make(rw, op, &rocdl::CvtScaleF32PkFp4F16Op { old_vdst: old, src, scale, dst_sel_index: is, res: rw.ssa().cfg().interners().legacy_ty(&res), ..Default::default() }),
            (_, Wide::Bf16) => make(rw, op, &rocdl::CvtScaleF32PkFp4Bf16Op { old_vdst: old, src, scale, dst_sel_index: is, res: rw.ssa().cfg().interners().legacy_ty(&res), ..Default::default() }),
        };
        let res = rw.ssa().cfg().interners().legacy_type(r.res).clone();
        finish(rw, &self.0, op, v, &res)
    }
}

/// `scaleSel`：块大小、源位宽、半个 wave、首字节合成一个立即数（MLIR `getScaleSel`）
fn scale_sel(block: i64, bits: u32, half: i64, byte: i64) -> i64 {
    let b16 = i64::from(block == 16);
    if bits != 8 {
        return (half << 2) | (i64::from(byte == 2) << 1) | b16;
    }
    (half << 3) | (byte << 1) | b16
}

/// `amdgpu.scaled_ext_packed_matrix` → `rocdl.cvt.scale.pk{8,16}.*`（只有 gfx1250）
struct ScaledExtPackedMatrix(LlvmTypes, Chipset);

impl<'a> Rule<'a> for ScaledExtPackedMatrix {
    type Root = amdgpu::ScaledExtPackedMatrixOp;

    fn rewrite(&self, r: &amdgpu::ScaledExtPackedMatrixOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        if self.1 != GFX1250 {
            return false;
        }
        let st = rw.ty_of(r.source);
        let (Some(k), Some(w)) = (st.elem_float_kind(), wide(rw.ssa().cfg().interners().legacy_type(r.res))) else { return false };
        let (packed, bits) = match k {
            FloatKind::F4E2M1FN => (I32, 4),
            FloatKind::F8E4M3FN | FloatKind::F8E5M2 => (Type::vector(&[2], &[], I32), 8),
            FloatKind::F6E2M3FN | FloatKind::F6E3M2FN => (Type::vector(&[3], &[], I32), 6),
            _ => return false,
        };
        let sel = scale_sel(r.block_size.as_i64().unwrap_or(0), bits, r.first_scale_lane.as_i64().unwrap_or(0) / 16, r.first_scale_byte.as_i64().unwrap_or(0));
        let scale = Cast::operand(rw, &self.0, r.scale, op);
        let scale = bitcast(rw, op, scale, I32);
        let src = Cast::operand(rw, &self.0, r.source, op);
        let src = bitcast(rw, op, src, packed);
        let res = self.0.convert(rw.ssa().cfg().interners().legacy_type(r.res));
        let s = i32_attr(sel);
        let v = match (k, w) {
            (FloatKind::F4E2M1FN, Wide::F16) => make(rw, op, &rocdl::CvtPkScalePk8F16Fp4Op { src, scale, scale_sel: s, res: rw.ssa().cfg().interners().legacy_ty(&res), ..Default::default() }),
            (FloatKind::F4E2M1FN, Wide::Bf16) => make(rw, op, &rocdl::CvtPkScalePk8Bf16Fp4Op { src, scale, scale_sel: s, res: rw.ssa().cfg().interners().legacy_ty(&res), ..Default::default() }),
            (FloatKind::F4E2M1FN, Wide::F32) => make(rw, op, &rocdl::CvtPkScalePk8F32Fp4Op { src, scale, scale_sel: s, res: rw.ssa().cfg().interners().legacy_ty(&res), ..Default::default() }),
            (FloatKind::F8E4M3FN, Wide::F16) => make(rw, op, &rocdl::CvtPkScalePk8F16Fp8Op { src, scale, scale_sel: s, res: rw.ssa().cfg().interners().legacy_ty(&res), ..Default::default() }),
            (FloatKind::F8E4M3FN, Wide::Bf16) => make(rw, op, &rocdl::CvtPkScalePk8Bf16Fp8Op { src, scale, scale_sel: s, res: rw.ssa().cfg().interners().legacy_ty(&res), ..Default::default() }),
            (FloatKind::F8E4M3FN, Wide::F32) => make(rw, op, &rocdl::CvtPkScalePk8F32Fp8Op { src, scale, scale_sel: s, res: rw.ssa().cfg().interners().legacy_ty(&res), ..Default::default() }),
            (FloatKind::F8E5M2, Wide::F16) => make(rw, op, &rocdl::CvtPkScalePk8F16Bf8Op { src, scale, scale_sel: s, res: rw.ssa().cfg().interners().legacy_ty(&res), ..Default::default() }),
            (FloatKind::F8E5M2, Wide::Bf16) => make(rw, op, &rocdl::CvtPkScalePk8Bf16Bf8Op { src, scale, scale_sel: s, res: rw.ssa().cfg().interners().legacy_ty(&res), ..Default::default() }),
            (FloatKind::F8E5M2, Wide::F32) => make(rw, op, &rocdl::CvtPkScalePk8F32Bf8Op { src, scale, scale_sel: s, res: rw.ssa().cfg().interners().legacy_ty(&res), ..Default::default() }),
            (FloatKind::F6E2M3FN, Wide::F16) => make(rw, op, &rocdl::CvtPkScalePk16F16Fp6Op { src, scale, scale_sel: s, res: rw.ssa().cfg().interners().legacy_ty(&res), ..Default::default() }),
            (FloatKind::F6E2M3FN, Wide::Bf16) => make(rw, op, &rocdl::CvtPkScalePk16Bf16Fp6Op { src, scale, scale_sel: s, res: rw.ssa().cfg().interners().legacy_ty(&res), ..Default::default() }),
            (FloatKind::F6E2M3FN, Wide::F32) => make(rw, op, &rocdl::CvtPkScalePk16F32Fp6Op { src, scale, scale_sel: s, res: rw.ssa().cfg().interners().legacy_ty(&res), ..Default::default() }),
            (_, Wide::F16) => make(rw, op, &rocdl::CvtPkScalePk16F16Bf6Op { src, scale, scale_sel: s, res: rw.ssa().cfg().interners().legacy_ty(&res), ..Default::default() }),
            (_, Wide::Bf16) => make(rw, op, &rocdl::CvtPkScalePk16Bf16Bf6Op { src, scale, scale_sel: s, res: rw.ssa().cfg().interners().legacy_ty(&res), ..Default::default() }),
            (_, Wide::F32) => make(rw, op, &rocdl::CvtPkScalePk16F32Bf6Op { src, scale, scale_sel: s, res: rw.ssa().cfg().interners().legacy_ty(&res), ..Default::default() }),
        };
        Cast::replace(rw, op, &[v]);
        true
    }
}
