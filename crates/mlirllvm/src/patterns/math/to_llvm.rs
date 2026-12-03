use alloc::vec;
use alloc::vec::Vec;

use crate::{map_to_llvm, MapFlags};
use crate::patterns;
use mlirformat::{Attribute, NamedAttr, Type};

use crate::llvm_fastmath;
use crate::{ConversionRewriter, OpData, OpId, ValueId};
use mlirformat::{ApFloat, Const, Scalar};
use mlirformat::llvm_types::LlvmType;
use crate::prelude::*;

pub struct MathToLlvm;

#[patterns(converter, approximate_log1p: bool)]
#[map(mlirformat::math::CtPopOp => "llvm.intr.ctpop", via = map_to_llvm(MapFlags::FP))]
#[map(mlirformat::math::AbsF => "llvm.intr.fabs", via = map_to_llvm(MapFlags::FASTMATH | MapFlags::FP))]
#[map(mlirformat::math::CeilOp => "llvm.intr.ceil", via = map_to_llvm(MapFlags::FASTMATH | MapFlags::FP))]
#[map(mlirformat::math::CopySignOp => "llvm.intr.copysign", via = map_to_llvm(MapFlags::FASTMATH | MapFlags::FP))]
#[map(mlirformat::math::CosOp => "llvm.intr.cos", via = map_to_llvm(MapFlags::FASTMATH | MapFlags::FP))]
#[map(mlirformat::math::CoshOp => "llvm.intr.cosh", via = map_to_llvm(MapFlags::FASTMATH | MapFlags::FP))]
#[map(mlirformat::math::AcosOp => "llvm.intr.acos", via = map_to_llvm(MapFlags::FASTMATH | MapFlags::FP))]
#[map(mlirformat::math::Exp2Op => "llvm.intr.exp2", via = map_to_llvm(MapFlags::FASTMATH | MapFlags::FP))]
#[map(mlirformat::math::ExpOp => "llvm.intr.exp", via = map_to_llvm(MapFlags::FASTMATH | MapFlags::FP))]
#[map(mlirformat::math::FPowIOp => "llvm.intr.powi", via = map_to_llvm(MapFlags::FASTMATH | MapFlags::FP))]
#[map(mlirformat::math::FloorOp => "llvm.intr.floor", via = map_to_llvm(MapFlags::FASTMATH | MapFlags::FP))]
#[map(mlirformat::math::FmaOp => "llvm.intr.fma", via = map_to_llvm(MapFlags::FASTMATH | MapFlags::FP | MapFlags::UNCONSTRAINED))]
#[map(mlirformat::math::Log10Op => "llvm.intr.log10", via = map_to_llvm(MapFlags::FASTMATH | MapFlags::FP))]
#[map(mlirformat::math::Log2Op => "llvm.intr.log2", via = map_to_llvm(MapFlags::FASTMATH | MapFlags::FP))]
#[map(mlirformat::math::LogOp => "llvm.intr.log", via = map_to_llvm(MapFlags::FASTMATH | MapFlags::FP))]
#[map(mlirformat::math::PowFOp => "llvm.intr.pow", via = map_to_llvm(MapFlags::FASTMATH | MapFlags::FP))]
#[map(mlirformat::math::RoundEvenOp => "llvm.intr.roundeven", via = map_to_llvm(MapFlags::FASTMATH | MapFlags::FP))]
#[map(mlirformat::math::RoundOp => "llvm.intr.round", via = map_to_llvm(MapFlags::FASTMATH | MapFlags::FP))]
#[map(mlirformat::math::SinOp => "llvm.intr.sin", via = map_to_llvm(MapFlags::FASTMATH | MapFlags::FP))]
#[map(mlirformat::math::SinhOp => "llvm.intr.sinh", via = map_to_llvm(MapFlags::FASTMATH | MapFlags::FP))]
#[map(mlirformat::math::AsinOp => "llvm.intr.asin", via = map_to_llvm(MapFlags::FASTMATH | MapFlags::FP))]
#[map(mlirformat::math::SqrtOp => "llvm.intr.sqrt", via = map_to_llvm(MapFlags::FASTMATH | MapFlags::FP))]
#[map(mlirformat::math::TruncOp => "llvm.intr.trunc", via = map_to_llvm(MapFlags::FASTMATH | MapFlags::FP))]
#[map(mlirformat::math::TanOp => "llvm.intr.tan", via = map_to_llvm(MapFlags::FASTMATH | MapFlags::FP))]
#[map(mlirformat::math::TanhOp => "llvm.intr.tanh", via = map_to_llvm(MapFlags::FASTMATH | MapFlags::FP))]
#[map(mlirformat::math::AtanOp => "llvm.intr.atan", via = map_to_llvm(MapFlags::FASTMATH | MapFlags::FP))]
#[map(mlirformat::math::Atan2Op => "llvm.intr.atan2", via = map_to_llvm(MapFlags::FASTMATH | MapFlags::FP))]
impl MathToLlvm {
    fn fmf_attrs(cr: &ConversionRewriter<'_, '_, '_>, op: OpId) -> Vec<NamedAttr<'static>> {
        let mut attrs: Vec<NamedAttr<'static>> = cr.all_attrs(op).iter().map(|a| NamedAttr { name: mlirformat::Str::Owned(alloc::string::String::from(&*a.name)), value: a.value.as_ref().map(Attribute::owned) }).collect();
        if let Some(i) = attrs.iter().position(|a| a.name == "fastmath") {
            let a = attrs.remove(i);
            attrs.push(NamedAttr { name: "fastmathFlags".into(), value: Some(llvm_fastmath(a.value.as_ref())) });
        }
        attrs
    }

    fn with_attrs<'a>(mut d: OpData<'a>, attrs: &[NamedAttr<'a>]) -> OpData<'a> {
        for a in attrs {
            d.set(&a.name, a.value.clone().unwrap_or(Attribute::Unit));
        }
        d
    }

    fn unsupported(cr: &ConversionRewriter<'_, '_, '_>, op: OpId) -> bool {
        let b = &*cr.rw.body;
        let types: Vec<Type> = b[op].operands().iter().chain(&b[op].results).map(|v| b[*v].ty.clone()).collect();
        types.iter().any(|t| cr.unsupported_float(t))
    }

    fn int_with_flag(cr: &mut ConversionRewriter<'_, '_, '_>, op: OpId, operands: &[Vec<ValueId>], name: &str, flag: &str) -> bool {
        if Self::unsupported(cr, op) {
            return false;
        }
        let Some([x]) = ConversionRewriter::one_to_one(operands).and_then(|v| <[ValueId; 1]>::try_from(v).ok()) else { return false };
        let Some(tc) = cr.type_converter() else { return false };
        let in_ty = cr.rw.body[x].ty.clone();
        let Some(llvm_in) = tc.convert(&in_ty) else { return false };
        let Some(res) = tc.convert(&cr.rw.body[cr.rw.body[op].results[0]].ty.clone()) else { return false };
        let data = |o: &[ValueId]| OpData::build(name).operands(o).with(flag, Attribute::Bool(false));
        if !matches!(LlvmType::try_from(&llvm_in), Ok(LlvmType::Array(..))) {
            cr.replace_new(op, data(&[x]), &[res]);
            return true;
        }
        if !matches!(cr.rw.body[cr.rw.body[op].results[0]].ty, Type::Shaped(_)) {
            return false;
        }
        cr.unroll_vectors(op, &[x], |cr, ty, p| cr.build(data(p), ty))
    }

    #[convert("math.ctlz")]
    fn ctlz(cr: &mut ConversionRewriter<'_, '_, '_>, op: OpId, operands: &[Vec<ValueId>]) -> bool {
        Self::int_with_flag(cr, op, operands, "llvm.intr.ctlz", "is_zero_poison")
    }

    #[convert("math.cttz")]
    fn cttz(cr: &mut ConversionRewriter<'_, '_, '_>, op: OpId, operands: &[Vec<ValueId>]) -> bool {
        Self::int_with_flag(cr, op, operands, "llvm.intr.cttz", "is_zero_poison")
    }

    #[convert("math.fma")]
    fn constrained_fma(cr: &mut ConversionRewriter<'_, '_, '_>, op: OpId, operands: &[Vec<ValueId>]) -> bool {
        crate::ArithToLlvm::constrained(cr, op, operands, "llvm.intr.experimental.constrained.fma")
    }

    #[convert("math.absi")]
    fn absi(cr: &mut ConversionRewriter<'_, '_, '_>, op: OpId, operands: &[Vec<ValueId>]) -> bool {
        Self::int_with_flag(cr, op, operands, "llvm.intr.abs", "is_int_min_poison")
    }

    #[convert("math.sincos")]
    fn sincos(cr: &mut ConversionRewriter<'_, '_, '_>, op: OpId, operands: &[Vec<ValueId>]) -> bool {
        if Self::unsupported(cr, op) {
            return false;
        }
        let Some([x]) = ConversionRewriter::one_to_one(operands).and_then(|v| <[ValueId; 1]>::try_from(v).ok()) else { return false };
        let Some(tc) = cr.type_converter() else { return false };
        let Some(t) = tc.convert(&cr.rw.body[x].ty.clone()) else { return false };
        let attrs = Self::fmf_attrs(cr, op);
        let s = cr.build(Self::with_attrs(OpData::build("llvm.intr.sincos").operands(&[x]), &attrs), LlvmType::literal(vec![t.clone(), t]));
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

    fn two_step(cr: &mut ConversionRewriter<'_, '_, '_>, op: OpId, operands: &[Vec<ValueId>], kind: u8) -> bool {
        if Self::unsupported(cr, op) {
            return false;
        }
        let Some([x]) = ConversionRewriter::one_to_one(operands).and_then(|v| <[ValueId; 1]>::try_from(v).ok()) else { return false };
        let Some(tc) = cr.type_converter() else { return false };
        let Some(llvm_ty) = tc.convert(&cr.rw.body[x].ty.clone()) else { return false };
        let attrs = Self::fmf_attrs(cr, op);
        let res_ty = cr.rw.body[cr.rw.body[op].results[0]].ty.clone();
        let make = move |cr: &mut ConversionRewriter<'_, '_, '_>, ty: Type<'_>, x: ValueId| -> Option<ValueId> {
            let ty = Type::owned(&ty);
            let one = Self::one(cr, &ty)?;
            Some(match kind {
                0 => {
                    let e = cr.build(Self::with_attrs(OpData::build("llvm.intr.exp").operands(&[x]), &attrs), ty.clone());
                    cr.build(Self::with_attrs(OpData::build("llvm.fsub").operands(&[e, one]), &attrs), ty)
                }
                1 => {
                    let a = cr.build(Self::with_attrs(OpData::build("llvm.fadd").operands(&[one, x]), &attrs), ty.clone());
                    cr.build(Self::with_attrs(OpData::build("llvm.intr.log").operands(&[a]), &attrs), ty)
                }
                _ => {
                    let s = cr.build(Self::with_attrs(OpData::build("llvm.intr.sqrt").operands(&[x]), &attrs), ty.clone());
                    cr.build(Self::with_attrs(OpData::build("llvm.fdiv").operands(&[one, s]), &attrs), ty)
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

    #[convert("math.expm1")]
    fn expm1(cr: &mut ConversionRewriter<'_, '_, '_>, op: OpId, operands: &[Vec<ValueId>]) -> bool {
        Self::two_step(cr, op, operands, 0)
    }

    #[convert("math.log1p", when = approximate_log1p)]
    fn log1p(cr: &mut ConversionRewriter<'_, '_, '_>, op: OpId, operands: &[Vec<ValueId>]) -> bool {
        Self::two_step(cr, op, operands, 1)
    }

    #[convert("math.rsqrt")]
    fn rsqrt(cr: &mut ConversionRewriter<'_, '_, '_>, op: OpId, operands: &[Vec<ValueId>]) -> bool {
        Self::two_step(cr, op, operands, 2)
    }

    fn fpclass(cr: &mut ConversionRewriter<'_, '_, '_>, op: OpId, operands: &[Vec<ValueId>], bit: i64) -> bool {
        if Self::unsupported(cr, op) {
            return false;
        }
        let Some([x]) = ConversionRewriter::one_to_one(operands).and_then(|v| <[ValueId; 1]>::try_from(v).ok()) else { return false };
        let Some(tc) = cr.type_converter() else { return false };
        let Some(res) = tc.convert(&cr.rw.body[cr.rw.body[op].results[0]].ty.clone()) else { return false };
        let b = Attribute::i32(bit);
        cr.replace_new(op, OpData::build("llvm.intr.is.fpclass").operands(&[x]).with("bit", b), &[res]);
        true
    }

    #[convert("math.isnan")]
    fn isnan(cr: &mut ConversionRewriter<'_, '_, '_>, op: OpId, operands: &[Vec<ValueId>]) -> bool {
        Self::fpclass(cr, op, operands, 3)
    }

    #[convert("math.isfinite")]
    fn isfinite(cr: &mut ConversionRewriter<'_, '_, '_>, op: OpId, operands: &[Vec<ValueId>]) -> bool {
        Self::fpclass(cr, op, operands, 504)
    }
}
