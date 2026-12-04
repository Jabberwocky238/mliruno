use alloc::vec;
use alloc::vec::Vec;
use mlirformat::math;

use crate::{map_to_llvm, MapFlags};
use crate::patterns;
use mlirformat::{Attribute, Type};

use crate::llvm_fastmath;
use crate::{ConversionRewriter, LlvmPatterns, OpId, ValueId};
use mlirformat::{ApFloat, Const, Scalar};
use mlirformat::llvm_types::LlvmType;
use crate::prelude::*;
use mlirformat::llvm;

pub struct MathToLlvm;

#[patterns(converter, approximate_log1p: bool)]
#[map(mlirformat::math::CtPopOp => mlirformat::llvm::CtPopOp, via = map_to_llvm(MapFlags::FP))]
#[map(mlirformat::math::AbsF => mlirformat::llvm::FAbsOp, via = map_to_llvm(MapFlags::FASTMATH | MapFlags::FP))]
#[map(mlirformat::math::CeilOp => mlirformat::llvm::FCeilOp, via = map_to_llvm(MapFlags::FASTMATH | MapFlags::FP))]
#[map(mlirformat::math::CopySignOp => mlirformat::llvm::CopySignOp, via = map_to_llvm(MapFlags::FASTMATH | MapFlags::FP))]
#[map(mlirformat::math::CosOp => mlirformat::llvm::CosOp, via = map_to_llvm(MapFlags::FASTMATH | MapFlags::FP))]
#[map(mlirformat::math::CoshOp => mlirformat::llvm::CoshOp, via = map_to_llvm(MapFlags::FASTMATH | MapFlags::FP))]
#[map(mlirformat::math::AcosOp => mlirformat::llvm::ACosOp, via = map_to_llvm(MapFlags::FASTMATH | MapFlags::FP))]
#[map(mlirformat::math::Exp2Op => mlirformat::llvm::Exp2Op, via = map_to_llvm(MapFlags::FASTMATH | MapFlags::FP))]
#[map(mlirformat::math::ExpOp => mlirformat::llvm::ExpOp, via = map_to_llvm(MapFlags::FASTMATH | MapFlags::FP))]
#[map(mlirformat::math::FPowIOp => mlirformat::llvm::PowIOp, via = map_to_llvm(MapFlags::FASTMATH | MapFlags::FP))]
#[map(mlirformat::math::FloorOp => mlirformat::llvm::FFloorOp, via = map_to_llvm(MapFlags::FASTMATH | MapFlags::FP))]
#[map(mlirformat::math::FmaOp => mlirformat::llvm::FMAOp, via = map_to_llvm(MapFlags::FASTMATH | MapFlags::FP | MapFlags::UNCONSTRAINED))]
#[map(mlirformat::math::Log10Op => mlirformat::llvm::Log10Op, via = map_to_llvm(MapFlags::FASTMATH | MapFlags::FP))]
#[map(mlirformat::math::Log2Op => mlirformat::llvm::Log2Op, via = map_to_llvm(MapFlags::FASTMATH | MapFlags::FP))]
#[map(mlirformat::math::LogOp => mlirformat::llvm::LogOp, via = map_to_llvm(MapFlags::FASTMATH | MapFlags::FP))]
#[map(mlirformat::math::PowFOp => mlirformat::llvm::PowOp, via = map_to_llvm(MapFlags::FASTMATH | MapFlags::FP))]
#[map(mlirformat::math::RoundEvenOp => mlirformat::llvm::RoundEvenOp, via = map_to_llvm(MapFlags::FASTMATH | MapFlags::FP))]
#[map(mlirformat::math::RoundOp => mlirformat::llvm::RoundOp, via = map_to_llvm(MapFlags::FASTMATH | MapFlags::FP))]
#[map(mlirformat::math::SinOp => mlirformat::llvm::SinOp, via = map_to_llvm(MapFlags::FASTMATH | MapFlags::FP))]
#[map(mlirformat::math::SinhOp => mlirformat::llvm::SinhOp, via = map_to_llvm(MapFlags::FASTMATH | MapFlags::FP))]
#[map(mlirformat::math::AsinOp => mlirformat::llvm::ASinOp, via = map_to_llvm(MapFlags::FASTMATH | MapFlags::FP))]
#[map(mlirformat::math::SqrtOp => mlirformat::llvm::SqrtOp, via = map_to_llvm(MapFlags::FASTMATH | MapFlags::FP))]
#[map(mlirformat::math::TruncOp => mlirformat::llvm::FTruncOp, via = map_to_llvm(MapFlags::FASTMATH | MapFlags::FP))]
#[map(mlirformat::math::TanOp => mlirformat::llvm::TanOp, via = map_to_llvm(MapFlags::FASTMATH | MapFlags::FP))]
#[map(mlirformat::math::TanhOp => mlirformat::llvm::TanhOp, via = map_to_llvm(MapFlags::FASTMATH | MapFlags::FP))]
#[map(mlirformat::math::AtanOp => mlirformat::llvm::ATanOp, via = map_to_llvm(MapFlags::FASTMATH | MapFlags::FP))]
#[map(mlirformat::math::Atan2Op => mlirformat::llvm::ATan2Op, via = map_to_llvm(MapFlags::FASTMATH | MapFlags::FP))]
impl MathToLlvm {
    /// A math op's fastmath flags as llvm's
    fn fmf_attrs<'a>(fastmath: Option<&Attribute<'_>>) -> crate::LlvmAttrs<'a> {
        crate::LlvmAttrs { fastmath: fastmath.map(|a| llvm_fastmath(Some(a))), ..Default::default() }
    }

    fn unsupported(cr: &ConversionRewriter<'_, '_, '_>, op: OpId) -> bool {
        let b = &*cr.rw.body;
        let types: Vec<Type> = b[op].operands().iter().chain(&b[op].results).map(|v| b[*v].ty.clone()).collect();
        types.iter().any(|t| cr.unsupported_float(t))
    }

    /// `make(operand, operand type, result type)`: the llvm op, its poison flag off
    fn int_with_flag<'a>(cr: &mut ConversionRewriter<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>], make: fn(ValueId, Type<'a>, Type<'a>) -> alloc::boxed::Box<dyn mlirformat::Op<'a> + 'a>) -> bool {
        if Self::unsupported(cr, op) {
            return false;
        }
        let Some([x]) = ConversionRewriter::one_to_one(operands).and_then(|v| <[ValueId; 1]>::try_from(v).ok()) else { return false };
        let Some(tc) = cr.type_converter() else { return false };
        let in_ty = cr.rw.body[x].ty.clone();
        let Some(llvm_in) = tc.convert(&in_ty) else { return false };
        let Some(res) = tc.convert(&cr.rw.body[cr.rw.body[op].results[0]].ty.clone()) else { return false };
        if !matches!(LlvmType::try_from(&llvm_in), Ok(LlvmType::Array(..))) {
            cr.replace_box(op, make(x, llvm_in, res));
            return true;
        }
        if !matches!(cr.rw.body[cr.rw.body[op].results[0]].ty, Type::Shaped(_)) {
            return false;
        }
        cr.unroll_vectors(op, &[x], |cr, ty, p| {
            let in_ty = cr.ty(p[0]);
            cr.emit_box(make(p[0], in_ty, ty))
        })
    }

    #[convert(math::CountLeadingZerosOp)]
    fn ctlz<'a>(cr: &mut ConversionRewriter<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>], _: math::CountLeadingZerosOp<'a>) -> bool {
        Self::int_with_flag(cr, op, operands, |in_, _, res| alloc::boxed::Box::new(llvm::CountLeadingZerosOp { in_, is_zero_poison: Attribute::Bool(false), res, ..Default::default() }))
    }

    #[convert(math::CountTrailingZerosOp)]
    fn cttz<'a>(cr: &mut ConversionRewriter<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>], _: math::CountTrailingZerosOp<'a>) -> bool {
        Self::int_with_flag(cr, op, operands, |in_, _, res| alloc::boxed::Box::new(llvm::CountTrailingZerosOp { in_, is_zero_poison: Attribute::Bool(false), res, ..Default::default() }))
    }

    #[convert(math::FmaOp)]
    fn constrained_fma<'a>(cr: &mut ConversionRewriter<'_, '_, '_>, op: OpId, operands: &[Vec<ValueId>], fma: math::FmaOp<'a>) -> bool {
        crate::ArithToLlvm::constrained(cr, op, operands, fma.roundingmode, crate::map_target!(mlirformat::llvm::ConstrainedFMAIntr))
    }

    #[convert(math::AbsIOp)]
    fn absi<'a>(cr: &mut ConversionRewriter<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>], _: math::AbsIOp<'a>) -> bool {
        Self::int_with_flag(cr, op, operands, |in_, in_ty, res| alloc::boxed::Box::new(llvm::AbsOp { in_, is_int_min_poison: Attribute::Bool(false), in_ty, res, ..Default::default() }))
    }

    #[convert(math::SincosOp)]
    fn sincos<'a>(cr: &mut ConversionRewriter<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>], sincos: math::SincosOp<'a>) -> bool {
        if Self::unsupported(cr, op) {
            return false;
        }
        let Some([x]) = ConversionRewriter::one_to_one(operands).and_then(|v| <[ValueId; 1]>::try_from(v).ok()) else { return false };
        let Some(tc) = cr.type_converter() else { return false };
        let Some(t) = tc.convert(&cr.rw.body[x].ty.clone()) else { return false };
        let attrs = Self::fmf_attrs(sincos.fastmath.as_ref());
        let res = LlvmType::literal(vec![t.clone(), t.clone()]);
        let s = cr.emit(llvm::SincosOp { val: x, fastmath_flags: attrs.fastmath, val_ty: t, res, ..Default::default() });
        let (sin, cos) = (cr.extract(s, &[0]), cr.extract(s, &[1]));
        cr.replace_values(op, &[sin, cos]);
        true
    }

    fn one<'a>(cr: &mut ConversionRewriter<'_, 'a, '_>, ty: &Type<'a>) -> Option<ValueId> {
        let Type::Float(k) = *ty.element_type() else { return None };
        let one = Scalar::Float(ApFloat::from_f64(k, 1.0)?);
        let value: Attribute = match ty {
            Type::Shaped(_) => Const::splat(one, ty.clone()).into(),
            t => Const::scalar(one, t.clone()).into(),
        };
        Some(cr.llvm_constant(value, ty.clone()))
    }

    fn two_step<'a>(cr: &mut ConversionRewriter<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>], fastmath: Option<&Attribute<'_>>, kind: u8) -> bool {
        if Self::unsupported(cr, op) {
            return false;
        }
        let Some([x]) = ConversionRewriter::one_to_one(operands).and_then(|v| <[ValueId; 1]>::try_from(v).ok()) else { return false };
        let Some(tc) = cr.type_converter() else { return false };
        let Some(llvm_ty) = tc.convert(&cr.rw.body[x].ty.clone()) else { return false };
        let attrs = Self::fmf_attrs(fastmath);
        let res_ty = cr.rw.body[cr.rw.body[op].results[0]].ty.clone();
        let make = move |cr: &mut ConversionRewriter<'_, 'a, '_>, ty: Type<'a>, x: ValueId| -> Option<ValueId> {
            let one = Self::one(cr, &ty)?;
            Some(match kind {
                0 => {
                    let e = cr.llvm_op(crate::map_target!(llvm::ExpOp), &[x], ty.clone(), &attrs);
                    cr.llvm_op(crate::map_target!(llvm::FSubOp), &[e, one], ty, &attrs)
                }
                1 => {
                    let a = cr.llvm_op(crate::map_target!(llvm::FAddOp), &[one, x], ty.clone(), &attrs);
                    cr.llvm_op(crate::map_target!(llvm::LogOp), &[a], ty, &attrs)
                }
                _ => {
                    let s = cr.llvm_op(crate::map_target!(llvm::SqrtOp), &[x], ty.clone(), &attrs);
                    cr.llvm_op(crate::map_target!(llvm::FDivOp), &[one, s], ty, &attrs)
                }
            })
        };
        if !matches!(LlvmType::try_from(&llvm_ty), Ok(LlvmType::Array(..))) {
            let Some(r) = make(cr, llvm_ty, x) else { return false };
            cr.replace_values(op, &[r]);
            return true;
        }
        if !matches!(res_ty, Type::Shaped(_)) {
            return false;
        }
        cr.unroll_vectors(op, &[x], |cr, ty, p| make(cr, ty, p[0]).expect("float vector"))
    }

    #[convert(math::ExpM1Op)]
    fn expm1<'a>(cr: &mut ConversionRewriter<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>], m: math::ExpM1Op<'a>) -> bool {
        Self::two_step(cr, op, operands, m.fastmath.as_ref(), 0)
    }

    #[convert(math::Log1pOp, when = approximate_log1p)]
    fn log1p<'a>(cr: &mut ConversionRewriter<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>], m: math::Log1pOp<'a>) -> bool {
        Self::two_step(cr, op, operands, m.fastmath.as_ref(), 1)
    }

    #[convert(math::RsqrtOp)]
    fn rsqrt<'a>(cr: &mut ConversionRewriter<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>], m: math::RsqrtOp<'a>) -> bool {
        Self::two_step(cr, op, operands, m.fastmath.as_ref(), 2)
    }

    fn fpclass(cr: &mut ConversionRewriter<'_, '_, '_>, op: OpId, operands: &[Vec<ValueId>], bit: i64) -> bool {
        if Self::unsupported(cr, op) {
            return false;
        }
        let Some([x]) = ConversionRewriter::one_to_one(operands).and_then(|v| <[ValueId; 1]>::try_from(v).ok()) else { return false };
        let Some(tc) = cr.type_converter() else { return false };
        let Some(res) = tc.convert(&cr.rw.body[cr.rw.body[op].results[0]].ty.clone()) else { return false };
        let b = Attribute::i32(bit);
        cr.replace_by(op, llvm::IsFPClass { in_: x, bit: b, in_ty: cr.ty(x), res, ..Default::default() });
        true
    }

    #[convert(math::IsNaNOp)]
    fn isnan<'a>(cr: &mut ConversionRewriter<'_, '_, '_>, op: OpId, operands: &[Vec<ValueId>], _: math::IsNaNOp<'a>) -> bool {
        Self::fpclass(cr, op, operands, 3)
    }

    #[convert(math::IsFiniteOp)]
    fn isfinite<'a>(cr: &mut ConversionRewriter<'_, '_, '_>, op: OpId, operands: &[Vec<ValueId>], _: math::IsFiniteOp<'a>) -> bool {
        Self::fpclass(cr, op, operands, 504)
    }
}
