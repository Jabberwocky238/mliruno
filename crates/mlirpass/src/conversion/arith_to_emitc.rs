//! `convert-arith-to-emitc` (upstream `ArithToEmitC.cpp`): arith's ops as emitc expressions,
//! integer arithmetic through the unsigned type where it may wrap, comparisons and casts through
//! the signedness they need; types by `_emitc::EmitcTypes`

use alloc::vec;
use alloc::vec::Vec;
use mlircontext::{Attribute, Const, Contains, Error, OpId, ShapedKind, Type, ValueId, SSA};
use mlirformat::emitc::{CmpPredicate, EmitcType};
use mlirformat::{arith, builtin, emitc};
use moremath::Executor;

use super::_emitc::{i1, int, signedness, unsigned, width, EmitcTypes};
use crate::pass::{Options, Pass};
use crate::rewrite::{apply_type_conversion, InDialect, Pattern, Rewriter, Selection, TypeConversion};

/// The ops the patterns look at or make
pub(crate) trait ArithEmitcRegistry<'a>:
    mlirformat::Registry<'a>
    + mlirformat::Embed<arith::ArithDialect<'a>>
    + Contains<builtin::UnrealizedConversionCast<'a>>
    + Contains<arith::Constant<'a>> + Contains<arith::AddF<'a>> + Contains<arith::DivF<'a>> + Contains<arith::DivSI<'a>> + Contains<arith::MulF<'a>> + Contains<arith::RemSI<'a>> + Contains<arith::SubF<'a>> + Contains<arith::DivUI<'a>> + Contains<arith::RemUI<'a>> + Contains<arith::AddI<'a>> + Contains<arith::MulI<'a>> + Contains<arith::SubI<'a>> + Contains<arith::AndI<'a>> + Contains<arith::OrI<'a>> + Contains<arith::XOrI<'a>> + Contains<arith::ShLI<'a>> + Contains<arith::ShRSI<'a>> + Contains<arith::ShRUI<'a>> + Contains<arith::NegF<'a>> + Contains<arith::Select<'a>> + Contains<arith::TruncI<'a>> + Contains<arith::ExtSI<'a>> + Contains<arith::ExtUI<'a>> + Contains<arith::IndexCast<'a>> + Contains<arith::IndexCastUI<'a>> + Contains<arith::SIToFP<'a>> + Contains<arith::UIToFP<'a>> + Contains<arith::FPToSI<'a>> + Contains<arith::FPToUI<'a>> + Contains<arith::ExtF<'a>> + Contains<arith::TruncF<'a>> + Contains<arith::CmpI<'a>> + Contains<arith::CmpF<'a>>
    + Contains<emitc::AddOp<'a>> + Contains<emitc::DivOp<'a>> + Contains<emitc::MulOp<'a>> + Contains<emitc::RemOp<'a>> + Contains<emitc::SubOp<'a>> + Contains<emitc::BitwiseAndOp<'a>> + Contains<emitc::BitwiseOrOp<'a>> + Contains<emitc::BitwiseXorOp<'a>> + Contains<emitc::BitwiseLeftShiftOp<'a>> + Contains<emitc::BitwiseRightShiftOp<'a>> + Contains<emitc::UnaryMinusOp<'a>> + Contains<emitc::ConditionalOp<'a>> + Contains<emitc::CastOp<'a>> + Contains<emitc::ConstantOp<'a>> + Contains<emitc::CmpOp<'a>> + Contains<emitc::LogicalOrOp<'a>> + Contains<emitc::LogicalAndOp<'a>> + Contains<emitc::CallOpaqueOp<'a>> + Contains<emitc::ExpressionOp<'a>> + Contains<emitc::YieldOp<'a>>
{
}

impl<'a, O> ArithEmitcRegistry<'a> for O where
    O: mlirformat::Registry<'a>
        + mlirformat::Embed<arith::ArithDialect<'a>>
        + Contains<builtin::UnrealizedConversionCast<'a>>
        + Contains<arith::Constant<'a>> + Contains<arith::AddF<'a>> + Contains<arith::DivF<'a>> + Contains<arith::DivSI<'a>> + Contains<arith::MulF<'a>> + Contains<arith::RemSI<'a>> + Contains<arith::SubF<'a>> + Contains<arith::DivUI<'a>> + Contains<arith::RemUI<'a>> + Contains<arith::AddI<'a>> + Contains<arith::MulI<'a>> + Contains<arith::SubI<'a>> + Contains<arith::AndI<'a>> + Contains<arith::OrI<'a>> + Contains<arith::XOrI<'a>> + Contains<arith::ShLI<'a>> + Contains<arith::ShRSI<'a>> + Contains<arith::ShRUI<'a>> + Contains<arith::NegF<'a>> + Contains<arith::Select<'a>> + Contains<arith::TruncI<'a>> + Contains<arith::ExtSI<'a>> + Contains<arith::ExtUI<'a>> + Contains<arith::IndexCast<'a>> + Contains<arith::IndexCastUI<'a>> + Contains<arith::SIToFP<'a>> + Contains<arith::UIToFP<'a>> + Contains<arith::FPToSI<'a>> + Contains<arith::FPToUI<'a>> + Contains<arith::ExtF<'a>> + Contains<arith::TruncF<'a>> + Contains<arith::CmpI<'a>> + Contains<arith::CmpF<'a>>
        + Contains<emitc::AddOp<'a>> + Contains<emitc::DivOp<'a>> + Contains<emitc::MulOp<'a>> + Contains<emitc::RemOp<'a>> + Contains<emitc::SubOp<'a>> + Contains<emitc::BitwiseAndOp<'a>> + Contains<emitc::BitwiseOrOp<'a>> + Contains<emitc::BitwiseXorOp<'a>> + Contains<emitc::BitwiseLeftShiftOp<'a>> + Contains<emitc::BitwiseRightShiftOp<'a>> + Contains<emitc::UnaryMinusOp<'a>> + Contains<emitc::ConditionalOp<'a>> + Contains<emitc::CastOp<'a>> + Contains<emitc::ConstantOp<'a>> + Contains<emitc::CmpOp<'a>> + Contains<emitc::LogicalOrOp<'a>> + Contains<emitc::LogicalAndOp<'a>> + Contains<emitc::CallOpaqueOp<'a>> + Contains<emitc::ExpressionOp<'a>> + Contains<emitc::YieldOp<'a>>
{
}

/// The emitc ops the lowerings make of their operands and a result type
#[derive(Clone, Copy)]
pub(crate) enum To {
    Add,
    Div,
    Mul,
    Rem,
    Sub,
    And,
    Or,
    Xor,
    Shl,
    Shr,
    Neg,
    Cond,
    Cast,
    LogicalOr,
    LogicalAnd,
}

/// How an arith op lowers
#[derive(Clone, Copy)]
pub(crate) enum Via {
    Plain,
    UnsignedBinary,
    Integer,
    Bitwise,
    Shift(bool),
    NegF,
    Select,
    Cast(bool),
    IToF(bool),
    FToI(bool),
    FpCast,
    Constant,
    CmpI,
    CmpF,
}

/// What builds at the rewriter's insertion point
struct E<'w, 'r, 'a, O> {
    rw: &'w mut Rewriter<'r, 'a, O>,
}

impl<'a, O: ArithEmitcRegistry<'a>> E<'_, '_, 'a, O> {
    fn ty(&self, v: ValueId) -> Type<'a> {
        self.rw.ssa().value_type(v).clone()
    }

    /// `to` of `ops`, of type `result`
    fn emitc(&mut self, to: To, ops: &[ValueId], result: Type<'a>) -> ValueId {
        let tys: Vec<Type<'a>> = ops.iter().map(|v| self.ty(*v)).collect();
        let rw = &mut *self.rw;
        match to {
            To::Add => rw.put(emitc::AddOp::default(), emitc::AddOp::state(emitc::AddOpParts { lhs: ops[0], rhs: ops[1], lhs_ty: tys[0].clone(), rhs_ty: tys[1].clone(), result }, Vec::new(), None)),
            To::Sub => rw.put(emitc::SubOp::default(), emitc::SubOp::state(emitc::SubOpParts { lhs: ops[0], rhs: ops[1], lhs_ty: tys[0].clone(), rhs_ty: tys[1].clone(), result }, Vec::new(), None)),
            To::Div => rw.put(emitc::DivOp::default(), emitc::DivOp::state(emitc::DivOpParts { operand0: ops[0], operand1: ops[1], operand0_ty: tys[0].clone(), operand1_ty: tys[1].clone(), result }, Vec::new(), None)),
            To::Mul => rw.put(emitc::MulOp::default(), emitc::MulOp::state(emitc::MulOpParts { operand0: ops[0], operand1: ops[1], operand0_ty: tys[0].clone(), operand1_ty: tys[1].clone(), result }, Vec::new(), None)),
            To::Rem => rw.put(emitc::RemOp::default(), emitc::RemOp::state(emitc::RemOpParts { operand0: ops[0], operand1: ops[1], operand0_ty: tys[0].clone(), operand1_ty: tys[1].clone(), result }, Vec::new(), None)),
            To::And => rw.put(emitc::BitwiseAndOp::default(), emitc::BitwiseAndOp::state(emitc::BitwiseAndOpParts { lhs: ops[0], rhs: ops[1], lhs_ty: tys[0].clone(), rhs_ty: tys[1].clone(), result }, Vec::new(), None)),
            To::Or => rw.put(emitc::BitwiseOrOp::default(), emitc::BitwiseOrOp::state(emitc::BitwiseOrOpParts { lhs: ops[0], rhs: ops[1], lhs_ty: tys[0].clone(), rhs_ty: tys[1].clone(), result }, Vec::new(), None)),
            To::Xor => rw.put(emitc::BitwiseXorOp::default(), emitc::BitwiseXorOp::state(emitc::BitwiseXorOpParts { lhs: ops[0], rhs: ops[1], lhs_ty: tys[0].clone(), rhs_ty: tys[1].clone(), result }, Vec::new(), None)),
            To::Shl => rw.put(emitc::BitwiseLeftShiftOp::default(), emitc::BitwiseLeftShiftOp::state(emitc::BitwiseLeftShiftOpParts { lhs: ops[0], rhs: ops[1], lhs_ty: tys[0].clone(), rhs_ty: tys[1].clone(), result }, Vec::new(), None)),
            To::Shr => rw.put(emitc::BitwiseRightShiftOp::default(), emitc::BitwiseRightShiftOp::state(emitc::BitwiseRightShiftOpParts { lhs: ops[0], rhs: ops[1], lhs_ty: tys[0].clone(), rhs_ty: tys[1].clone(), result }, Vec::new(), None)),
            To::LogicalOr => rw.put(emitc::LogicalOrOp::default(), emitc::LogicalOrOp::state(emitc::LogicalOrOpParts { lhs: ops[0], rhs: ops[1], lhs_ty: tys[0].clone(), rhs_ty: tys[1].clone(), result }, Vec::new(), None)),
            To::LogicalAnd => rw.put(emitc::LogicalAndOp::default(), emitc::LogicalAndOp::state(emitc::LogicalAndOpParts { lhs: ops[0], rhs: ops[1], lhs_ty: tys[0].clone(), rhs_ty: tys[1].clone(), result }, Vec::new(), None)),
            To::Neg => rw.put(emitc::UnaryMinusOp::default(), emitc::UnaryMinusOp::state(emitc::UnaryMinusOpParts { operand: ops[0], operand_ty: tys[0].clone(), result }, Vec::new(), None)),
            To::Cond => rw.put(emitc::ConditionalOp::default(), emitc::ConditionalOp::state(emitc::ConditionalOpParts { condition: ops[0], true_value: ops[1], false_value: ops[2], condition_ty: tys[0].clone(), result }, Vec::new(), None)),
            To::Cast => rw.put(emitc::CastOp::default(), emitc::CastOp::state(emitc::CastOpParts { source: ops[0], source_ty: tys[0].clone(), dest: result }, Vec::new(), None)),
        }
    }

    fn constant(&mut self, value: Attribute<'a>, result: Type<'a>) -> ValueId {
        self.rw.put(emitc::ConstantOp { value }, emitc::ConstantOp::state(emitc::ConstantOpParts { result }, Vec::new(), None))
    }

    fn cmp(&mut self, predicate: CmpPredicate, lhs: ValueId, rhs: ValueId) -> ValueId {
        let (lhs_ty, rhs_ty) = (self.ty(lhs), self.ty(rhs));
        self.rw.put(emitc::CmpOp { predicate, ..Default::default() }, emitc::CmpOp::state(emitc::CmpOpParts { lhs, rhs, lhs_ty, rhs_ty, result: Type::int(1) }, Vec::new(), None))
    }

    /// `v` cast to `ty` (itself where it has the type: upstream's folded cast)
    fn cast(&mut self, v: ValueId, ty: Type<'a>) -> ValueId {
        if self.ty(v) == ty {
            return v;
        }
        self.emitc(To::Cast, &[v], ty)
    }

    /// `to` of `ops` computed in type `arith`, cast to and from it
    fn through(&mut self, op: OpId, ops: &[ValueId], arith: Type<'a>, ty: Type<'a>, to: To) {
        let (l, r) = (self.cast(ops[0], arith.clone()), self.cast(ops[1], arith.clone()));
        let v = self.emitc(to, &[l, r], arith);
        let res = self.cast(v, ty);
        self.rw.replace_converted(op, &[res]);
    }

    fn nan_check(&mut self, l: ValueId, r: ValueId, unordered: bool) -> ValueId {
        let pred = if unordered { CmpPredicate::Ne } else { CmpPredicate::Eq };
        let (a, b) = (self.cmp(pred, l, l), self.cmp(pred, r, r));
        self.emitc(if unordered { To::LogicalOr } else { To::LogicalAnd }, &[a, b], Type::int(1))
    }
}

/// The emitc predicate of index `i` in `eq, ne, lt, le, gt, ge`
fn pred(i: i64) -> CmpPredicate {
    [CmpPredicate::Eq, CmpPredicate::Ne, CmpPredicate::Lt, CmpPredicate::Le, CmpPredicate::Gt, CmpPredicate::Ge][i as usize]
}

/// The integer property `name` of `op`
fn prop_int<'a, O: ArithEmitcRegistry<'a>>(ssa: &SSA<'a, O>, op: OpId, name: &str) -> Option<i64> {
    let a = mlirformat::Registry::prop(ssa.op(op), name)?;
    Some(Const::try_from(&a).ok()?.as_int()?.signed() as i64)
}

/// Whether `op` (an addi / subi / muli) says it does not wrap signed
fn nsw<'a, O: ArithEmitcRegistry<'a>>(ssa: &SSA<'a, O>, op: OpId) -> bool {
    matches!(mlirformat::Registry::prop(ssa.op(op), "overflowFlags").or_else(|| mlirformat::Registry::prop(ssa.op(op), "overflow_flags")), Some(Attribute::Extended { ext, .. }) if ext.body.as_deref().is_some_and(|b| b.contains("nsw")))
}

fn lower<'a, O: ArithEmitcRegistry<'a>, T: TypeConversion>(rw: &mut Rewriter<'_, 'a, O>, op: OpId, via: Via, to: To) -> bool {
    rw.set_before(op);
    let ssa = rw.ssa();
    let ty_of = |v: &ValueId| T::convert_one(ssa.value_type(*v));
    if ssa.operands(op).iter().any(|v| ty_of(v).is_none()) {
        return false;
    }
    let result = rw.converted_result::<T>(op, 0);
    let pred_v = prop_int(rw.ssa(), op, "predicate");
    if let Via::Constant = via {
        let Some(ty) = result else { return false };
        let ssa = rw.ssa();
        if matches!(ssa.value_type(ssa.result(op, 0)), Type::Shaped(s) if s.kind == ShapedKind::MemRef) {
            return false;
        }
        let Some(c) = ssa.get::<arith::Constant<'a>>(op) else { return false };
        let value = c.value.clone();
        let e = &mut E { rw };
        let v = e.constant(value, ty);
        e.rw.replace_converted(op, &[v]);
        return true;
    }
    let ops_ty: Vec<Type<'a>> = rw.ssa().operands(op).iter().map(|v| T::convert_one(rw.ssa().value_type(*v)).unwrap_or(Type::Index)).collect();
    let is_trunc_rounded = rw.ssa().get::<arith::TruncF<'a>>(op).is_some_and(|t| t.roundingmode.is_some());
    let nsw = nsw(rw.ssa(), op);
    // check before anything is made: no rollback
    let ok = match via {
        Via::Plain => result.is_some(),
        Via::UnsignedBinary | Via::Bitwise => matches!(result, Some(Type::Integer { .. })),
        Via::Integer | Via::Shift(_) => result.as_ref().is_some_and(|t| EmitcType::integral(t) && !i1(t)),
        Via::NegF => !matches!(&ops_ty[0], Type::Shaped(s) if s.kind != ShapedKind::MemRef) && EmitcType::supported_float(&ops_ty[0]),
        Via::Select => result.is_some() && ops_ty[0] == Type::int(1),
        Via::Cast(unsigned) => result.as_ref().is_some_and(EmitcType::integral) && EmitcType::integral(&ops_ty[0]) && !(i1(&ops_ty[0]) && !unsigned),
        Via::IToF(_) => result.as_ref().is_some_and(|t| EmitcType::supported_int(&ops_ty[0]) && EmitcType::supported_float(t)),
        Via::FToI(_) => EmitcType::supported_float(&ops_ty[0]) && result.as_ref().is_some_and(|t| EmitcType::supported_int(t) && !i1(t)),
        Via::FpCast => EmitcType::supported_float(&ops_ty[0]) && !is_trunc_rounded && result.as_ref().is_some_and(EmitcType::supported_float),
        Via::CmpI => EmitcType::integral(&ops_ty[0]) && pred_v.is_some(),
        Via::CmpF => matches!(ops_ty.get(1), Some(Type::Float(_))) && pred_v.is_some_and(|p| (0..=15).contains(&p)),
        Via::Constant => true,
    };
    if !ok {
        return false;
    }
    let Some(ops) = rw.converted_operands::<T>(op) else { return false };
    let ty = result.unwrap_or(Type::int(1));
    let e = &mut E { rw };
    match via {
        Via::Plain | Via::NegF | Via::Select | Via::FpCast => {
            let ty = if let Via::NegF = via { ops_ty[0].clone() } else { ty };
            let v = e.emitc(to, &ops, ty);
            e.rw.replace_converted(op, &[v]);
        }
        Via::UnsignedBinary => {
            let u = signedness(&ty, true);
            e.through(op, &ops, u, ty, to);
        }
        Via::Integer => {
            let wraps = matches!(&ty, Type::Integer { signedness, .. } if *signedness != mlircontext::Signedness::Unsigned) && !nsw;
            let arith = if wraps { unsigned(width(&ty)) } else { ty.clone() };
            e.through(op, &ops, arith, ty, to);
        }
        Via::Bitwise => {
            if i1(&ty) {
                let v = e.emitc(to, &ops, ty);
                e.rw.replace_converted(op, &[v]);
            } else {
                let arith = signedness(&ty, true);
                e.through(op, &ops, arith, ty, to);
            }
        }
        Via::CmpI => {
            let p = pred_v.unwrap_or(0);
            let arith = signedness(&ops_ty[0], p >= 6);
            let (l, r) = (e.cast(ops[0], arith.clone()), e.cast(ops[1], arith));
            let v = e.cmp(pred(if p >= 6 { p - 4 } else { p }), l, r);
            e.rw.replace_converted(op, &[v]);
        }
        Via::CmpF => {
            let p = pred_v.unwrap_or(0);
            let (l, r) = (ops[0], ops[1]);
            const PRED: [i64; 6] = [0, 4, 5, 2, 3, 1];
            let v = match p {
                0 | 15 => e.constant(Attribute::Bool(p == 15), Type::int(1)),
                7 | 14 => e.nan_check(l, r, p == 14),
                _ => {
                    let unordered = p >= 8;
                    let q = if unordered { PRED[p as usize - 8] } else { PRED[p as usize - 1] };
                    let cmp = e.cmp(pred(q), l, r);
                    let check = e.nan_check(l, r, unordered);
                    e.emitc(if unordered { To::LogicalOr } else { To::LogicalAnd }, &[check, cmp], Type::int(1))
                }
            };
            e.rw.replace_converted(op, &[v]);
        }
        Via::IToF(from_unsigned) => {
            let mut v = ops[0];
            let ot = ops_ty[0].clone();
            if from_unsigned {
                let u = unsigned(width(&ot));
                if u != ot {
                    v = e.emitc(To::Cast, &[v], u);
                }
            }
            let v = e.emitc(to, &[v], ty);
            e.rw.replace_converted(op, &[v]);
        }
        Via::FToI(to_unsigned) => {
            let actual = if to_unsigned { unsigned(width(&ty)) } else { ty.clone() };
            let mut v = e.emitc(to, &ops, actual);
            if to_unsigned {
                v = e.emitc(To::Cast, &[v], ty);
            }
            e.rw.replace_converted(op, &[v]);
        }
        Via::Cast(uns) => {
            let input = ops[0];
            let ot = ops_ty[0].clone();
            if i1(&ty) {
                let attr_ty = if EmitcType::pointer_wide(&ot) { Type::Index } else { ot.clone() };
                let one = e.constant(int(1, attr_ty), ot.clone());
                let and = e.emitc(To::And, &[input, one], ot);
                let v = e.emitc(to, &[and], ty);
                e.rw.replace_converted(op, &[v]);
                return true;
            }
            let truncation = matches!((&ot, &ty), (Type::Integer { width: a, .. }, Type::Integer { width: b, .. }) if a > b);
            let u = uns || truncation;
            let (dst, src) = (signedness(&ty, u), signedness(&ot, u));
            let v = e.cast(input, src);
            let c = e.emitc(to, &[v], dst);
            let res = e.cast(c, ty);
            e.rw.replace_converted(op, &[res]);
        }
        Via::Shift(uns) => {
            let arith = signedness(&ty, uns);
            let lhs = e.cast(ops[0], arith.clone());
            let rt = signedness(&ops_ty[1], true);
            let rhs = e.cast(ops[1], rt.clone());
            let bits = if EmitcType::pointer_wide(&ty) {
                let eight = e.constant(int(8, Type::Index), rt.clone());
                let call = emitc::CallOpaqueOp { callee: Attribute::str("sizeof"), ..Default::default() };
                let size = e.rw.put(call, emitc::CallOpaqueOp::state(emitc::CallOpaqueOpParts { arg_operands: vec![eight], arg_operands_ty: vec![rt.clone()], result: vec![rt.clone()] }, Vec::new(), None));
                e.emitc(To::Mul, &[eight, size], rt)
            } else {
                e.constant(int(i64::from(width(&ty)), rt.clone()), rt)
            };
            let excess = e.cmp(CmpPredicate::Lt, rhs, bits);
            let zero = int(0, if matches!(arith, Type::Integer { .. }) { arith.clone() } else { Type::Index });
            let poison = e.constant(zero, arith.clone());
            let inputs = vec![lhs, rhs, excess, poison];
            let defs_ty: Vec<Type<'a>> = inputs.iter().map(|v| e.ty(*v)).collect();
            let region = e.rw.modify(op, |s| s.create_region());
            let expr = e.rw.create(emitc::ExpressionOp::default(), emitc::ExpressionOp::state(emitc::ExpressionOpParts { defs: inputs, region, defs_ty: defs_ty.clone(), result: arith.clone() }, Vec::new(), None));
            let r = e.rw.ssa().regions(expr)[0];
            let block = e.rw.create_block(r, &defs_ty);
            let a: Vec<ValueId> = e.rw.ssa().args(block).to_vec();
            let saved = e.rw.insertion();
            e.rw.set_end(block);
            let shifted = e.emitc(to, &a[..2], arith.clone());
            let chosen = e.emitc(To::Cond, &[a[2], shifted, a[3]], arith.clone());
            e.rw.create(emitc::YieldOp::default(), emitc::YieldOp::state(emitc::YieldOpParts { result: vec![chosen], result_ty: vec![arith] }, Vec::new(), None));
            if let Some(at) = saved {
                e.rw.set_insertion(at);
            }
            let v = e.rw.ssa().result(expr, 0);
            let res = e.cast(v, ty);
            e.rw.replace_converted(op, &[res]);
        }
        Via::Constant => {}
    }
    true
}

/// A lowering of one arith op, as a type
pub(crate) trait Lowering {
    const NAME: &'static str;
    const VIA: Via;
    const TO: To;
    fn is_for<'a, O: ArithEmitcRegistry<'a>>(op: &O) -> bool;
}

macro_rules! lowering {
    ($($name:ident, $op:ident, $via:expr, $to:ident;)*) => {$(
        #[doc = concat!("`arith.", stringify!($op), "`'s lowering")]
        pub struct $name;

        impl Lowering for $name {
            const NAME: &'static str = stringify!($name);
            const VIA: Via = $via;
            const TO: To = To::$to;
            fn is_for<'a, O: ArithEmitcRegistry<'a>>(op: &O) -> bool {
                Contains::<arith::$op<'a>>::as_op(op).is_some()
            }
        }
    )*};
}

lowering! {
    ConstantLowering, Constant, Via::Constant, Cast;
    AddFLowering, AddF, Via::Plain, Add;
    DivFLowering, DivF, Via::Plain, Div;
    DivSILowering, DivSI, Via::Plain, Div;
    MulFLowering, MulF, Via::Plain, Mul;
    RemSILowering, RemSI, Via::Plain, Rem;
    SubFLowering, SubF, Via::Plain, Sub;
    DivUILowering, DivUI, Via::UnsignedBinary, Div;
    RemUILowering, RemUI, Via::UnsignedBinary, Rem;
    AddILowering, AddI, Via::Integer, Add;
    MulILowering, MulI, Via::Integer, Mul;
    SubILowering, SubI, Via::Integer, Sub;
    AndILowering, AndI, Via::Bitwise, And;
    OrILowering, OrI, Via::Bitwise, Or;
    XOrILowering, XOrI, Via::Bitwise, Xor;
    ShLILowering, ShLI, Via::Shift(true), Shl;
    ShRSILowering, ShRSI, Via::Shift(false), Shr;
    ShRUILowering, ShRUI, Via::Shift(true), Shr;
    NegFLowering, NegF, Via::NegF, Neg;
    SelectLowering, Select, Via::Select, Cond;
    TruncILowering, TruncI, Via::Cast(true), Cast;
    ExtSILowering, ExtSI, Via::Cast(false), Cast;
    ExtUILowering, ExtUI, Via::Cast(true), Cast;
    IndexCastLowering, IndexCast, Via::Cast(false), Cast;
    IndexCastUILowering, IndexCastUI, Via::Cast(true), Cast;
    SIToFPLowering, SIToFP, Via::IToF(false), Cast;
    UIToFPLowering, UIToFP, Via::IToF(true), Cast;
    FPToSILowering, FPToSI, Via::FToI(false), Cast;
    FPToUILowering, FPToUI, Via::FToI(true), Cast;
    ExtFLowering, ExtF, Via::FpCast, Cast;
    TruncFLowering, TruncF, Via::FpCast, Cast;
    CmpILowering, CmpI, Via::CmpI, Cast;
    CmpFLowering, CmpF, Via::CmpF, Cast;
}

/// The pattern of lowering `L`
pub struct ToEmitc<L, T = EmitcTypes<true, true>>(core::marker::PhantomData<(L, T)>);

impl<'a, O: ArithEmitcRegistry<'a>, L: Lowering, T: TypeConversion> Pattern<'a, O> for ToEmitc<L, T> {
    const NAME: &'static str = L::NAME;

    fn matches(op: &O) -> bool {
        L::is_for(op)
    }

    fn apply(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
        lower::<O, T>(rw, op, L::VIA, L::TO)
    }
}

type P<L, T> = ToEmitc<L, T>;

/// The patterns, on type conversion `T`
pub(super) type PatternsOf<T> = (P<ConstantLowering, T>, (P<AddFLowering, T>, (P<DivFLowering, T>, (P<DivSILowering, T>, (P<MulFLowering, T>, (P<RemSILowering, T>, (P<SubFLowering, T>, (P<DivUILowering, T>, (P<RemUILowering, T>, (P<AddILowering, T>, (P<MulILowering, T>, (P<SubILowering, T>, (P<AndILowering, T>, (P<OrILowering, T>, (P<XOrILowering, T>, (P<ShLILowering, T>, (P<ShRSILowering, T>, (P<ShRUILowering, T>, (P<NegFLowering, T>, (P<SelectLowering, T>, (P<TruncILowering, T>, (P<ExtSILowering, T>, (P<ExtUILowering, T>, (P<IndexCastLowering, T>, (P<IndexCastUILowering, T>, (P<SIToFPLowering, T>, (P<UIToFPLowering, T>, (P<FPToSILowering, T>, (P<FPToUILowering, T>, (P<ExtFLowering, T>, (P<TruncFLowering, T>, (P<CmpILowering, T>, (P<CmpFLowering, T>, ())))))))))))))))))))))))))))))))));

type Patterns = PatternsOf<EmitcTypes<true, true>>;

/// `convert-arith-to-emitc`, on any op: arith illegal
pub struct ConvertArithToEmitc;

impl<'a, O: ArithEmitcRegistry<'a>, X: Executor + Sync> Pass<'a, O, X> for ConvertArithToEmitc {
    const NAME: &'static str = "convert-arith-to-emitc";

    fn run(ssa: &mut SSA<'a, O>, op: OpId, _: &Options<'_>, _: &X) -> Result<(), Error> {
        let patterns: Selection<'a, O, Patterns> = Selection::all();
        apply_type_conversion::<O, _, (), (InDialect<arith::ArithDialect<'a>>, ())>(ssa, op, &patterns)
    }
}
