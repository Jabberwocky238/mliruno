use alloc::vec;
use alloc::vec::Vec;

use crate::patterns;
use mlirformat::emitc::CmpPredicate;
use mlirformat::{arith, emitc, Attribute, ShapedKind, Type};
use mlirformat::emitc_types::EmitcType;

use crate::Emitc;
use crate::{Body, ConversionRewriter, OpId, ValueId};
use crate::prelude::*;

type Cr<'r, 'a, 'p> = ConversionRewriter<'r, 'a, 'p>;

pub struct ArithToEmitc;

#[patterns(converter)]
#[map(arith::AddF => emitc::AddOp, via = Self::plain)]
#[map(arith::DivF => emitc::DivOp, via = Self::plain)]
#[map(arith::DivSI => emitc::DivOp, via = Self::plain)]
#[map(arith::MulF => emitc::MulOp, via = Self::plain)]
#[map(arith::RemSI => emitc::RemOp, via = Self::plain)]
#[map(arith::SubF => emitc::SubOp, via = Self::plain)]
#[map(arith::DivUI => emitc::DivOp, via = Self::unsigned_binary)]
#[map(arith::RemUI => emitc::RemOp, via = Self::unsigned_binary)]
#[map(arith::AddI => emitc::AddOp, via = Self::integer)]
#[map(arith::MulI => emitc::MulOp, via = Self::integer)]
#[map(arith::SubI => emitc::SubOp, via = Self::integer)]
#[map(arith::AndI => emitc::BitwiseAndOp, via = Self::bitwise)]
#[map(arith::OrI => emitc::BitwiseOrOp, via = Self::bitwise)]
#[map(arith::XOrI => emitc::BitwiseXorOp, via = Self::bitwise)]
#[map(arith::ShLI => emitc::BitwiseLeftShiftOp, via = Self::shift(true))]
#[map(arith::ShRSI => emitc::BitwiseRightShiftOp, via = Self::shift(false))]
#[map(arith::ShRUI => emitc::BitwiseRightShiftOp, via = Self::shift(true))]
#[map(arith::NegF => emitc::UnaryMinusOp, via = Self::negf)]
#[map(arith::Select => emitc::ConditionalOp, via = Self::select)]
#[map(arith::TruncI => emitc::CastOp, via = Self::cast(true))]
#[map(arith::ExtSI => emitc::CastOp, via = Self::cast(false))]
#[map(arith::ExtUI => emitc::CastOp, via = Self::cast(true))]
#[map(arith::IndexCast => emitc::CastOp, via = Self::cast(false))]
#[map(arith::IndexCastUI => emitc::CastOp, via = Self::cast(true))]
#[map(arith::SIToFP => emitc::CastOp, via = Self::itof)]
#[map(arith::UIToFP => emitc::CastOp, via = Self::itof)]
#[map(arith::FPToSI => emitc::CastOp, via = Self::ftoi)]
#[map(arith::FPToUI => emitc::CastOp, via = Self::ftoi)]
#[map(arith::ExtF => emitc::CastOp, via = Self::fp_cast)]
#[map(arith::TruncF => emitc::CastOp, via = Self::fp_cast)]
impl ArithToEmitc {
    /// The emitc predicate of index `i` in `eq, ne, lt, le, gt, ge`
    fn pred(i: i64) -> CmpPredicate {
        [CmpPredicate::Eq, CmpPredicate::Ne, CmpPredicate::Lt, CmpPredicate::Le, CmpPredicate::Gt, CmpPredicate::Ge][i as usize]
    }

    /// `T` of `operands` and result type `ty`, replacing `op`
    fn replace<'a, T: crate::convert::from_operands::FromOperands<'a>>(cr: &mut Cr<'_, 'a, '_>, op: OpId, operands: &[ValueId], ty: Type<'a>) {
        let v = cr.emitc::<T>(operands, ty);
        cr.replace_values(op, &[v]);
    }

    #[convert(arith::Constant)]
    fn constant<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, _: &[Vec<ValueId>], c: arith::Constant<'a>) -> bool {
        let Some(ty) = cr.converted_result(op) else { return false };
        if matches!(c.result, Type::Shaped(ref s) if s.kind == ShapedKind::MemRef) {
            return false;
        }
        cr.replace_by(op, emitc::ConstantOp::new(c.value, ty));
        true
    }

    fn plain<'a, T: crate::convert::from_operands::FromOperands<'a>>(cr: &mut Cr<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>]) -> bool {
        let Some(ops) = Cr::one_to_one(operands) else { return false };
        let Some(ty) = cr.converted_result(op) else { return false };
        Self::replace::<T>(cr, op, &ops, ty);
        true
    }

    fn unsigned_binary<'a, T: crate::convert::from_operands::FromOperands<'a>>(cr: &mut Cr<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>]) -> bool {
        let Some(ops) = Cr::one_to_one(operands) else { return false };
        let Some(ty) = cr.converted_result(op).filter(|t| matches!(t, Type::Integer { .. })) else { return false };
        let u = Emitc::signedness(&ty, true);
        let (l, r) = (cr.emitc_cast(ops[0], u.clone()), cr.emitc_cast(ops[1], u.clone()));
        let v = cr.emitc::<T>(&[l, r], u);
        let res = cr.emitc_cast(v, ty);
        cr.replace_values(op, &[res]);
        true
    }

    /// The overflow flags of integer arithmetic `op`
    fn overflow<'a>(b: &Body<'a>, op: OpId) -> Option<Attribute<'a>> {
        let o = &b[op];
        o.typed::<arith::AddI>().map(|x| x.overflow_flags.clone()).or_else(|| o.typed::<arith::SubI>().map(|x| x.overflow_flags.clone())).or_else(|| o.typed::<arith::MulI>().map(|x| x.overflow_flags.clone())).flatten()
    }

    fn integer<'a, T: crate::convert::from_operands::FromOperands<'a>>(cr: &mut Cr<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>]) -> bool {
        let Some(ops) = Cr::one_to_one(operands) else { return false };
        let Some(ty) = cr.converted_result(op).filter(EmitcType::integral) else { return false };
        if Emitc::i1(&ty) {
            return false;
        }
        let nsw = matches!(Self::overflow(cr.rw.body, op), Some(Attribute::Extended { ext, .. }) if ext.body.as_deref().is_some_and(|b| b.contains("nsw")));
        let wraps = matches!(&ty, Type::Integer { signedness, .. } if *signedness != mlirformat::Signedness::Unsigned) && !nsw;
        let arith = if wraps { Emitc::unsigned(Emitc::width(&ty)) } else { ty.clone() };
        Self::through::<T>(cr, op, &ops, arith, ty);
        true
    }

    fn bitwise<'a, T: crate::convert::from_operands::FromOperands<'a>>(cr: &mut Cr<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>]) -> bool {
        let Some(ops) = Cr::one_to_one(operands) else { return false };
        let Some(ty) = cr.converted_result(op).filter(|t| matches!(t, Type::Integer { .. })) else { return false };
        if Emitc::i1(&ty) {
            Self::replace::<T>(cr, op, &ops, ty);
            return true;
        }
        let arith = Emitc::signedness(&ty, true);
        Self::through::<T>(cr, op, &ops, arith, ty);
        true
    }

    #[convert(arith::CmpI)]
    fn cmpi<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>], c: arith::CmpI<'a>) -> bool {
        let Some(ops) = Cr::one_to_one(operands) else { return false };
        let ty = cr.ty(ops[0]);
        if !EmitcType::integral(&ty) {
            return false;
        }
        let pred = c.predicate as i64;
        let arith = Emitc::signedness(&ty, pred >= 6);
        let (l, r) = (cr.emitc_cast(ops[0], arith.clone()), cr.emitc_cast(ops[1], arith));
        let p = Self::pred(if pred >= 6 { pred - 4 } else { pred });
        let v = cr.emitc_cmp(p, l, r);
        cr.replace_values(op, &[v]);
        true
    }

    fn negf<'a, T: crate::convert::from_operands::FromOperands<'a>>(cr: &mut Cr<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>]) -> bool {
        let Some(ops) = Cr::one_to_one(operands) else { return false };
        let ty = cr.ty(ops[0]);
        if matches!(&ty, Type::Shaped(s) if s.kind != ShapedKind::MemRef) || !EmitcType::supported_float(&ty) {
            return false;
        }
        Self::replace::<T>(cr, op, &ops, ty);
        true
    }

    fn select<'a, T: crate::convert::from_operands::FromOperands<'a>>(cr: &mut Cr<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>]) -> bool {
        let Some(ops) = Cr::one_to_one(operands) else { return false };
        let Some(ty) = cr.converted_result(op) else { return false };
        if cr.ty(ops[0]) != Type::int(1) {
            return false;
        }
        Self::replace::<T>(cr, op, &ops, ty);
        true
    }

    fn itof<'a, T: crate::convert::from_operands::FromOperands<'a>>(cr: &mut Cr<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>]) -> bool {
        let Some(ops) = Cr::one_to_one(operands) else { return false };
        let ot = cr.ty(ops[0]);
        let Some(dst) = cr.converted_result(op).filter(|t| EmitcType::supported_int(&ot) && EmitcType::supported_float(t)) else { return false };
        let mut v = ops[0];
        if cr.rw.body[op].typed::<arith::UIToFP>().is_some() {
            let u = Emitc::unsigned(Emitc::width(&ot));
            if u != ot {
                v = cr.emitc::<T>(&[v], u);
            }
        }
        Self::replace::<T>(cr, op, &[v], dst);
        true
    }

    fn ftoi<'a, T: crate::convert::from_operands::FromOperands<'a>>(cr: &mut Cr<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>]) -> bool {
        let Some(ops) = Cr::one_to_one(operands) else { return false };
        if !EmitcType::supported_float(&cr.ty(ops[0])) {
            return false;
        }
        let Some(dst) = cr.converted_result(op).filter(|t| EmitcType::supported_int(t) && !Emitc::i1(t)) else { return false };
        let unsigned = cr.rw.body[op].typed::<arith::FPToUI>().is_some();
        let actual = if unsigned { Emitc::unsigned(Emitc::width(&dst)) } else { dst.clone() };
        let mut v = cr.emitc::<T>(&ops, actual);
        if unsigned {
            v = cr.emitc::<T>(&[v], dst);
        }
        cr.replace_values(op, &[v]);
        true
    }

    fn fp_cast<'a, T: crate::convert::from_operands::FromOperands<'a>>(cr: &mut Cr<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>]) -> bool {
        let Some(ops) = Cr::one_to_one(operands) else { return false };
        let rounded = cr.rw.body[op].typed::<arith::TruncF>().is_some_and(|t| t.roundingmode.is_some());
        if !EmitcType::supported_float(&cr.ty(ops[0])) || rounded {
            return false;
        }
        let Some(dst) = cr.converted_result(op).filter(EmitcType::supported_float) else { return false };
        Self::replace::<T>(cr, op, &ops, dst);
        true
    }

    fn through<'a, T: crate::convert::from_operands::FromOperands<'a>>(cr: &mut Cr<'_, 'a, '_>, op: OpId, ops: &[ValueId], arith: Type<'a>, ty: Type<'a>) {
        let (l, r) = (cr.emitc_cast(ops[0], arith.clone()), cr.emitc_cast(ops[1], arith.clone()));
        let v = cr.emitc::<T>(&[l, r], arith);
        let res = cr.emitc_cast(v, ty);
        cr.replace_values(op, &[res]);
    }

    fn shift<'a, T: crate::convert::from_operands::FromOperands<'a>>(cr: &mut Cr<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>], unsigned: bool) -> bool {
        let Some(ops) = Cr::one_to_one(operands) else { return false };
        let Some(ty) = cr.converted_result(op).filter(EmitcType::integral) else { return false };
        if Emitc::i1(&ty) {
            return false;
        }
        let arith = Emitc::signedness(&ty, unsigned);
        let lhs = cr.emitc_cast(ops[0], arith.clone());
        let rt = Emitc::signedness(&cr.ty(ops[1]), true);
        let rhs = cr.emitc_cast(ops[1], rt.clone());
        let width = if EmitcType::pointer_wide(&ty) {
            let eight = cr.emitc_constant(Emitc::int(8, Type::Index), rt.clone());
            let size = cr.emit(emitc::CallOpaqueOp::new(vec![eight], Attribute::str("sizeof"), None, None, vec![rt.clone()], vec![rt.clone()]));
            cr.emitc::<emitc::MulOp>(&[eight, size], rt)
        } else {
            cr.emitc_constant(Emitc::int(i64::from(Emitc::width(&ty)), rt.clone()), rt)
        };
        let excess = cr.emitc_cmp(CmpPredicate::Lt, rhs, width);
        let zero = Emitc::int(0, if matches!(arith, Type::Integer { .. }) { arith.clone() } else { Type::Index });
        let poison = cr.emitc_constant(zero, arith.clone());
        let inputs = vec![lhs, rhs, excess, poison];
        let types: Vec<Type<'a>> = inputs.iter().map(|v| cr.ty(*v)).collect();
        let args: Vec<_> = types.iter().map(|t| (t.clone(), None)).collect();
        let region = cr.rw.body.new_region();
        let block = cr.rw.body.add_block(region, &args);
        let expr = cr.rw.emit(emitc::ExpressionOp::new(inputs, false, region, types, arith.clone()));
        let a = cr.rw.body[block].args.clone();
        let saved = cr.rw.ip;
        cr.rw.set_end(block);
        let shifted = cr.emitc::<T>(&a[..2], arith.clone());
        let chosen = cr.emitc::<emitc::ConditionalOp>(&[a[2], shifted, a[3]], arith.clone());
        cr.rw.emit(emitc::YieldOp::new(vec![chosen], vec![arith]));
        cr.rw.ip = saved;
        let v = cr.rw.body[expr].results[0];
        let res = cr.emitc_cast(v, ty);
        cr.replace_values(op, &[res]);
        true
    }

    #[convert(arith::CmpF)]
    fn cmpf<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>], c: arith::CmpF<'a>) -> bool {
        let Some(ops) = Cr::one_to_one(operands) else { return false };
        let (l, r) = (ops[0], ops[1]);
        if !matches!(cr.ty(r), Type::Float(_)) {
            return false;
        }
        let pred = c.predicate as i64;
        const PRED: [i64; 6] = [0, 4, 5, 2, 3, 1];
        let (unordered, p) = match pred {
            0 | 15 => {
                let c = cr.emitc_constant(Attribute::Bool(pred == 15), Type::int(1));
                cr.replace_values(op, &[c]);
                return true;
            }
            7 | 14 => {
                let c = Self::nan_check(cr, l, r, pred == 14);
                cr.replace_values(op, &[c]);
                return true;
            }
            1..=6 => (false, PRED[pred as usize - 1]),
            8..=13 => (true, PRED[pred as usize - 8]),
            _ => return false,
        };
        let cmp = cr.emitc_cmp(Self::pred(p), l, r);
        let check = Self::nan_check(cr, l, r, unordered);
        let i1 = Type::int(1);
        let v = if unordered { cr.emitc::<emitc::LogicalOrOp>(&[check, cmp], i1) } else { cr.emitc::<emitc::LogicalAndOp>(&[check, cmp], i1) };
        cr.replace_values(op, &[v]);
        true
    }

    fn nan_check<'a>(cr: &mut Cr<'_, 'a, '_>, l: ValueId, r: ValueId, unordered: bool) -> ValueId {
        let pred = if unordered { CmpPredicate::Ne } else { CmpPredicate::Eq };
        let (a, b) = (cr.emitc_cmp(pred, l, l), cr.emitc_cmp(pred, r, r));
        if unordered { cr.emitc::<emitc::LogicalOrOp>(&[a, b], Type::int(1)) } else { cr.emitc::<emitc::LogicalAndOp>(&[a, b], Type::int(1)) }
    }

    fn cast<'a, T: crate::convert::from_operands::FromOperands<'a>>(cr: &mut Cr<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>], unsigned: bool) -> bool {
        let Some(ops) = Cr::one_to_one(operands) else { return false };
        let Some(ret) = cr.converted_result(op).filter(EmitcType::integral) else { return false };
        let [input] = ops[..] else { return false };
        let ot = cr.ty(input);
        if !EmitcType::integral(&ot) || (Emitc::i1(&ot) && !unsigned) {
            return false;
        }
        if Emitc::i1(&ret) {
            let attr_ty = if EmitcType::pointer_wide(&ot) { Type::Index } else { ot.clone() };
            let one = cr.emitc_constant(Emitc::int(1, attr_ty), ot.clone());
            let and = cr.emitc::<emitc::BitwiseAndOp>(&[input, one], ot);
            Self::replace::<T>(cr, op, &[and], ret);
            return true;
        }
        let truncation = matches!((&ot, &ret), (Type::Integer { width: a, .. }, Type::Integer { width: b, .. }) if a > b);
        let u = unsigned || truncation;
        let (dst, src) = (Emitc::signedness(&ret, u), Emitc::signedness(&ot, u));
        let v = cr.emitc_cast(input, src);
        let c = cr.emitc::<T>(&[v], dst);
        let res = cr.emitc_cast(c, ret);
        cr.replace_values(op, &[res]);
        true
    }
}
