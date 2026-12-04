use alloc::vec;
use alloc::vec::Vec;
use mlirformat::amdgpu;

use mlirformat::{Attribute, FloatKind, ShapedKind, Type};

use super::AmdgpuOperands;
use crate::patterns;
use crate::{AmdChipset, AmdgpuRocdlOptions, ConversionRewriter, OpId, ValueId};
use crate::prelude::*;
use mlirformat::llvm;

type Cr<'r, 'a, 'p> = ConversionRewriter<'r, 'a, 'p>;

const GFX942: AmdChipset = AmdChipset::new(9, 4, 2);

const GFX950: AmdChipset = AmdChipset::new(9, 5, 0);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Small {
    Fp8,
    Bf8,
    Fp4,
}

impl Small {
    pub(super) fn of_chipset(chipset: AmdChipset, t: &Type<'_>) -> Option<Self> {
        let ocp = (chipset.major == 9 && chipset.minor >= 5) || chipset.major >= 12;
        match t {
            Type::Float(FloatKind::F8E5M2FNUZ) if chipset == GFX942 => Some(Small::Bf8),
            Type::Float(FloatKind::F8E4M3FNUZ) if chipset == GFX942 => Some(Small::Fp8),
            Type::Float(FloatKind::F8E5M2) if ocp => Some(Small::Bf8),
            Type::Float(FloatKind::F8E4M3FN) if ocp => Some(Small::Fp8),
            _ => None,
        }
    }

    fn ocp(t: &Type<'_>) -> Option<Self> {
        match t {
            Type::Float(FloatKind::F8E5M2) => Some(Small::Bf8),
            Type::Float(FloatKind::F8E4M3FN) => Some(Small::Fp8),
            Type::Float(FloatKind::F4E2M1FN) => Some(Small::Fp4),
            _ => None,
        }
    }
}

/// A wide float type a small float converts from or to
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Wide {
    F32,
    F16,
    Bf16,
}

fn wide(t: &Type<'_>) -> Option<Wide> {
    match t {
        Type::Float(FloatKind::F32) => Some(Wide::F32),
        Type::Float(FloatKind::F16) => Some(Wide::F16),
        Type::Float(FloatKind::BF16) => Some(Wide::Bf16),
        _ => None,
    }
}

type Made<'a> = alloc::boxed::Box<dyn mlirformat::Op<'a> + 'a>;

impl Small {
    /// The `selector`th byte (fp8, bf8) or packed half (`pk`) of `src` as f32: `rocdl.cvt.(pk.)f32.<kind>`
    fn to_f32<'a>(self, pk: bool, src: ValueId, src_ty: Type<'a>, selector: i64, res: Type<'a>) -> Option<Made<'a>> {
        use mlirformat::rocdl::*;
        let word_sel = Attribute::Bool(selector != 0);
        let byte_sel = Attribute::i32(selector);
        Some(match (self, pk) {
            (Small::Fp8, true) => alloc::boxed::Box::new(CvtPkF32Fp8Op { src, word_sel, src_ty, res, ..Default::default() }),
            (Small::Bf8, true) => alloc::boxed::Box::new(CvtPkF32Bf8Op { src, word_sel, src_ty, res, ..Default::default() }),
            (Small::Fp8, false) => alloc::boxed::Box::new(CvtF32Fp8Op { src_a: src, byte_sel, src_a_ty: src_ty, res, ..Default::default() }),
            (Small::Bf8, false) => alloc::boxed::Box::new(CvtF32Bf8Op { src_a: src, byte_sel, src_a_ty: src_ty, res, ..Default::default() }),
            (Small::Fp4, _) => return None,
        })
    }

    /// `src` (packed small floats in an i32) scaled into `dst`: `rocdl.cvt.scalef32.pk.<dst>.<kind>`
    fn scaled_ext<'a>(self, dst: Wide, src: ValueId, src_ty: Type<'a>, scale: ValueId, scale_ty: Type<'a>, selector: i64, res: Type<'a>) -> Made<'a> {
        use mlirformat::rocdl::*;
        let half = Attribute::Bool(selector != 0);
        let index = Attribute::i32(selector);
        match (dst, self) {
            (Wide::F32, Small::Fp8) => alloc::boxed::Box::new(CvtScaleF32PkF32Fp8Op { src, scale, src_lo_hi_sel: half, src_ty, scale_ty, res, ..Default::default() }),
            (Wide::F32, Small::Bf8) => alloc::boxed::Box::new(CvtScaleF32PkF32Bf8Op { src, scale, src_lo_hi_sel: half, src_ty, scale_ty, res, ..Default::default() }),
            (Wide::F32, Small::Fp4) => alloc::boxed::Box::new(CvtScaleF32PkF32Fp4Op { src, scale, src_sel_index: index, src_ty, scale_ty, res, ..Default::default() }),
            (Wide::F16, Small::Fp8) => alloc::boxed::Box::new(CvtScaleF32PkF16Fp8Op { src, scale, src_lo_hi_sel: half, src_ty, scale_ty, res, ..Default::default() }),
            (Wide::F16, Small::Bf8) => alloc::boxed::Box::new(CvtScaleF32PkF16Bf8Op { src, scale, src_lo_hi_sel: half, src_ty, scale_ty, res, ..Default::default() }),
            (Wide::F16, Small::Fp4) => alloc::boxed::Box::new(CvtScaleF32PkF16Fp4Op { src, scale, src_sel_index: index, src_ty, scale_ty, res, ..Default::default() }),
            (Wide::Bf16, Small::Fp8) => alloc::boxed::Box::new(CvtScaleF32PkBf16Fp8Op { src, scale, src_lo_hi_sel: half, src_ty, scale_ty, res, ..Default::default() }),
            (Wide::Bf16, Small::Bf8) => alloc::boxed::Box::new(CvtScaleF32PkBf16Bf8Op { src, scale, src_lo_hi_sel: half, src_ty, scale_ty, res, ..Default::default() }),
            (Wide::Bf16, Small::Fp4) => alloc::boxed::Box::new(CvtScaleF32PkBf16Fp4Op { src, scale, src_sel_index: index, src_ty, scale_ty, res, ..Default::default() }),
        }
    }

    /// `src` (two f32s, or a vector of two f16 / bf16) scaled into the `selector`th part of `old`:
    /// `rocdl.cvt.scalef32.pk.<kind>.<src>`
    fn scaled_trunc<'a>(self, from: Wide, old: ValueId, src: &[ValueId], scale: ValueId, selector: i64, res: Type<'a>, ty: impl Fn(ValueId) -> Type<'a>) -> Option<Made<'a>> {
        use mlirformat::rocdl::*;
        let half = Attribute::Bool(selector != 0);
        let index = Attribute::i32(selector);
        let (old_vdst_ty, scale_ty, src0_ty) = (ty(old), ty(scale), ty(src[0]));
        Some(match (self, from) {
            (Small::Fp8, Wide::F32) => alloc::boxed::Box::new(CvtScaleF32PkFp8F32Op { old_vdst: old, src0: src[0], src1: *src.get(1)?, scale, dst_lo_hi_sel: half, old_vdst_ty, src0_ty, src1_ty: ty(*src.get(1)?), scale_ty, res, ..Default::default() }),
            (Small::Bf8, Wide::F32) => alloc::boxed::Box::new(CvtScaleF32PkBf8F32Op { old_vdst: old, src0: src[0], src1: *src.get(1)?, scale, dst_lo_hi_sel: half, old_vdst_ty, src0_ty, src1_ty: ty(*src.get(1)?), scale_ty, res, ..Default::default() }),
            (Small::Fp4, Wide::F32) => alloc::boxed::Box::new(CvtScaleF32PkFp4F32Op { old_vdst: old, src0: src[0], src1: *src.get(1)?, scale, dst_sel_index: index, old_vdst_ty, src0_ty, src1_ty: ty(*src.get(1)?), scale_ty, res, ..Default::default() }),
            (Small::Fp8, Wide::F16) => alloc::boxed::Box::new(CvtScaleF32PkFp8F16Op { old_vdst: old, src0: src[0], scale, dst_lo_hi_sel: half, old_vdst_ty, src0_ty, scale_ty, res, ..Default::default() }),
            (Small::Bf8, Wide::F16) => alloc::boxed::Box::new(CvtScaleF32PkBf8F16Op { old_vdst: old, src0: src[0], scale, dst_lo_hi_sel: half, old_vdst_ty, src0_ty, scale_ty, res, ..Default::default() }),
            (Small::Fp4, Wide::F16) => alloc::boxed::Box::new(CvtScaleF32PkFp4F16Op { old_vdst: old, src: src[0], scale, dst_sel_index: index, old_vdst_ty, src_ty: src0_ty, scale_ty, res, ..Default::default() }),
            (Small::Fp8, Wide::Bf16) => alloc::boxed::Box::new(CvtScaleF32PkFp8Bf16Op { old_vdst: old, src0: src[0], scale, dst_lo_hi_sel: half, old_vdst_ty, src0_ty, scale_ty, res, ..Default::default() }),
            (Small::Bf8, Wide::Bf16) => alloc::boxed::Box::new(CvtScaleF32PkBf8Bf16Op { old_vdst: old, src0: src[0], scale, dst_lo_hi_sel: half, old_vdst_ty, src0_ty, scale_ty, res, ..Default::default() }),
            (Small::Fp4, Wide::Bf16) => alloc::boxed::Box::new(CvtScaleF32PkFp4Bf16Op { old_vdst: old, src: src[0], scale, dst_sel_index: index, old_vdst_ty, src_ty: src0_ty, scale_ty, res, ..Default::default() }),
        })
    }

    /// `a` and `b` (f32) into the `word`th half of `old`: `rocdl.cvt.pk.<kind>.f32`; with `stochastic`,
    /// `a` rounded by the bits of `b` into the `word`th byte: `rocdl.cvt.sr.<kind>.f32`
    fn from_f32<'a>(self, stochastic: bool, a: ValueId, b: ValueId, old: ValueId, word: i64, ty: impl Fn(ValueId) -> Type<'a>) -> Option<Made<'a>> {
        use mlirformat::rocdl::*;
        let (src_a_ty, src_b_ty, old_ty, res) = (ty(a), ty(b), ty(old), Type::int(32));
        Some(match (self, stochastic) {
            (Small::Fp8, false) => alloc::boxed::Box::new(CvtPkFp8F32Op { src_a: a, src_b: b, old, word_sel: Attribute::Bool(word != 0), src_a_ty, src_b_ty, old_ty, res, ..Default::default() }),
            (Small::Bf8, false) => alloc::boxed::Box::new(CvtPkBf8F32Op { src_a: a, src_b: b, old, word_sel: Attribute::Bool(word != 0), src_a_ty, src_b_ty, old_ty, res, ..Default::default() }),
            (Small::Fp8, true) => alloc::boxed::Box::new(CvtSrFp8F32Op { src_a: a, src_b: b, old, byte_sel: Attribute::i32(word), src_a_ty, src_b_ty, old_ty, res, ..Default::default() }),
            (Small::Bf8, true) => alloc::boxed::Box::new(CvtSrBf8F32Op { src_a: a, src_b: b, old, byte_sel: Attribute::i32(word), src_a_ty, src_b_ty, old_ty, res, ..Default::default() }),
            (Small::Fp4, _) => return None,
        })
    }
}

pub struct AmdgpuCvtToRocdl;

#[patterns(converter, options = AmdgpuRocdlOptions)]
impl AmdgpuCvtToRocdl {
    fn c32(cr: &mut Cr<'_, '_, '_>, v: i64) -> ValueId {
        cr.llvm_constant(Attribute::i32(v), Type::int(32))
    }

    fn bitcast<'a>(cr: &mut Cr<'_, 'a, '_>, v: ValueId, t: Type<'a>) -> ValueId {
        cr.emit(llvm::BitcastOp { arg: v, arg_ty: cr.ty(v), res: t, ..Default::default() })
    }

    /// `src` (`n` elements, or a scalar) at the front of a vector of type `wide`, the rest zero or undefined
    fn widen<'a>(cr: &mut Cr<'_, 'a, '_>, src: ValueId, n: Option<i64>, wide: Type<'a>, zero: bool) -> ValueId {
        let mut long = if zero { cr.emit(llvm::ZeroOp { res: wide.clone(), ..Default::default() }) } else { cr.emit(llvm::UndefOp { res: wide.clone(), ..Default::default() }) };
        let elem = wide.element_type().clone();
        match n {
            None => {
                let c = Self::c32(cr, 0);
                long = cr.emit(llvm::InsertElementOp { vector: long, value: src, position: c, value_ty: cr.ty(src), position_ty: cr.ty(c), res: wide, ..Default::default() });
            }
            Some(n) => {
                for i in 0..n {
                    let c = Self::c32(cr, i);
                    let e = cr.emit(llvm::ExtractElementOp { vector: src, position: c, vector_ty: cr.ty(src), position_ty: cr.ty(c), res: elem.clone(), ..Default::default() });
                    long = cr.emit(llvm::InsertElementOp { vector: long, value: e, position: c, value_ty: cr.ty(e), position_ty: cr.ty(c), res: wide.clone(), ..Default::default() });
                }
            }
        }
        long
    }

    fn vec_len(t: &Type<'_>) -> Option<i64> {
        match t {
            Type::Shaped(s) if s.kind == ShapedKind::Vector => t.element_count().map(|n| n as i64),
            _ => None,
        }
    }

    #[convert(amdgpu::ExtPackedFp8Op)]
    fn ext_packed_fp8<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>], o: AmdgpuRocdlOptions, ext: amdgpu::ExtPackedFp8Op<'a>) -> bool {
        let chipset = o.chipset;
        let body = &cr.rw.body;
        let (src_ty, res_ty) = (body[body[op].operands()[0]].ty.clone(), body[body[op].results[0]].ty.clone());
        let Some(kind) = Small::of_chipset(chipset, src_ty.element_type()) else { return false };
        let Some(f32t) = cr.converted(&res_ty) else { return false };
        let Some(index) = AmdgpuOperands::int_of(&ext.index) else { return false };
        cr.rw.set_before(op);
        let mut src = operands[0][0];
        let n = Self::vec_len(&src_ty);
        if n.is_none_or(|n| n < 4) {
            src = Self::widen(cr, src, n, Type::vector(&[4], &[false], Type::int(8)), false);
        }
        let i32src = Self::bitcast(cr, src, Type::int(32));
        let Some(cvt) = kind.to_f32(Self::vec_len(&res_ty).is_some(), i32src, Type::int(32), index, f32t) else { return false };
        let r = cr.emit_box(cvt);
        cr.replace(op, vec![vec![r]]);
        true
    }

    #[convert(amdgpu::ScaledExtPackedOp)]
    fn scaled_ext_packed<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>], o: AmdgpuRocdlOptions, ext: amdgpu::ScaledExtPackedOp<'a>) -> bool {
        let chipset = o.chipset;
        if chipset != GFX950 {
            return false;
        }
        let body = &cr.rw.body;
        let (src_ty, res_ty) = (body[body[op].operands()[0]].ty.clone(), body[body[op].results[0]].ty.clone());
        let (Some(kind), Some(dst)) = (Small::ocp(src_ty.element_type()), wide(res_ty.element_type())) else { return false };
        let Some(index) = AmdgpuOperands::int_of(&ext.index) else { return false };
        let packed = match kind {
            Small::Fp4 => Type::vector(&[8], &[false], Type::int(4)),
            _ => Type::vector(&[4], &[false], Type::int(8)),
        };
        cr.rw.set_before(op);
        let (mut src, scale) = (operands[0][0], operands[1][0]);
        let n = Self::vec_len(&src_ty).unwrap_or(1);
        if Some(n) < Self::vec_len(&packed) {
            src = Self::widen(cr, src, Some(n), packed, true);
        }
        let i32src = Self::bitcast(cr, src, Type::int(32));
        let scale_ty = cr.ty(scale);
        let r = cr.emit_box(kind.scaled_ext(dst, i32src, Type::int(32), scale, scale_ty, index, res_ty));
        cr.replace(op, vec![vec![r]]);
        true
    }

    #[convert(amdgpu::PackedScaledTruncOp)]
    fn packed_scaled_trunc<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>], o: AmdgpuRocdlOptions, trunc: amdgpu::PackedScaledTruncOp<'a>) -> bool {
        let chipset = o.chipset;
        if chipset != GFX950 {
            return false;
        }
        let body = &cr.rw.body;
        let (src_ty, res_ty) = (body[body[op].operands()[0]].ty.clone(), body[body[op].results[0]].ty.clone());
        let src_elem = src_ty.element_type().clone();
        let (Some(kind), Some(srcn)) = (Small::ocp(res_ty.element_type()), wide(&src_elem)) else { return false };
        let (Some(index), Some(res)) = (AmdgpuOperands::int_of(&trunc.index), cr.converted(&res_ty)) else { return false };
        let int_ty = match kind {
            Small::Fp4 => Type::int(32),
            _ => Type::vector(&[2], &[false], Type::int(16)),
        };
        cr.rw.set_before(op);
        let (mut src, scale) = (operands[0][0], operands[1][0]);
        let existing = match operands.get(2).and_then(|e| e.first()) {
            Some(e) => Self::bitcast(cr, *e, int_ty.clone()),
            None => cr.emit(llvm::ZeroOp { res: int_ty.clone(), ..Default::default() }),
        };
        if Self::vec_len(&src_ty).is_some_and(|n| n < 2) {
            let c0 = Self::c32(cr, 0);
            let e0 = cr.emit(llvm::ExtractElementOp { vector: src, position: c0, vector_ty: cr.ty(src), position_ty: cr.ty(c0), res: src_elem.clone(), ..Default::default() });
            let v2 = Type::vector(&[2], &[false], src_elem.clone());
            let z = cr.emit(llvm::ZeroOp { res: v2.clone(), ..Default::default() });
            src = cr.emit(llvm::InsertElementOp { vector: z, value: e0, position: c0, value_ty: cr.ty(e0), position_ty: cr.ty(c0), res: v2, ..Default::default() });
        }
        let mut ops = Vec::new();
        if srcn == Wide::F32 {
            let (c0, c1) = (Self::c32(cr, 0), Self::c32(cr, 1));
            ops.push(cr.emit(llvm::ExtractElementOp { vector: src, position: c0, vector_ty: cr.ty(src), position_ty: cr.ty(c0), res: src_elem.clone(), ..Default::default() }));
            ops.push(cr.emit(llvm::ExtractElementOp { vector: src, position: c1, vector_ty: cr.ty(src), position_ty: cr.ty(c1), res: src_elem, ..Default::default() }));
        } else {
            ops.push(src);
        }
        let body = &*cr.rw.body;
        let Some(cvt) = kind.scaled_trunc(srcn, existing, &ops, scale, index, int_ty, |v| body[v].ty.clone()) else { return false };
        let r = cr.emit_box(cvt);
        let r = Self::bitcast(cr, r, res);
        cr.replace(op, vec![vec![r]]);
        true
    }

    fn existing_i32(cr: &mut Cr<'_, '_, '_>, existing: Option<ValueId>) -> ValueId {
        match existing {
            Some(e) => Self::bitcast(cr, e, Type::int(32)),
            None => cr.emit(llvm::UndefOp { res: Type::int(32), ..Default::default() }),
        }
    }

    #[convert(amdgpu::PackedTrunc2xFp8Op)]
    fn packed_trunc_2xfp8<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>], o: AmdgpuRocdlOptions, trunc: amdgpu::PackedTrunc2xFp8Op<'a>) -> bool {
        let chipset = o.chipset;
        let res_ty = cr.rw.body[cr.rw.body[op].results[0]].ty.clone();
        let Some(kind) = Small::of_chipset(chipset, res_ty.element_type()) else { return false };
        let (Some(word), Some(res)) = (AmdgpuOperands::int_of(&trunc.word_index), cr.converted(&res_ty)) else { return false };
        let seg = AmdgpuOperands::new(cr, op, operands);
        let (a, b, existing) = (seg.one(0), seg.one(1), seg.one(2));
        let Some(a) = a else { return false };
        cr.rw.set_before(op);
        let b = match b {
            Some(b) => b,
            None => {
                let t = cr.rw.body[a].ty.clone();
                cr.emit(llvm::UndefOp { res: t, ..Default::default() })
            }
        };
        let existing = Self::existing_i32(cr, existing);
        let body = &*cr.rw.body;
        let Some(cvt) = kind.from_f32(false, a, b, existing, word, |v| body[v].ty.clone()) else { return false };
        let r = cr.emit_box(cvt);
        let r = Self::bitcast(cr, r, res);
        cr.replace(op, vec![vec![r]]);
        true
    }

    #[convert(amdgpu::PackedStochRoundFp8Op)]
    fn packed_stoch_round_fp8<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>], o: AmdgpuRocdlOptions, round: amdgpu::PackedStochRoundFp8Op<'a>) -> bool {
        let chipset = o.chipset;
        let res_ty = cr.rw.body[cr.rw.body[op].results[0]].ty.clone();
        let Some(kind) = Small::of_chipset(chipset, res_ty.element_type()) else { return false };
        let (Some(store), Some(res)) = (AmdgpuOperands::int_of(&round.store_index), cr.converted(&res_ty)) else { return false };
        cr.rw.set_before(op);
        let existing = Self::existing_i32(cr, operands.get(2).and_then(|e| e.first()).copied());
        let body = &*cr.rw.body;
        let Some(cvt) = kind.from_f32(true, operands[0][0], operands[1][0], existing, store, |v| body[v].ty.clone()) else { return false };
        let r = cr.emit_box(cvt);
        let r = Self::bitcast(cr, r, res);
        cr.replace(op, vec![vec![r]]);
        true
    }
}
