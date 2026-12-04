use alloc::vec;
use alloc::vec::Vec;

use crate::{map_to_llvm, LlvmAttrs, LlvmTarget, MapFlags};
use crate::{ops, patterns};
use mlirformat::arith::CmpIPredicate;
use mlirformat::{arith, llvm, Attribute, Type};

use crate::llvm_fastmath;
use crate::{ConversionRewriter, LlvmPatterns, OpId, ValueId};
use mlirformat::{ApInt, Const, Scalar};
use mlirformat::llvm_types::LlvmType;
use crate::prelude::*;

struct Ar<'c, 'r, 'a, 'p> {
    cr: &'c mut ConversionRewriter<'r, 'a, 'p>,
    ty: Type<'a>,
}

impl Ar<'_, '_, '_, '_> {
    fn int(&mut self, v: i128) -> ValueId {
        let ty = self.ty.clone();
        let e = ty.element_type().clone();
        let w = e.int_width().map_or(64, |w| w.0);
        let value: Attribute = match &ty {
            Type::Shaped(_) => Const::splat(Scalar::Int(ApInt::new(w, v)), ty.clone()).into(),
            _ => Const::int(ApInt::new(w, v), e).into(),
        };
        self.cr.emit(arith::Constant { value, result: ty, ..Default::default() })
    }

    fn cmp(&mut self, pred: i64, l: ValueId, r: ValueId) -> ValueId {
        let ty = self.cr.rw.body[l].ty.clone().with_element(Type::I1);
        self.cr.emit(arith::CmpI { predicate: arith::CmpIPredicate::try_from((pred) as i64).expect("case"), lhs: l, rhs: r, ty: self.cr.ty(l), result: ty, ..Default::default() })
    }

    fn add(&mut self, l: ValueId, r: ValueId) -> ValueId {
        let ty = self.cr.rw.body[l].ty.clone();
        self.cr.emit(arith::AddI { lhs: l, rhs: r, result: ty, ..Default::default() })
    }

    fn sub(&mut self, l: ValueId, r: ValueId) -> ValueId {
        let ty = self.cr.rw.body[l].ty.clone();
        self.cr.emit(arith::SubI { lhs: l, rhs: r, result: ty, ..Default::default() })
    }

    fn mul(&mut self, l: ValueId, r: ValueId) -> ValueId {
        let ty = self.cr.rw.body[l].ty.clone();
        self.cr.emit(arith::MulI { lhs: l, rhs: r, result: ty, ..Default::default() })
    }

    fn div(&mut self, l: ValueId, r: ValueId) -> ValueId {
        let ty = self.cr.rw.body[l].ty.clone();
        self.cr.emit(arith::DivSI { lhs: l, rhs: r, result: ty, ..Default::default() })
    }

    fn divui(&mut self, l: ValueId, r: ValueId) -> ValueId {
        let ty = self.cr.rw.body[l].ty.clone();
        self.cr.emit(arith::DivUI { lhs: l, rhs: r, result: ty, ..Default::default() })
    }

    fn and(&mut self, l: ValueId, r: ValueId) -> ValueId {
        let ty = self.cr.rw.body[l].ty.clone();
        self.cr.emit(arith::AndI { lhs: l, rhs: r, result: ty, ..Default::default() })
    }

    fn select(&mut self, c: ValueId, a: ValueId, b: ValueId) -> ValueId {
        let ty = self.ty.clone();
        self.cr.emit(arith::Select { condition: c, true_value: a, false_value: b, condition_ty: self.cr.ty(c), result: ty, ..Default::default() })
    }
}

pub struct ArithToLlvm;

#[patterns(converter, builder = Self::ar)]
#[map(mlirformat::arith::TruncF => mlirformat::llvm::FPTruncOp, via = map_to_llvm(MapFlags::FP | MapFlags::UNCONSTRAINED))]
#[map(mlirformat::arith::AddF => mlirformat::llvm::FAddOp, via = map_to_llvm(MapFlags::FASTMATH | MapFlags::FP | MapFlags::UNCONSTRAINED))]
#[map(mlirformat::arith::AddI => mlirformat::llvm::AddOp, via = map_to_llvm(MapFlags::OVERFLOW))]
#[map(mlirformat::arith::AndI => mlirformat::llvm::AndOp, via = map_to_llvm(MapFlags::NONE))]
#[map(mlirformat::arith::Bitcast => mlirformat::llvm::BitcastOp, via = map_to_llvm(MapFlags::NONE))]
#[map(mlirformat::arith::DivF => mlirformat::llvm::FDivOp, via = map_to_llvm(MapFlags::FASTMATH | MapFlags::FP | MapFlags::UNCONSTRAINED))]
#[map(mlirformat::arith::DivSI => mlirformat::llvm::SDivOp, via = map_to_llvm(MapFlags::NONE))]
#[map(mlirformat::arith::DivUI => mlirformat::llvm::UDivOp, via = map_to_llvm(MapFlags::NONE))]
#[map(mlirformat::arith::ExtF => mlirformat::llvm::FPExtOp, via = map_to_llvm(MapFlags::FP))]
#[map(mlirformat::arith::ExtSI => mlirformat::llvm::SExtOp, via = map_to_llvm(MapFlags::NONE))]
#[map(mlirformat::arith::FPToSI => mlirformat::llvm::FPToSIOp, via = map_to_llvm(MapFlags::FP))]
#[map(mlirformat::arith::FPToUI => mlirformat::llvm::FPToUIOp, via = map_to_llvm(MapFlags::FP))]
#[map(mlirformat::arith::MaximumF => mlirformat::llvm::MaximumOp, via = map_to_llvm(MapFlags::FASTMATH | MapFlags::FP))]
#[map(mlirformat::arith::MaxNumF => mlirformat::llvm::MaxNumOp, via = map_to_llvm(MapFlags::FASTMATH | MapFlags::FP))]
#[map(mlirformat::arith::MaxSI => mlirformat::llvm::SMaxOp, via = map_to_llvm(MapFlags::NONE))]
#[map(mlirformat::arith::MaxUI => mlirformat::llvm::UMaxOp, via = map_to_llvm(MapFlags::NONE))]
#[map(mlirformat::arith::MinimumF => mlirformat::llvm::MinimumOp, via = map_to_llvm(MapFlags::FASTMATH | MapFlags::FP))]
#[map(mlirformat::arith::MinNumF => mlirformat::llvm::MinNumOp, via = map_to_llvm(MapFlags::FASTMATH | MapFlags::FP))]
#[map(mlirformat::arith::MinSI => mlirformat::llvm::SMinOp, via = map_to_llvm(MapFlags::NONE))]
#[map(mlirformat::arith::MinUI => mlirformat::llvm::UMinOp, via = map_to_llvm(MapFlags::NONE))]
#[map(mlirformat::arith::MulF => mlirformat::llvm::FMulOp, via = map_to_llvm(MapFlags::FASTMATH | MapFlags::FP | MapFlags::UNCONSTRAINED))]
#[map(mlirformat::arith::MulI => mlirformat::llvm::MulOp, via = map_to_llvm(MapFlags::OVERFLOW))]
#[map(mlirformat::arith::NegF => mlirformat::llvm::FNegOp, via = map_to_llvm(MapFlags::FASTMATH | MapFlags::FP))]
#[map(mlirformat::arith::OrI => mlirformat::llvm::OrOp, via = map_to_llvm(MapFlags::NONE))]
#[map(mlirformat::arith::RemF => mlirformat::llvm::FRemOp, via = map_to_llvm(MapFlags::FASTMATH | MapFlags::FP))]
#[map(mlirformat::arith::RemSI => mlirformat::llvm::SRemOp, via = map_to_llvm(MapFlags::NONE))]
#[map(mlirformat::arith::RemUI => mlirformat::llvm::URemOp, via = map_to_llvm(MapFlags::NONE))]
#[map(mlirformat::arith::Select => mlirformat::llvm::SelectOp, via = map_to_llvm(MapFlags::NONE))]
#[map(mlirformat::arith::ShLI => mlirformat::llvm::ShlOp, via = map_to_llvm(MapFlags::OVERFLOW))]
#[map(mlirformat::arith::ShRSI => mlirformat::llvm::AShrOp, via = map_to_llvm(MapFlags::NONE))]
#[map(mlirformat::arith::ShRUI => mlirformat::llvm::LShrOp, via = map_to_llvm(MapFlags::NONE))]
#[map(mlirformat::arith::SIToFP => mlirformat::llvm::SIToFPOp, via = map_to_llvm(MapFlags::NONE))]
#[map(mlirformat::arith::SubF => mlirformat::llvm::FSubOp, via = map_to_llvm(MapFlags::FASTMATH | MapFlags::FP | MapFlags::UNCONSTRAINED))]
#[map(mlirformat::arith::SubI => mlirformat::llvm::SubOp, via = map_to_llvm(MapFlags::OVERFLOW))]
#[map(mlirformat::arith::TruncI => mlirformat::llvm::TruncOp, via = map_to_llvm(MapFlags::OVERFLOW))]
#[map(mlirformat::arith::XOrI => mlirformat::llvm::XOrOp, via = map_to_llvm(MapFlags::NONE))]
impl ArithToLlvm {
    #[convert(arith::Bitcast, benefit = 10)]
    fn identity_bitcast<'a>(cr: &mut ConversionRewriter<'_, '_, '_>, op: OpId, operands: &[Vec<ValueId>], _: arith::Bitcast<'a>) -> bool {
        let Some([src]) = ConversionRewriter::one_to_one(operands).as_deref().map(|s| <[ValueId; 1]>::try_from(s).ok()).flatten() else { return false };
        let res = cr.type_converter().and_then(|tc| tc.convert(&cr.rw.body[cr.rw.body[op].results[0]].ty));
        if res.as_ref() != Some(&cr.rw.body[src].ty) {
            return false;
        }
        cr.replace_values(op, &[src]);
        true
    }

    #[convert(arith::Constant)]
    fn constant<'a>(cr: &mut ConversionRewriter<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>], constant: arith::Constant<'a>) -> bool {
        let Some(operands) = ConversionRewriter::one_to_one(operands) else { return false };
        let attrs = LlvmAttrs { value: Some(constant.value), ..LlvmAttrs::default() };
        cr.one_to_one_rewrite(op, crate::map_target!(mlirformat::llvm::ConstantOp), &operands, &attrs)
    }

    /// `op` as `to`, a cast keeping `op`'s `nonNeg` (checking the float types of one to a float)
    fn nneg_cast<'a>(cr: &mut ConversionRewriter<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>], non_neg: bool, fp: bool, to: LlvmTarget<'a>) -> bool {
        if fp && cr.unsupported_fp_op(op) {
            return false;
        }
        let Some(ops) = ConversionRewriter::one_to_one(operands) else { return false };
        let attrs = LlvmAttrs { non_neg, ..LlvmAttrs::default() };
        cr.vector_one_to_one(op, to, &ops, &attrs)
    }

    #[convert(arith::ExtUI)]
    fn extui<'a>(cr: &mut ConversionRewriter<'_, '_, '_>, op: OpId, operands: &[Vec<ValueId>], ext: arith::ExtUI<'a>) -> bool {
        Self::nneg_cast(cr, op, operands, ext.non_neg, false, crate::map_target!(mlirformat::llvm::ZExtOp))
    }

    #[convert(arith::UIToFP)]
    fn uitofp<'a>(cr: &mut ConversionRewriter<'_, '_, '_>, op: OpId, operands: &[Vec<ValueId>], cast: arith::UIToFP<'a>) -> bool {
        Self::nneg_cast(cr, op, operands, cast.non_neg, true, crate::map_target!(mlirformat::llvm::UIToFPOp))
    }

    /// `ext` widens; `non_neg`: the cast's `nneg`, carried to a widening `zext`
    fn index_cast<'a>(cr: &mut ConversionRewriter<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>], ext: crate::LlvmTarget<'a>, non_neg: bool) -> bool {
        let Some([src]) = ConversionRewriter::one_to_one(operands).and_then(|s| <[ValueId; 1]>::try_from(s).ok()) else { return false };
        let Some(tc) = cr.type_converter() else { return false };
        let b = &*cr.rw.body;
        let res_ty = b[b[op].results[0]].ty.clone();
        let in_ty = b[b[op].operands()[0]].ty.clone();
        if matches!(&in_ty, Type::Shaped(s) if s.kind == mlirformat::ShapedKind::MemRef) {
            cr.replace_values(op, &[src]);
            return true;
        }
        let (Some(t), Some(s)) = (tc.convert(res_ty.element_type()), tc.convert(in_ty.element_type())) else { return false };
        let (tb, sb) = (t.bit_width(), s.bit_width());
        if tb == sb {
            cr.replace_values(op, &[src]);
            return true;
        }
        let to = if tb < sb { crate::map_target!(llvm::TruncOp) } else { ext };
        let attrs = crate::LlvmAttrs { non_neg: non_neg && tb > sb, ..Default::default() };
        if !matches!(LlvmType::try_from(&cr.rw.body[src].ty), Ok(LlvmType::Array(..))) {
            let Some(target) = tc.convert(&res_ty) else { return false };
            let new = to.make(cr.rw.body, &[src], target, &attrs);
            cr.replace_box(op, new);
            return true;
        }
        if !matches!(res_ty, Type::Shaped(_)) {
            return false;
        }
        cr.unroll_vectors(op, &[src], |cr, ty, p| cr.llvm_op(to, p, ty, &attrs))
    }

    #[convert(arith::IndexCast)]
    fn index_cast_si<'a>(cr: &mut ConversionRewriter<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>], _: arith::IndexCast<'a>) -> bool {
        Self::index_cast(cr, op, operands, crate::map_target!(llvm::SExtOp), false)
    }

    #[convert(arith::IndexCastUI)]
    fn index_cast_ui<'a>(cr: &mut ConversionRewriter<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>], cast: arith::IndexCastUI<'a>) -> bool {
        Self::index_cast(cr, op, operands, crate::map_target!(llvm::ZExtOp), cast.non_neg)
    }

    #[convert(arith::SubUIExtended)]
    fn subui_extended<'a>(cr: &mut ConversionRewriter<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>], _: arith::SubUIExtended<'a>) -> bool {
        Self::with_overflow(cr, op, operands, |l, r, ty, res| alloc::boxed::Box::new(llvm::USubWithOverflowOp { operand0: l, operand1: r, operand0_ty: ty.clone(), operand1_ty: ty, res, ..Default::default() }))
    }

    #[convert(arith::ConvertF)]
    fn convertf<'a>(cr: &mut ConversionRewriter<'_, '_, '_>, op: OpId, operands: &[Vec<ValueId>], _: arith::ConvertF<'a>) -> bool {
        if cr.unsupported_fp_op(op) {
            return false;
        }
        let Some([src]) = ConversionRewriter::one_to_one(operands).and_then(|s| <[ValueId; 1]>::try_from(s).ok()) else { return false };
        let Some(target) = cr.converted_result(op) else { return false };
        if !matches!(LlvmType::try_from(&cr.rw.body[src].ty), Ok(LlvmType::Array(..))) {
            let r = Self::via_f32(cr, target, src);
            cr.replace_values(op, &[r]);
            return true;
        }
        let res_ty = cr.rw.body[cr.rw.body[op].results[0]].ty.clone();
        if !matches!(res_ty, Type::Shaped(_)) {
            return false;
        }
        cr.unroll_vectors(op, &[src], |cr, ty, p| Self::via_f32(cr, ty, p[0]))
    }

    fn via_f32<'a>(cr: &mut ConversionRewriter<'_, 'a, '_>, ty: Type<'a>, v: ValueId) -> ValueId {
        let f32_ty = ty.with_element(Type::Float(mlirformat::FloatKind::F32));
        let ext = cr.emit(llvm::FPExtOp { arg: v, arg_ty: cr.ty(v), res: f32_ty, ..Default::default() });
        cr.emit(llvm::FPTruncOp { arg: ext, arg_ty: cr.ty(ext), res: ty, ..Default::default() })
    }

    #[convert(arith::AddUIExtended)]
    fn addui_extended<'a>(cr: &mut ConversionRewriter<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>], _: arith::AddUIExtended<'a>) -> bool {
        Self::with_overflow(cr, op, operands, |l, r, ty, res| alloc::boxed::Box::new(llvm::UAddWithOverflowOp { operand0: l, operand1: r, operand0_ty: ty.clone(), operand1_ty: ty, res, ..Default::default() }))
    }

    /// `make(lhs, rhs, operand type, {sum, overflow} type)`: the llvm `*.with.overflow` intrinsic
    fn with_overflow<'a>(cr: &mut ConversionRewriter<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>], make: fn(ValueId, ValueId, Type<'a>, Type<'a>) -> alloc::boxed::Box<dyn mlirformat::Op<'a> + 'a>) -> bool {
        let Some(ops) = ConversionRewriter::one_to_one(operands) else { return false };
        let ty = cr.rw.body[ops[0]].ty.clone();
        if !LlvmType::compatible(&ty) || matches!(LlvmType::try_from(&ty), Ok(LlvmType::Array(..))) {
            return false;
        }
        let Some(tc) = cr.type_converter() else { return false };
        let b = &*cr.rw.body;
        let (sum_ty, ovf_ty) = (b[b[op].results[0]].ty.clone(), b[b[op].results[1]].ty.clone());
        let Some(ovf) = tc.convert(&ovf_ty) else { return false };
        let st = LlvmType::literal(vec![sum_ty, ovf]);
        let r = cr.emit_box(make(ops[0], ops[1], ty, st));
        let (s, o) = (cr.extract(r, &[0]), cr.extract(r, &[1]));
        cr.replace_values(op, &[s, o]);
        true
    }

    fn mul_extended<'a>(cr: &mut ConversionRewriter<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>], signed: bool) -> bool {
        let Some(ops) = ConversionRewriter::one_to_one(operands) else { return false };
        let ty = cr.rw.body[ops[0]].ty.clone();
        if !LlvmType::compatible(&ty) || matches!(LlvmType::try_from(&ty), Ok(LlvmType::Array(..))) {
            return false;
        }
        let Some(w) = ty.bit_width() else { return false };
        let (wide, shift): (Type, Attribute) = match &ty {
            Type::Integer { .. } => (Type::int(2 * w), Const::int(ApInt::new(2 * w, w as i128), Type::int(2 * w)).into()),
            _ => {
                let wt = ty.with_element(Type::int(2 * w));
                (wt.clone(), Const::splat(Scalar::Int(ApInt::new(2 * w, w as i128)), wt).into())
            }
        };
        let ext = if signed { crate::map_target!(llvm::SExtOp) } else { crate::map_target!(llvm::ZExtOp) };
        let none = crate::LlvmAttrs::default();
        let l = cr.llvm_op(ext, &[ops[0]], wide.clone(), &none);
        let r = cr.llvm_op(ext, &[ops[1]], wide.clone(), &none);
        let m = cr.emit(llvm::MulOp { lhs: l, rhs: r, res: wide.clone(), ..Default::default() });
        let low = cr.emit(llvm::TruncOp { arg: m, arg_ty: cr.ty(m), res: ty.clone(), ..Default::default() });
        let s = cr.llvm_constant(shift, wide.clone());
        let h = cr.emit(llvm::LShrOp { lhs: m, rhs: s, res: wide, ..Default::default() });
        let high = cr.emit(llvm::TruncOp { arg: h, arg_ty: cr.ty(h), res: ty, ..Default::default() });
        cr.replace_values(op, &[low, high]);
        true
    }

    #[convert(arith::MulSIExtended)]
    fn mulsi_extended<'a>(cr: &mut ConversionRewriter<'_, '_, '_>, op: OpId, operands: &[Vec<ValueId>], _: arith::MulSIExtended<'a>) -> bool {
        Self::mul_extended(cr, op, operands, true)
    }

    #[convert(arith::MulUIExtended)]
    fn mului_extended<'a>(cr: &mut ConversionRewriter<'_, '_, '_>, op: OpId, operands: &[Vec<ValueId>], _: arith::MulUIExtended<'a>) -> bool {
        Self::mul_extended(cr, op, operands, false)
    }

    /// `make(lhs, rhs, operand type, result type)`: the llvm compare
    fn cmp<'a>(cr: &mut ConversionRewriter<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>], float: bool, make: &dyn Fn(ValueId, ValueId, Type<'a>, Type<'a>) -> alloc::boxed::Box<dyn mlirformat::Op<'a> + 'a>) -> bool {
        let Some(ops) = ConversionRewriter::one_to_one(operands) else { return false };
        let [l, r] = ops[..] else { return false };
        if float && cr.unsupported_float(&cr.rw.body[cr.rw.body[op].operands()[0]].ty.clone()) {
            return false;
        }
        let Some(tc) = cr.type_converter() else { return false };
        let b = &*cr.rw.body;
        let res_ty = b[b[op].results[0]].ty.clone();
        if !matches!(LlvmType::try_from(&cr.rw.body[l].ty), Ok(LlvmType::Array(..))) {
            let Some(t) = tc.convert(&res_ty) else { return false };
            let new = make(l, r, cr.ty(l), t);
            cr.replace_box(op, new);
            return true;
        }
        if !matches!(res_ty, Type::Shaped(_)) {
            return false;
        }
        cr.unroll_vectors(op, &ops, |cr, ty, p| {
            let lt = cr.ty(p[0]);
            cr.emit_box(make(p[0], p[1], lt, ty))
        })
    }

    #[convert(arith::CmpI)]
    fn cmpi<'a>(cr: &mut ConversionRewriter<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>], c: arith::CmpI<'a>) -> bool {
        // arith's and llvm's predicates are listed in one order
        let Ok(predicate) = llvm::ICmpPredicate::try_from(c.predicate as i64) else { return false };
        Self::cmp(cr, op, operands, false, &|lhs, rhs, lhs_ty, res| alloc::boxed::Box::new(llvm::ICmpOp { lhs, rhs, predicate, lhs_ty, res, ..Default::default() }))
    }

    #[convert(arith::CmpF)]
    fn cmpf<'a>(cr: &mut ConversionRewriter<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>], c: arith::CmpF<'a>) -> bool {
        let Ok(predicate) = llvm::FCmpPredicate::try_from(c.predicate as i64) else { return false };
        let fastmath_flags = Some(llvm_fastmath(c.fastmath.as_ref()));
        Self::cmp(cr, op, operands, true, &|lhs, rhs, lhs_ty, res| alloc::boxed::Box::new(llvm::FCmpOp { lhs, rhs, predicate, fastmath_flags: fastmath_flags.clone(), lhs_ty, res, ..Default::default() }))
    }

    fn ar<'c, 'r, 'a, 'p>(cr: &'c mut ConversionRewriter<'r, 'a, 'p>, op: OpId) -> Ar<'c, 'r, 'a, 'p> {
        let ty = cr.rw.body[cr.rw.body[op].operands()[0]].ty.clone();
        Ar { cr, ty }
    }

    #[convert(arith::CeilDivUI, untyped)]
    #[ops(b)]
    fn ceildivui(b: &mut Ar<'_, '_, '_, '_>, x: ValueId, y: ValueId) -> ValueId {
        let zero = b.int(0);
        let is_zero = b.cmp(CmpIPredicate::eq as i64, x, zero);
        let one = b.int(1);
        let q = b.divui(x - one, y);
        b.select(is_zero, zero, q + one)
    }

    #[convert(arith::CeilDivSI, untyped)]
    #[ops(b)]
    fn ceildivsi(b: &mut Ar<'_, '_, '_, '_>, x: ValueId, y: ValueId) -> ValueId {
        let zero = b.int(0);
        let one = b.int(1);
        let q = x / y;
        let inexact = b.cmp(CmpIPredicate::ne as i64, x, q * y);
        let same_sign = b.cmp(CmpIPredicate::eq as i64, b.cmp(CmpIPredicate::slt as i64, x, zero), b.cmp(CmpIPredicate::slt as i64, y, zero));
        let cond = inexact & same_sign;
        b.select(cond, q + one, q)
    }

    #[convert(arith::FloorDivSI, untyped)]
    #[ops(b)]
    fn floordivsi(b: &mut Ar<'_, '_, '_, '_>, x: ValueId, y: ValueId) -> ValueId {
        let q = x / y;
        let inexact = b.cmp(CmpIPredicate::ne as i64, x, q * y);
        let zero = b.int(0);
        let opposite = b.cmp(CmpIPredicate::ne as i64, b.cmp(CmpIPredicate::slt as i64, x, zero), b.cmp(CmpIPredicate::slt as i64, y, zero));
        let cond = inexact & opposite;
        let minus_one = b.int(-1);
        b.select(cond, q + minus_one, q)
    }

    #[convert(arith::TruncF)]
    fn truncf<'a>(cr: &mut ConversionRewriter<'_, '_, '_>, op: OpId, operands: &[Vec<ValueId>], x: arith::TruncF<'a>) -> bool {
        Self::constrained(cr, op, operands, x.roundingmode, crate::map_target!(mlirformat::llvm::ConstrainedFPTruncIntr))
    }

    #[convert(arith::AddF)]
    fn constrained_addf<'a>(cr: &mut ConversionRewriter<'_, '_, '_>, op: OpId, operands: &[Vec<ValueId>], x: arith::AddF<'a>) -> bool {
        Self::constrained(cr, op, operands, x.roundingmode, crate::map_target!(mlirformat::llvm::ConstrainedFAddIntr))
    }

    #[convert(arith::SubF)]
    fn constrained_subf<'a>(cr: &mut ConversionRewriter<'_, '_, '_>, op: OpId, operands: &[Vec<ValueId>], x: arith::SubF<'a>) -> bool {
        Self::constrained(cr, op, operands, x.roundingmode, crate::map_target!(mlirformat::llvm::ConstrainedFSubIntr))
    }

    #[convert(arith::MulF)]
    fn constrained_mulf<'a>(cr: &mut ConversionRewriter<'_, '_, '_>, op: OpId, operands: &[Vec<ValueId>], x: arith::MulF<'a>) -> bool {
        Self::constrained(cr, op, operands, x.roundingmode, crate::map_target!(mlirformat::llvm::ConstrainedFMulIntr))
    }

    #[convert(arith::DivF)]
    fn constrained_divf<'a>(cr: &mut ConversionRewriter<'_, '_, '_>, op: OpId, operands: &[Vec<ValueId>], x: arith::DivF<'a>) -> bool {
        Self::constrained(cr, op, operands, x.roundingmode, crate::map_target!(mlirformat::llvm::ConstrainedFDivIntr))
    }

    /// `op` with a `roundingmode` as the constrained intrinsic `to`
    pub(crate) fn constrained<'a>(cr: &mut ConversionRewriter<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>], mode: Option<arith::RoundingMode>, to: LlvmTarget<'a>) -> bool {
        let Some(mode) = mode else { return false };
        if cr.unsupported_fp_op(op) {
            return false;
        }
        let Some(ops) = ConversionRewriter::one_to_one(operands) else { return false };
        let mode = match mode {
            arith::RoundingMode::to_nearest_even => llvm::RoundingMode::Tonearest,
            arith::RoundingMode::downward => llvm::RoundingMode::Downward,
            arith::RoundingMode::upward => llvm::RoundingMode::Upward,
            arith::RoundingMode::toward_zero => llvm::RoundingMode::Towardzero,
            arith::RoundingMode::to_nearest_away => llvm::RoundingMode::Tonearestaway,
        };
        let attrs = LlvmAttrs { rounding: Some((mode, llvm::FPExceptionBehavior::Ignore)), ..LlvmAttrs::default() };
        cr.vector_one_to_one(op, to, &ops, &attrs)
    }
}
