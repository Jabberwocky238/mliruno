use alloc::format;
use alloc::vec::Vec;

use mlirformat::{emitc, math, Attribute, FloatKind, Type};

use crate::patterns;

use crate::{ConversionRewriter, OpId, ValueId};

pub struct MathToEmitc;

#[patterns(options = bool)]
#[map(math::FloorOp => "floor", via = Self::call_opaque)]
#[map(math::RoundOp => "round", via = Self::call_opaque)]
#[map(math::RoundEvenOp => "roundeven", via = Self::call_opaque)]
#[map(math::ExpOp => "exp", via = Self::call_opaque)]
#[map(math::CosOp => "cos", via = Self::call_opaque)]
#[map(math::SinOp => "sin", via = Self::call_opaque)]
#[map(math::AcosOp => "acos", via = Self::call_opaque)]
#[map(math::AsinOp => "asin", via = Self::call_opaque)]
#[map(math::Atan2Op => "atan2", via = Self::call_opaque)]
#[map(math::CeilOp => "ceil", via = Self::call_opaque)]
#[map(math::AbsF => "fabs", via = Self::call_opaque)]
#[map(math::PowFOp => "pow", via = Self::call_opaque)]
#[map(math::SqrtOp => "sqrt", via = Self::call_opaque)]
impl MathToEmitc {
    fn call_opaque(cr: &mut ConversionRewriter<'_, '_, '_>, op: OpId, _: &[Vec<ValueId>], callee: &str, cpp11: bool) -> bool {
        let b = &*cr.rw.body;
        let f32_or_f64 = |v: &ValueId| matches!(b[*v].ty, Type::Float(FloatKind::F32 | FloatKind::F64));
        if !b[op].operands().iter().chain(&b[op].results).all(f32_or_f64) {
            return false;
        }
        let callee = match (cpp11, &b[b[op].operands()[0]].ty) {
            (true, _) => format!("std::{callee}"),
            (false, Type::Float(FloatKind::F32)) => format!("{callee}f"),
            _ => callee.into(),
        };
        let ops = b[op].operands();
        let types = b.types(&b[op].results.clone());
        let arg_tys = b.types(&ops);
        cr.replace_by(op, emitc::CallOpaqueOp { arg_operands: ops.to_vec(), callee: Attribute::str(&callee), arg_operands_ty: arg_tys, result: types, ..Default::default() });
        true
    }
}
