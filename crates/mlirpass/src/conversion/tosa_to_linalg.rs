use alloc::collections::BTreeMap;
use alloc::vec;
use alloc::vec::Vec;
use mlirformat::scf_hand;
use mlirformat::linalg_hand;

use crate::patterns;
use mlirformat::{Attribute, Dim, FloatKind, Signedness, Type};

use crate::patterns::RegionLocs;
use crate::TosaToTensor;
use mlirformat::interfaces::types::Ofr;
use crate::{Body, ConversionRewriter, OpId, ValueId};
use mlirformat::{AffineExpr, AffineMap, ApFloat, Const, Scalar};
use mlirformat::{arith, scf, tensor, tosa};
use mlirformat::{builtin, index, math};

type Cr<'r, 'a, 'p> = ConversionRewriter<'r, 'a, 'p>;

type Pool = BTreeMap<i64, ValueId>;

fn elem<'a>(t: &Type<'a>) -> Type<'a> {
    t.element_type().clone()
}

fn float<'a>(v: f64, ty: &Type<'a>) -> Attribute<'a> {
    let Type::Float(k) = ty else { return Attribute::integer(v as i128, ty.clone()) };
    Const::scalar(Scalar::Float(ApFloat::from_f64(*k, v).expect("a float")), ty.clone()).into()
}

fn ap<'a>(v: ApFloat, ty: &Type<'a>) -> Attribute<'a> {
    Const::scalar(Scalar::Float(v), ty.clone()).into()
}

fn width(t: &Type<'_>) -> u32 {
    t.bit_width().unwrap_or(0)
}

fn smin(w: u32) -> i128 {
    -(1i128 << (w - 1))
}

fn smax(w: u32) -> i128 {
    (1i128 << (w - 1)) - 1
}

fn cmpf(cr: &mut Cr<'_, '_, '_>, pred: i64, a: ValueId, b: ValueId) -> ValueId {
    cr.emit(arith::CmpF { predicate: arith::CmpFPredicate::try_from((pred) as i64).expect("case"), lhs: a, rhs: b, ty: cr.ty(a), result: Type::int(1), ..Default::default() })
}

fn cmpi(cr: &mut Cr<'_, '_, '_>, pred: i64, a: ValueId, b: ValueId) -> ValueId {
    cr.emit(arith::CmpI { predicate: arith::CmpIPredicate::try_from((pred) as i64).expect("case"), lhs: a, rhs: b, ty: cr.ty(a), result: Type::int(1), ..Default::default() })
}

const UNO: i64 = 14;

pub struct TosaToLinalg;

impl Body<'_> {
    pub(super) fn zp_value(&self, v: ValueId) -> Option<i64> {
        match Const::try_from(&self.constant_of(v)?).ok()?.at(0) {
            Scalar::Float(f) => Some(if f.is_zero() { 0 } else { -1 }),
            Scalar::Int(i) => Some(i.signed() as i64),
            Scalar::Complex(..) | Scalar::ComplexFloat(..) | Scalar::Wide(_) => None,
        }
    }
}

/// The elementwise tosa ops lowered to a `linalg.generic`
#[derive(Clone, Copy, PartialEq, Eq)]
enum Pointwise {
    Add,
    Sub,
    Mul,
    Intdiv,
    Negate,
    Pow,
    Reciprocal,
    Rsqrt,
    Log,
    Exp,
    Abs,
    Sin,
    Cos,
    Tanh,
    Erf,
    BitwiseAnd,
    BitwiseOr,
    BitwiseNot,
    BitwiseXor,
    LogicalAnd,
    LogicalNot,
    LogicalOr,
    LogicalXor,
    Cast,
    LogicalLeftShift,
    LogicalRightShift,
    ArithmeticRightShift,
    Clz,
    Select,
    Greater,
    GreaterEqual,
    Equal,
    Maximum,
    Minimum,
    Ceil,
    Floor,
    Clamp,
    Sigmoid,
}

/// The tosa reductions, `tosa.argmax` taking the maximum
#[derive(Clone, Copy, PartialEq, Eq)]
enum Reduce {
    All,
    Any,
    Min,
    Max,
    Sum,
    Product,
    ArgMax,
}

#[patterns(converter)]
impl TosaToLinalg {
    fn ty<'a>(cr: &Cr<'_, 'a, '_>, v: ValueId) -> Type<'a> {
        cr.rw.body[v].ty.clone()
    }

    fn zp(cr: &Cr<'_, '_, '_>, op: OpId, i: usize) -> Option<i64> {
        cr.rw.body.zp_value(*cr.rw.body[op].operands().get(i)?)
    }

    fn nan_ignore(cr: &Cr<'_, '_, '_>, op: OpId) -> bool {
        matches!(cr.rw.body[op].get("nan_mode"), Some(Attribute::Extended { ext, .. }) if ext.body.as_deref().is_some_and(|b| b.contains("IGNORE")))
    }

    fn nan_check(cr: &mut Cr<'_, '_, '_>, op: OpId, l: ValueId, r: ValueId, res: ValueId) -> ValueId {
        if !matches!(Self::ty(cr, l), Type::Float(_)) || !Self::nan_ignore(cr, op) {
            return res;
        }
        let ln = cmpf(cr, UNO, l, l);
        let rn = cmpf(cr, UNO, r, r);
        let ty = Self::ty(cr, res);
        let x = cr.emit(arith::Select { condition: ln, true_value: r, false_value: res, condition_ty: cr.ty(ln), result: ty.clone(), ..Default::default() });
        cr.emit(arith::Select { condition: rn, true_value: l, false_value: x, condition_ty: cr.ty(rn), result: ty, ..Default::default() })
    }

    fn clamp_int(cr: &mut Cr<'_, '_, '_>, v: ValueId, min: ValueId, max: ValueId, unsigned: bool) -> ValueId {
        let ty = cr.ty(min);
        if unsigned {
            let a = cr.emit(arith::MaxUI { lhs: min, rhs: v, result: ty.clone(), ..Default::default() });
            cr.emit(arith::MinUI { lhs: max, rhs: a, result: ty, ..Default::default() })
        } else {
            let a = cr.emit(arith::MaxSI { lhs: min, rhs: v, result: ty.clone(), ..Default::default() });
            cr.emit(arith::MinSI { lhs: max, rhs: a, result: ty, ..Default::default() })
        }
    }

    fn clamp_float(cr: &mut Cr<'_, '_, '_>, v: ValueId, min: ValueId, max: ValueId) -> ValueId {
        let a = cr.emit(arith::MinimumF { lhs: v, rhs: max, result: cr.ty(v), ..Default::default() });
        cr.emit(arith::MaximumF { lhs: a, rhs: min, result: cr.ty(a), ..Default::default() })
    }

    fn attr_f64(cr: &Cr<'_, '_, '_>, op: OpId, name: &str) -> Option<ApFloat> {
        match Const::try_from(&cr.rw.body[op].get(name)?).ok()?.values[0] {
            Scalar::Float(f) => Some(f),
            _ => None,
        }
    }

    fn attr_int(cr: &Cr<'_, '_, '_>, op: OpId, name: &str) -> Option<i128> {
        Const::try_from(&cr.rw.body[op].get(name)?).ok()?.as_int().map(|i| i.signed())
    }

    fn elementwise_body<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, kind: Pointwise, args: &[ValueId], rt: &Type<'a>) -> Option<ValueId> {
        let b = &*cr.rw.body;
        let et = elem(&b[b[op].operands()[0]].ty);
        let is_f = matches!(et, Type::Float(_));
        let is_i = matches!(et, Type::Integer { .. });
        let signless = matches!(et, Type::Integer { signedness: Signedness::Signless, .. });
        let i1 = et == Type::int(1);
        let round = b[op].has_flag("round");
        let rt = rt.clone();
        Some(match (kind, is_f, is_i) {
            (Pointwise::Abs, true, _) => { let o_: &[ValueId] = args; cr.emit(math::AbsF { operand: o_[0], result: rt, ..Default::default() }) },
            (Pointwise::Abs, _, true) => {
                let z = cr.constant(Attribute::integer(0, et.clone()), et.clone());
                let n = cr.emit(arith::SubI { lhs: z, rhs: args[0], result: cr.ty(z), ..Default::default() });
                cr.emit(arith::MaxSI { lhs: args[0], rhs: n, result: cr.ty(args[0]), ..Default::default() })
            }
            (Pointwise::Add, true, _) => { let o_: &[ValueId] = args; cr.emit(arith::AddF { lhs: o_[0], rhs: o_[1], result: rt, ..Default::default() }) },
            (Pointwise::Add, _, true) => { let o_: &[ValueId] = args; cr.emit(arith::AddI { lhs: o_[0], rhs: o_[1], result: rt, ..Default::default() }) },
            (Pointwise::Sub, true, _) => { let o_: &[ValueId] = args; cr.emit(arith::SubF { lhs: o_[0], rhs: o_[1], result: rt, ..Default::default() }) },
            (Pointwise::Sub, _, true) => { let o_: &[ValueId] = args; cr.emit(arith::SubI { lhs: o_[0], rhs: o_[1], result: rt, ..Default::default() }) },
            (Pointwise::Intdiv, _, true) => { let o_: &[ValueId] = args; cr.emit(arith::DivSI { lhs: o_[0], rhs: o_[1], result: rt, ..Default::default() }) },
            (Pointwise::Reciprocal, true, _) => {
                let one = cr.constant(float(1.0, &et), et.clone());
                cr.emit(arith::DivF { lhs: one, rhs: args[0], result: rt, ..Default::default() })
            }
            (Pointwise::Mul, ..) => {
                let shift_v = b[op].operands()[2];
                let sc = b.constant_of(shift_v).and_then(|a| Const::try_from(&a).ok());
                let constant = sc.is_some();
                let shift = sc.and_then(|c| c.at(0).int()).map_or(0, |i| i.signed() as i64);
                if is_f {
                    if shift != 0 {
                        return None;
                    }
                    return Some({ let o_: &[ValueId] = &args[..2]; cr.emit(arith::MulF { lhs: o_[0], rhs: o_[1], result: rt, ..Default::default() }) });
                }
                if !is_i {
                    return None;
                }
                let (mut a, mut bb) = (args[0], args[1]);
                if shift > 0 || !constant {
                    let sconst = constant.then(|| cr.constant(Attribute::integer(i128::from(shift), (Type::int(8)).clone()), Type::int(8)));
                    let i32t = Type::int(32);
                    if Self::ty(cr, a) != i32t {
                        a = cr.emit(arith::ExtSI { input: a, in_ty: cr.ty(a), out: i32t.clone(), ..Default::default() });
                    }
                    if Self::ty(cr, bb) != i32t {
                        bb = cr.emit(arith::ExtSI { input: bb, in_ty: cr.ty(bb), out: i32t.clone(), ..Default::default() });
                    }
                    let s = sconst.unwrap_or(args[2]);
                    let r = Attribute::dialect("tosa.rounding_mode", "<SINGLE_ROUND>");
                    let (at, bt, st) = (cr.ty(a), cr.ty(bb), cr.ty(s));
                    return Some(cr.emit(tosa::ApplyScaleOp { value: a, multiplier: bb, shift: s, rounding_mode: r, value_ty: at, multiplier_ty: bt, shift_ty: st, output: i32t, ..Default::default() }));
                }
                let cw = width(&rt);
                if width(&Self::ty(cr, a)) < cw {
                    a = cr.emit(arith::ExtSI { input: a, in_ty: cr.ty(a), out: rt.clone(), ..Default::default() });
                }
                if width(&Self::ty(cr, bb)) < cw {
                    bb = cr.emit(arith::ExtSI { input: bb, in_ty: cr.ty(bb), out: rt.clone(), ..Default::default() });
                }
                cr.emit(arith::MulI { lhs: a, rhs: bb, result: rt, ..Default::default() })
            }
            (Pointwise::Negate, ..) => {
                let (izp, ozp) = (Self::zp(cr, op, 1), Self::zp(cr, op, 2));
                if is_f {
                    return Some({ let o_: &[ValueId] = &args[..1]; cr.emit(arith::NegF { operand: o_[0], result: rt, ..Default::default() }) });
                }
                if !is_i {
                    return None;
                }
                let iw = width(&et);
                let (it, zp_add) = match (izp, ozp) {
                    (Some(i), Some(o)) => {
                        let add = i + o;
                        let maxv = smax(iw) + i128::from(add.abs()) + 1;
                        let w = if maxv <= smax(16) { 16 } else if maxv <= smax(32) { 32 } else { 64 };
                        let t = Type::int(w);
                        (t.clone(), cr.constant(Attribute::integer(i128::from(add), t.clone()), t))
                    }
                    _ => {
                        let t = Type::int(64);
                        let (mut a1, mut a2) = (args[1], args[2]);
                        if Self::ty(cr, a1) != t {
                            a1 = cr.emit(arith::ExtSI { input: a1, in_ty: cr.ty(a1), out: t.clone(), ..Default::default() });
                        }
                        if Self::ty(cr, a2) != t {
                            a2 = cr.emit(arith::ExtSI { input: a2, in_ty: cr.ty(a2), out: t.clone(), ..Default::default() });
                        }
                        (t.clone(), cr.emit(arith::AddI { lhs: a1, rhs: a2, result: t, ..Default::default() }))
                    }
                };
                let mut ext = args[0];
                if Self::ty(cr, ext) != it {
                    ext = cr.emit(arith::ExtSI { input: ext, in_ty: cr.ty(ext), out: it.clone(), ..Default::default() });
                }
                let sub = cr.emit(arith::SubI { lhs: zp_add, rhs: ext, result: cr.ty(zp_add), ..Default::default() });
                let mn = cr.constant(Attribute::integer(smin(iw), it.clone()), it.clone());
                let mx = cr.constant(Attribute::integer(smax(iw), it.clone()), it.clone());
                let c = Self::clamp_int(cr, sub, mn, mx, false);
                if it == et { c } else { cr.emit(arith::TruncI { input: c, in_ty: cr.ty(c), out: et.clone(), ..Default::default() }) }
            }
            (Pointwise::BitwiseAnd, _, true) => { let o_: &[ValueId] = args; cr.emit(arith::AndI { lhs: o_[0], rhs: o_[1], result: rt, ..Default::default() }) },
            (Pointwise::BitwiseOr, _, true) => { let o_: &[ValueId] = args; cr.emit(arith::OrI { lhs: o_[0], rhs: o_[1], result: rt, ..Default::default() }) },
            (Pointwise::BitwiseNot, _, true) => {
                let ones = cr.constant(Attribute::integer(-1, et.clone()), et.clone());
                cr.emit(arith::XOrI { lhs: args[0], rhs: ones, result: rt, ..Default::default() })
            }
            (Pointwise::BitwiseXor, _, true) => { let o_: &[ValueId] = args; cr.emit(arith::XOrI { lhs: o_[0], rhs: o_[1], result: rt, ..Default::default() }) },
            (Pointwise::LogicalLeftShift, _, true) => { let o_: &[ValueId] = args; cr.emit(arith::ShLI { lhs: o_[0], rhs: o_[1], result: rt, ..Default::default() }) },
            (Pointwise::LogicalRightShift, _, true) => { let o_: &[ValueId] = args; cr.emit(arith::ShRUI { lhs: o_[0], rhs: o_[1], result: rt, ..Default::default() }) },
            (Pointwise::ArithmeticRightShift, _, true) => {
                let result = { let o_: &[ValueId] = args; cr.emit(arith::ShRSI { lhs: o_[0], rhs: o_[1], result: rt.clone(), ..Default::default() }) };
                if !round {
                    return Some(result);
                }
                let i1t = Type::int(1);
                let one = cr.constant(Attribute::integer(1, et.clone()), et.clone());
                let zero = cr.constant(Attribute::integer(0, et.clone()), et.clone());
                let i1z = cr.constant(Attribute::integer(0, i1t.clone()), i1t.clone());
                let i1o = cr.constant(Attribute::integer(1, i1t.clone()), i1t.clone());
                let gt = cmpi(cr, 4, args[1], zero);
                let sub = cr.emit(arith::SubI { lhs: args[1], rhs: one, result: rt.clone(), ..Default::default() });
                let sh = cr.emit(arith::ShRSI { lhs: args[0], rhs: sub, result: rt.clone(), ..Default::default() });
                let tr = cr.emit(arith::TruncI { input: sh, in_ty: cr.ty(sh), out: i1t.clone(), ..Default::default() });
                let odd = cr.emit(arith::AndI { lhs: tr, rhs: i1o, result: i1t.clone(), ..Default::default() });
                let should = cr.emit(arith::Select { condition: gt, true_value: odd, false_value: i1z, condition_ty: cr.ty(gt), result: i1t, ..Default::default() });
                let ext = cr.emit(arith::ExtUI { input: should, in_ty: cr.ty(should), out: rt.clone(), ..Default::default() });
                cr.emit(arith::AddI { lhs: result, rhs: ext, result: rt, ..Default::default() })
            }
            (Pointwise::Clz, _, true) => { let o_: &[ValueId] = &args[..1]; cr.emit(math::CountLeadingZerosOp { operand: o_[0], result: et.clone(), ..Default::default() }) },
            (Pointwise::LogicalAnd, ..) if i1 => { let o_: &[ValueId] = args; cr.emit(arith::AndI { lhs: o_[0], rhs: o_[1], result: rt, ..Default::default() }) },
            (Pointwise::LogicalNot, ..) if i1 => {
                let one = cr.constant(Attribute::integer(1, et.clone()), et.clone());
                cr.emit(arith::XOrI { lhs: args[0], rhs: one, result: rt, ..Default::default() })
            }
            (Pointwise::LogicalOr, ..) if i1 => { let o_: &[ValueId] = args; cr.emit(arith::OrI { lhs: o_[0], rhs: o_[1], result: rt, ..Default::default() }) },
            (Pointwise::LogicalXor, ..) if i1 => { let o_: &[ValueId] = args; cr.emit(arith::XOrI { lhs: o_[0], rhs: o_[1], result: rt, ..Default::default() }) },
            (Pointwise::Pow, true, _) => cr.emit(math::PowFOp { lhs: args[0], rhs: args[1], result: rt, ..Default::default() }),
            (Pointwise::Rsqrt, true, _) => cr.emit(math::RsqrtOp { operand: args[0], result: rt, ..Default::default() }),
            (Pointwise::Log, true, _) => cr.emit(math::LogOp { operand: args[0], result: rt, ..Default::default() }),
            (Pointwise::Exp, true, _) => cr.emit(math::ExpOp { operand: args[0], result: rt, ..Default::default() }),
            (Pointwise::Sin, true, _) => cr.emit(math::SinOp { operand: args[0], result: rt, ..Default::default() }),
            (Pointwise::Cos, true, _) => cr.emit(math::CosOp { operand: args[0], result: rt, ..Default::default() }),
            (Pointwise::Tanh, true, _) => cr.emit(math::TanhOp { operand: args[0], result: rt, ..Default::default() }),
            (Pointwise::Erf, true, _) => cr.emit(math::ErfOp { operand: args[0], result: rt, ..Default::default() }),
            (Pointwise::Ceil, true, _) => cr.emit(math::CeilOp { operand: args[0], result: rt, ..Default::default() }),
            (Pointwise::Floor, true, _) => cr.emit(math::FloorOp { operand: args[0], result: rt, ..Default::default() }),
            (Pointwise::Greater, true, _) => cmpf(cr, 2, args[0], args[1]),
            (Pointwise::Greater, ..) if signless => cmpi(cr, 4, args[0], args[1]),
            (Pointwise::GreaterEqual, true, _) => cmpf(cr, 3, args[0], args[1]),
            (Pointwise::GreaterEqual, ..) if signless => cmpi(cr, 5, args[0], args[1]),
            (Pointwise::Equal, true, _) => cmpf(cr, 1, args[0], args[1]),
            (Pointwise::Equal, ..) if signless => cmpi(cr, 0, args[0], args[1]),
            (Pointwise::Select, ..) => {
                let e1 = elem(&b[b[op].operands()[1]].ty);
                if !matches!(e1, Type::Float(_) | Type::Integer { .. }) {
                    return None;
                }
                let ty = Self::ty(cr, args[1]);
                { let o_: &[ValueId] = &args[..3]; cr.emit(arith::Select { condition: o_[0], true_value: o_[1], false_value: o_[2], condition_ty: cr.ty(o_[0]), result: ty, ..Default::default() }) }
            }
            (Pointwise::Maximum, true, _) => {
                let m = cr.emit(arith::MaximumF { lhs: args[0], rhs: args[1], result: cr.ty(args[0]), ..Default::default() });
                Self::nan_check(cr, op, args[0], args[1], m)
            }
            (Pointwise::Maximum, ..) if signless => cr.emit(arith::MaxSI { lhs: args[0], rhs: args[1], result: cr.ty(args[0]), ..Default::default() }),
            (Pointwise::Minimum, true, _) => {
                let m = cr.emit(arith::MinimumF { lhs: args[0], rhs: args[1], result: cr.ty(args[0]), ..Default::default() });
                Self::nan_check(cr, op, args[0], args[1], m)
            }
            (Pointwise::Minimum, ..) if signless => cr.emit(arith::MinSI { lhs: args[0], rhs: args[1], result: cr.ty(args[0]), ..Default::default() }),
            (Pointwise::Clamp, true, _) => {
                let Type::Float(k) = et else { return None };
                let (lo, hi) = (Self::attr_f64(cr, op, "min_val")?, Self::attr_f64(cr, op, "max_val")?);
                let conv = |f: ApFloat| if f.kind == k { f } else { ApFloat::from_f64(k, f.to_f64()).expect("a float") };
                let mn = cr.constant(ap(conv(lo), &et), et.clone());
                let mx = cr.constant(ap(conv(hi), &et), et.clone());
                let r = Self::clamp_float(cr, args[0], mn, mx);
                if !Self::nan_ignore(cr, op) {
                    return Some(r);
                }
                let nan = cmpf(cr, UNO, args[0], args[0]);
                cr.emit(arith::Select { condition: nan, true_value: mn, false_value: r, condition_ty: cr.ty(nan), result: et.clone(), ..Default::default() })
            }
            (Pointwise::Clamp, _, true) => {
                let (mut lo, mut hi) = (Self::attr_int(cr, op, "min_val")?, Self::attr_int(cr, op, "max_val")?);
                let w = width(&et);
                let unsigned = matches!(et, Type::Integer { signedness: Signedness::Unsigned, .. });
                let (rmin, rmax) = if unsigned {
                    (0, if w <= 63 { (1i128 << w) - 1 } else { i128::from(i64::MAX) })
                } else if w <= 64 {
                    (smin(w), smax(w))
                } else {
                    (i128::from(i64::MIN), i128::from(i64::MAX))
                };
                if unsigned {
                    lo = lo.rem_euclid(1i128 << w);
                    hi = hi.rem_euclid(1i128 << w);
                }
                lo = lo.max(rmin).min(rmax);
                hi = hi.max(rmin).min(rmax);
                let t = Type::int(w);
                let mn = cr.constant(Attribute::integer(lo, t.clone()), t.clone());
                let mx = cr.constant(Attribute::integer(hi, t.clone()), t);
                Self::clamp_int(cr, args[0], mn, mx, unsigned)
            }
            (Pointwise::Sigmoid, true, _) => {
                let one = cr.constant(float(1.0, &et), et.clone());
                let n = { let o_: &[ValueId] = &args[..1]; cr.emit(arith::NegF { operand: o_[0], result: rt.clone(), ..Default::default() }) };
                let e = cr.emit(math::ExpOp { operand: n, result: rt.clone(), ..Default::default() });
                let a = cr.emit(arith::AddF { lhs: e, rhs: one, result: rt.clone(), ..Default::default() });
                cr.emit(arith::DivF { lhs: one, rhs: a, result: rt, ..Default::default() })
            }
            (Pointwise::Cast, ..) => return Self::cast_body(cr, args[0], &et, &rt),
            _ => return None,
        })
    }

    fn cast_body<'a>(cr: &mut Cr<'_, 'a, '_>, arg: ValueId, src: &Type<'a>, dst: &Type<'a>) -> Option<ValueId> {
        let (sf, df) = (matches!(src, Type::Float(_)), matches!(dst, Type::Float(_)));
        let (si, di) = (matches!(src, Type::Integer { .. }), matches!(dst, Type::Integer { .. }));
        if !(sf || si) || !(df || di) {
            return None;
        }
        let extend = width(src) < width(dst);
        let dst = dst.clone();
        if src == &dst {
            return Some(arg);
        }
        let src_i1 = *src == Type::int(1);
        Some(match () {
            _ if sf && df && extend => cr.emit(arith::ExtF { input: arg, in_ty: cr.ty(arg), out: dst, ..Default::default() }),
            _ if sf && df => cr.emit(arith::TruncF { input: arg, in_ty: cr.ty(arg), out: dst, ..Default::default() }),
            _ if src_i1 && df => cr.emit(arith::UIToFP { input: arg, in_ty: cr.ty(arg), out: dst, ..Default::default() }),
            _ if src_i1 && di && extend => cr.emit(arith::ExtUI { input: arg, in_ty: cr.ty(arg), out: dst, ..Default::default() }),
            _ if matches!(src, Type::Integer { signedness: Signedness::Unsigned, .. }) && df => {
                let c = cr.emit(builtin::UnrealizedConversionCast { inputs: alloc::vec![arg], input_types: alloc::vec![cr.ty(arg)], outputs: alloc::vec![Type::int(width(src))], ..Default::default() });
                cr.emit(arith::UIToFP { input: c, in_ty: cr.ty(c), out: dst, ..Default::default() })
            }
            _ if si && df => cr.emit(arith::SIToFP { input: arg, in_ty: cr.ty(arg), out: dst, ..Default::default() }),
            _ if sf && dst == Type::int(1) => {
                let z = cr.constant(float(0.0, src), src.clone());
                cmpf(cr, 13, arg, z)
            }
            _ if sf && di => {
                let Type::Float(k) = src else { return None };
                let rounded = cr.emit(math::RoundEvenOp { operand: arg, result: src.clone(), ..Default::default() });
                let dw = width(&dst);
                let max_exp: i64 = match k {
                    FloatKind::F16 => 15,
                    FloatKind::BF16 | FloatKind::F32 => 127,
                    FloatKind::F64 => 1023,
                    _ => 127,
                };
                if i64::from(dw) - 1 > max_exp {
                    let conv = cr.emit(arith::FPToSI { input: rounded, in_ty: cr.ty(rounded), out: dst.clone(), ..Default::default() });
                    let pinf = cr.constant(float(f64::INFINITY, src), src.clone());
                    let ninf = cr.constant(float(f64::NEG_INFINITY, src), src.clone());
                    let over = cmpf(cr, 8, rounded, pinf);
                    let under = cmpf(cr, 8, rounded, ninf);
                    let imin = cr.constant(Attribute::integer(smin(dw), dst.clone()), dst.clone());
                    let imax = cr.constant(Attribute::integer(smax(dw), dst.clone()), dst.clone());
                    let mc = cr.emit(arith::Select { condition: over, true_value: imax, false_value: conv, condition_ty: cr.ty(over), result: dst.clone(), ..Default::default() });
                    return Some(cr.emit(arith::Select { condition: under, true_value: imin, false_value: mc, condition_ty: cr.ty(under), result: dst, ..Default::default() }));
                }
                let mant: u32 = match k {
                    FloatKind::F16 => 11,
                    FloatKind::BF16 => 8,
                    FloatKind::F32 => 24,
                    FloatKind::F64 => 53,
                    _ => 24,
                };
                let imin_fp = cr.constant(float(smin(dw) as f64, src), src.clone());
                if mant >= dw - 1 {
                    let imax_fp = cr.constant(float(smax(dw) as f64, src), src.clone());
                    let c = Self::clamp_float(cr, rounded, imin_fp, imax_fp);
                    return Some(cr.emit(arith::FPToSI { input: c, in_ty: cr.ty(c), out: dst, ..Default::default() }));
                }
                let plus1 = cr.constant(float(smax(dw) as f64 + 1.0, src), src.clone());
                let imax = cr.constant(Attribute::integer(smax(dw), dst.clone()), dst.clone());
                let mcf = cr.emit(arith::MaximumF { lhs: rounded, rhs: imin_fp, result: cr.ty(rounded), ..Default::default() });
                let mc = cr.emit(arith::FPToSI { input: mcf, in_ty: cr.ty(mcf), out: dst.clone(), ..Default::default() });
                let over = cmpf(cr, 10, rounded, plus1);
                cr.emit(arith::Select { condition: over, true_value: imax, false_value: mc, condition_ty: cr.ty(over), result: dst, ..Default::default() })
            }
            _ if si && dst == Type::int(1) => {
                let t = Type::int(width(src));
                let z = cr.constant(Attribute::integer(0, t.clone()), t);
                cmpi(cr, 1, arg, z)
            }
            _ if si && di && extend => cr.emit(arith::ExtSI { input: arg, in_ty: cr.ty(arg), out: dst, ..Default::default() }),
            _ if si && di => cr.emit(arith::TruncI { input: arg, in_ty: cr.ty(arg), out: dst, ..Default::default() }),
            _ => return None,
        })
    }

    fn pool_index(cr: &mut Cr<'_, '_, '_>, pool: &mut Pool, i: i64) -> ValueId {
        if let Some(v) = pool.get(&i) {
            return *v;
        }
        let v = cr.cidx(i);
        pool.insert(i, v);
        v
    }

    fn pool_dim(cr: &mut Cr<'_, '_, '_>, pool: &mut Pool, t: ValueId, i: i64) -> ValueId {
        let k = Self::pool_index(cr, pool, i);
        cr.emit(tensor::DimOp { source: t, index: k, source_ty: cr.ty(t), index_ty: Type::Index, result: Type::Index, ..Default::default() })
    }

    fn target_size(cr: &mut Cr<'_, '_, '_>, pool: &mut Pool, ops: &[ValueId], d: usize) -> (Ofr, Option<ValueId>) {
        for o in ops {
            let s = (Self::ty(cr, *o)).dims().unwrap_or_default()[d];
            if s != Dim::DYNAMIC && s > 1 {
                return (Ofr::C(s), Some(*o));
            }
        }
        let dynamic: Vec<ValueId> = ops.iter().copied().filter(|o| (Self::ty(cr, *o)).dims().unwrap_or_default()[d] == Dim::DYNAMIC).collect();
        if dynamic.is_empty() {
            return (Ofr::C(1), Some(ops[0]));
        }
        let mut t = Self::pool_dim(cr, pool, dynamic[0], d as i64);
        if dynamic.len() == 1 {
            return (Ofr::V(t), Some(dynamic[0]));
        }
        for o in &dynamic[1..] {
            let n = Self::pool_dim(cr, pool, *o, d as i64);
            t = cr.emit(arith::MaxUI { lhs: t, rhs: n, result: cr.ty(t), ..Default::default() });
        }
        (Ofr::V(t), None)
    }

    fn broadcast_dim(cr: &mut Cr<'_, '_, '_>, pool: &mut Pool, operand: ValueId, d: usize, target: Ofr, master: Option<ValueId>) -> ValueId {
        let ot = Self::ty(cr, operand);
        let dims = ot.dims().unwrap_or_default();
        if dims[d] != Dim::DYNAMIC || Some(operand) == master {
            return operand;
        }
        let rank = dims.len();
        let bmap = AffineMap { dims: rank as u32, syms: 0, results: (0..rank as u32).map(|i| if i as usize == d { AffineExpr::Const(0) } else { AffineExpr::Dim(i) }).collect() };
        let maps = [bmap, AffineMap::identity(rank as u32)];
        let one = Self::pool_index(cr, pool, 1);
        let rs = Self::pool_dim(cr, pool, operand, d as i64);
        let need = cmpi(cr, 0, rs, one);
        let op = { let __region_then_region = cr.rw.new_region(); let __region_else_region = cr.rw.new_region(); cr.rw.emit_with(alloc::boxed::Box::new(scf_hand::If { condition: need, then_region: __region_then_region, else_region: __region_else_region, condition_ty: Type::I1, results: alloc::vec![ot.clone()], ..Default::default() }), |b, o| {
            for _ in 0..2 {
                let r = b.add_region(o);
                b.add_block(r, &[]);
            }
        }) };
        let (then, other) = (cr.rw.body.top_block(op), {
            let r = cr.rw.body[op].regions()[1];
            cr.rw.body[r].blocks[0]
        });
        let saved = cr.rw.ip;
        cr.rw.set_end(then);
        let mut local = Pool::new();
        let mut shape = Vec::new();
        for (i, s) in dims.iter().enumerate() {
            shape.push(if i == d {
                target
            } else if *s == Dim::DYNAMIC {
                Ofr::V(Self::pool_dim(cr, &mut local, operand, i as i64))
            } else {
                Ofr::C(*s)
            });
        }
        let out = cr.empty_mixed(&shape, elem(&ot));
        let out_ty = Self::ty(cr, out);
        let g = cr.generic(core::slice::from_ref(&out_ty), &[operand], &[out], &maps, &vec![true; rank], &mut |_, a| vec![a[0]]);
        let gr = cr.rw.body[g].results[0];
        let cast = cr.rw.emit_or_fold(tensor::CastOp { source: gr, source_ty: cr.rw.body[gr].ty.clone(), dest: ot.clone(), ..Default::default() })[0];
        cr.rw.emit(scf::YieldOp { results: alloc::vec![cast], results_ty: alloc::vec![cr.rw.body[cast].ty.clone()], ..Default::default() });
        cr.rw.set_end(other);
        cr.rw.emit(scf::YieldOp { results: alloc::vec![operand], results_ty: alloc::vec![cr.rw.body[operand].ty.clone()], ..Default::default() });
        cr.rw.ip = saved;
        cr.rw.body[op].results[0]
    }

    #[convert(tosa::AddOp)]
    fn pointwise_add<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, o: &[Vec<ValueId>], _: tosa::AddOp<'a>) -> bool {
        Self::pointwise(cr, op, o, Pointwise::Add)
    }

    #[convert(tosa::SubOp)]
    fn pointwise_sub<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, o: &[Vec<ValueId>], _: tosa::SubOp<'a>) -> bool {
        Self::pointwise(cr, op, o, Pointwise::Sub)
    }

    #[convert(tosa::MulOp)]
    fn pointwise_mul<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, o: &[Vec<ValueId>], _: tosa::MulOp<'a>) -> bool {
        Self::pointwise(cr, op, o, Pointwise::Mul)
    }

    #[convert(tosa::IntDivOp)]
    fn pointwise_intdiv<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, o: &[Vec<ValueId>], _: tosa::IntDivOp<'a>) -> bool {
        Self::pointwise(cr, op, o, Pointwise::Intdiv)
    }

    #[convert(tosa::NegateOp)]
    fn pointwise_negate<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, o: &[Vec<ValueId>], _: tosa::NegateOp<'a>) -> bool {
        Self::pointwise(cr, op, o, Pointwise::Negate)
    }

    #[convert(tosa::PowOp)]
    fn pointwise_pow<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, o: &[Vec<ValueId>], _: tosa::PowOp<'a>) -> bool {
        Self::pointwise(cr, op, o, Pointwise::Pow)
    }

    #[convert(tosa::ReciprocalOp)]
    fn pointwise_reciprocal<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, o: &[Vec<ValueId>], _: tosa::ReciprocalOp<'a>) -> bool {
        Self::pointwise(cr, op, o, Pointwise::Reciprocal)
    }

    #[convert(tosa::RsqrtOp)]
    fn pointwise_rsqrt<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, o: &[Vec<ValueId>], _: tosa::RsqrtOp<'a>) -> bool {
        Self::pointwise(cr, op, o, Pointwise::Rsqrt)
    }

    #[convert(tosa::LogOp)]
    fn pointwise_log<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, o: &[Vec<ValueId>], _: tosa::LogOp<'a>) -> bool {
        Self::pointwise(cr, op, o, Pointwise::Log)
    }

    #[convert(tosa::ExpOp)]
    fn pointwise_exp<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, o: &[Vec<ValueId>], _: tosa::ExpOp<'a>) -> bool {
        Self::pointwise(cr, op, o, Pointwise::Exp)
    }

    #[convert(tosa::AbsOp)]
    fn pointwise_abs<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, o: &[Vec<ValueId>], _: tosa::AbsOp<'a>) -> bool {
        Self::pointwise(cr, op, o, Pointwise::Abs)
    }

    #[convert(tosa::SinOp)]
    fn pointwise_sin<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, o: &[Vec<ValueId>], _: tosa::SinOp<'a>) -> bool {
        Self::pointwise(cr, op, o, Pointwise::Sin)
    }

    #[convert(tosa::CosOp)]
    fn pointwise_cos<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, o: &[Vec<ValueId>], _: tosa::CosOp<'a>) -> bool {
        Self::pointwise(cr, op, o, Pointwise::Cos)
    }

    #[convert(tosa::TanhOp)]
    fn pointwise_tanh<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, o: &[Vec<ValueId>], _: tosa::TanhOp<'a>) -> bool {
        Self::pointwise(cr, op, o, Pointwise::Tanh)
    }

    #[convert(tosa::ErfOp)]
    fn pointwise_erf<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, o: &[Vec<ValueId>], _: tosa::ErfOp<'a>) -> bool {
        Self::pointwise(cr, op, o, Pointwise::Erf)
    }

    #[convert(tosa::BitwiseAndOp)]
    fn pointwise_bitwise_and<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, o: &[Vec<ValueId>], _: tosa::BitwiseAndOp<'a>) -> bool {
        Self::pointwise(cr, op, o, Pointwise::BitwiseAnd)
    }

    #[convert(tosa::BitwiseOrOp)]
    fn pointwise_bitwise_or<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, o: &[Vec<ValueId>], _: tosa::BitwiseOrOp<'a>) -> bool {
        Self::pointwise(cr, op, o, Pointwise::BitwiseOr)
    }

    #[convert(tosa::BitwiseNotOp)]
    fn pointwise_bitwise_not<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, o: &[Vec<ValueId>], _: tosa::BitwiseNotOp<'a>) -> bool {
        Self::pointwise(cr, op, o, Pointwise::BitwiseNot)
    }

    #[convert(tosa::BitwiseXorOp)]
    fn pointwise_bitwise_xor<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, o: &[Vec<ValueId>], _: tosa::BitwiseXorOp<'a>) -> bool {
        Self::pointwise(cr, op, o, Pointwise::BitwiseXor)
    }

    #[convert(tosa::LogicalAndOp)]
    fn pointwise_logical_and<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, o: &[Vec<ValueId>], _: tosa::LogicalAndOp<'a>) -> bool {
        Self::pointwise(cr, op, o, Pointwise::LogicalAnd)
    }

    #[convert(tosa::LogicalNotOp)]
    fn pointwise_logical_not<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, o: &[Vec<ValueId>], _: tosa::LogicalNotOp<'a>) -> bool {
        Self::pointwise(cr, op, o, Pointwise::LogicalNot)
    }

    #[convert(tosa::LogicalOrOp)]
    fn pointwise_logical_or<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, o: &[Vec<ValueId>], _: tosa::LogicalOrOp<'a>) -> bool {
        Self::pointwise(cr, op, o, Pointwise::LogicalOr)
    }

    #[convert(tosa::LogicalXorOp)]
    fn pointwise_logical_xor<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, o: &[Vec<ValueId>], _: tosa::LogicalXorOp<'a>) -> bool {
        Self::pointwise(cr, op, o, Pointwise::LogicalXor)
    }

    #[convert(tosa::CastOp)]
    fn pointwise_cast<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, o: &[Vec<ValueId>], _: tosa::CastOp<'a>) -> bool {
        Self::pointwise(cr, op, o, Pointwise::Cast)
    }

    #[convert(tosa::LogicalLeftShiftOp)]
    fn pointwise_logical_left_shift<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, o: &[Vec<ValueId>], _: tosa::LogicalLeftShiftOp<'a>) -> bool {
        Self::pointwise(cr, op, o, Pointwise::LogicalLeftShift)
    }

    #[convert(tosa::LogicalRightShiftOp)]
    fn pointwise_logical_right_shift<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, o: &[Vec<ValueId>], _: tosa::LogicalRightShiftOp<'a>) -> bool {
        Self::pointwise(cr, op, o, Pointwise::LogicalRightShift)
    }

    #[convert(tosa::ArithmeticRightShiftOp)]
    fn pointwise_arithmetic_right_shift<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, o: &[Vec<ValueId>], _: tosa::ArithmeticRightShiftOp<'a>) -> bool {
        Self::pointwise(cr, op, o, Pointwise::ArithmeticRightShift)
    }

    #[convert(tosa::ClzOp)]
    fn pointwise_clz<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, o: &[Vec<ValueId>], _: tosa::ClzOp<'a>) -> bool {
        Self::pointwise(cr, op, o, Pointwise::Clz)
    }

    #[convert(tosa::SelectOp)]
    fn pointwise_select<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, o: &[Vec<ValueId>], _: tosa::SelectOp<'a>) -> bool {
        Self::pointwise(cr, op, o, Pointwise::Select)
    }

    #[convert(tosa::GreaterOp)]
    fn pointwise_greater<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, o: &[Vec<ValueId>], _: tosa::GreaterOp<'a>) -> bool {
        Self::pointwise(cr, op, o, Pointwise::Greater)
    }

    #[convert(tosa::GreaterEqualOp)]
    fn pointwise_greater_equal<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, o: &[Vec<ValueId>], _: tosa::GreaterEqualOp<'a>) -> bool {
        Self::pointwise(cr, op, o, Pointwise::GreaterEqual)
    }

    #[convert(tosa::EqualOp)]
    fn pointwise_equal<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, o: &[Vec<ValueId>], _: tosa::EqualOp<'a>) -> bool {
        Self::pointwise(cr, op, o, Pointwise::Equal)
    }

    #[convert(tosa::MaximumOp)]
    fn pointwise_maximum<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, o: &[Vec<ValueId>], _: tosa::MaximumOp<'a>) -> bool {
        Self::pointwise(cr, op, o, Pointwise::Maximum)
    }

    #[convert(tosa::MinimumOp)]
    fn pointwise_minimum<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, o: &[Vec<ValueId>], _: tosa::MinimumOp<'a>) -> bool {
        Self::pointwise(cr, op, o, Pointwise::Minimum)
    }

    #[convert(tosa::CeilOp)]
    fn pointwise_ceil<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, o: &[Vec<ValueId>], _: tosa::CeilOp<'a>) -> bool {
        Self::pointwise(cr, op, o, Pointwise::Ceil)
    }

    #[convert(tosa::FloorOp)]
    fn pointwise_floor<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, o: &[Vec<ValueId>], _: tosa::FloorOp<'a>) -> bool {
        Self::pointwise(cr, op, o, Pointwise::Floor)
    }

    #[convert(tosa::ClampOp)]
    fn pointwise_clamp<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, o: &[Vec<ValueId>], _: tosa::ClampOp<'a>) -> bool {
        Self::pointwise(cr, op, o, Pointwise::Clamp)
    }

    #[convert(tosa::SigmoidOp)]
    fn pointwise_sigmoid<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, o: &[Vec<ValueId>], _: tosa::SigmoidOp<'a>) -> bool {
        Self::pointwise(cr, op, o, Pointwise::Sigmoid)
    }

    /// An elementwise tosa op of `kind` as a `linalg.generic`
    fn pointwise(cr: &mut Cr<'_, '_, '_>, op: OpId, o: &[Vec<ValueId>], kind: Pointwise) -> bool {
        let b = &*cr.rw.body;
        let ranked = |v: &ValueId| b[*v].ty.shape().is_some();
        if !b[op].operands().iter().all(ranked) || !b[op].results.iter().all(ranked) {
            return false;
        }
        let operands: Vec<ValueId> = o.iter().map(|v| v[0]).collect();
        let take = match kind {
            Pointwise::Mul => {
                if b.constant_of(b[op].operands()[2]).is_some() { 2 } else { 3 }
            }
            Pointwise::Negate if Self::zp(cr, op, 1).is_some() || Self::zp(cr, op, 2).is_some() => 1,
            _ => operands.len(),
        };
        let ops = &operands[..take];
        let r = cr.rw.body[op].results[0];
        let Some(rt) = cr.type_converter().and_then(|tc| tc.convert(&cr.rw.body[r].ty)) else { return false };
        let mut pool = Pool::new();
        let rank = (Self::ty(cr, ops[0])).dims().unwrap_or_default().len();
        let mut target = Vec::new();
        let mut masters = Vec::new();
        for d in 0..rank {
            let (t, m) = Self::target_size(cr, &mut pool, ops, d);
            target.push(t);
            masters.push(m);
        }
        let mut bops = ops.to_vec();
        if ops.len() > 1 && ops.iter().any(|v| (Self::ty(cr, *v)).dims().unwrap_or_default().contains(&Dim::DYNAMIC)) {
            for v in bops.iter_mut() {
                for d in 0..rank {
                    *v = Self::broadcast_dim(cr, &mut pool, *v, d, target[d], masters[d]);
                }
            }
        }
        let re = elem(&rt);
        let out = cr.empty_mixed(&target, re.clone());
        let out_ty = Self::ty(cr, out);
        let rdims = rt.dims().unwrap_or_default();
        let mut maps: Vec<AffineMap> = bops
            .iter()
            .map(|v| {
                let s = (Self::ty(cr, *v)).dims().unwrap_or_default();
                AffineMap { dims: rank as u32, syms: 0, results: s.iter().enumerate().map(|(i, d)| if *d == 1 && rdims[i] != 1 { AffineExpr::Const(0) } else { AffineExpr::Dim(i as u32) }).collect() }
            })
            .collect();
        maps.push(AffineMap::identity(rank as u32));
        let n = cr.rw.body[op].operands().len();
        let mut failed = false;
        let g = cr.generic(core::slice::from_ref(&out_ty), &bops, &[out], &maps, &vec![true; rank], &mut |cr, a| {
            let args = &a[..n.min(a.len())];
            match Self::elementwise_body(cr, op, kind, args, &re) {
                Some(v) => vec![v],
                None => {
                    failed = true;
                    Vec::new()
                }
            }
        });
        if failed {
            return false;
        }
        let gr = cr.rw.body[g].results[0];
        let cast = cr.rw.emit_or_fold(tensor::CastOp { source: gr, source_ty: cr.rw.body[gr].ty.clone(), dest: rt.clone(), ..Default::default() })[0];
        cr.replace_values(op, &[cast]);
        true
    }

    fn reduce_init<'a>(kind: Reduce, et: &Type<'a>) -> Option<Attribute<'a>> {
        let f = matches!(et, Type::Float(_));
        let w = width(et);
        Some(match (kind, f) {
            (Reduce::Sum, true) => float(0.0, et),
            (Reduce::Sum, false) => Attribute::integer(0, et.clone()),
            (Reduce::Product, true) => float(1.0, et),
            (Reduce::Product, false) => Attribute::integer(1, et.clone()),
            (Reduce::Min, true) => ap(ApFloat::largest(if let Type::Float(k) = et { *k } else { FloatKind::F32 }, false), et),
            (Reduce::Min, false) => Attribute::integer(smax(w), et.clone()),
            (Reduce::Max | Reduce::ArgMax, true) => ap(ApFloat::largest(if let Type::Float(k) = et { *k } else { FloatKind::F32 }, true), et),
            (Reduce::Max | Reduce::ArgMax, false) => Attribute::integer(smin(w), et.clone()),
            (Reduce::All, false) if w == 1 => Attribute::integer(1, et.clone()),
            (Reduce::Any, false) if w == 1 => Attribute::integer(0, et.clone()),
            _ => return None,
        })
    }

    fn reduce_body(cr: &mut Cr<'_, '_, '_>, kind: Reduce, a: ValueId, b: ValueId, et: &Type<'_>) -> Option<ValueId> {
        let f = matches!(et, Type::Float(_));
        let ty = cr.ty(a);
        Some(match (kind, f) {
            (Reduce::Sum, true) => cr.emit(arith::AddF { lhs: a, rhs: b, result: ty, ..Default::default() }),
            (Reduce::Sum, false) => cr.emit(arith::AddI { lhs: a, rhs: b, result: ty, ..Default::default() }),
            (Reduce::Product, true) => cr.emit(arith::MulF { lhs: a, rhs: b, result: ty, ..Default::default() }),
            (Reduce::Product, false) => cr.emit(arith::MulI { lhs: a, rhs: b, result: ty, ..Default::default() }),
            (Reduce::Min, true) => cr.emit(arith::MinimumF { lhs: a, rhs: b, result: ty, ..Default::default() }),
            (Reduce::Min, false) => cr.emit(arith::MinSI { lhs: a, rhs: b, result: ty, ..Default::default() }),
            (Reduce::Max, true) => cr.emit(arith::MaximumF { lhs: a, rhs: b, result: ty, ..Default::default() }),
            (Reduce::Max, false) => cr.emit(arith::MaxSI { lhs: a, rhs: b, result: ty, ..Default::default() }),
            (Reduce::All, false) if width(et) == 1 => cr.emit(arith::AndI { lhs: a, rhs: b, result: ty, ..Default::default() }),
            (Reduce::Any, false) if width(et) == 1 => cr.emit(arith::OrI { lhs: a, rhs: b, result: ty, ..Default::default() }),
            _ => return None,
        })
    }

    #[convert(tosa::ReduceAllOp, untyped)]
    fn reduce_all<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, o: &[Vec<ValueId>], _: tosa::ReduceAllOp<'a>) -> bool {
        Self::reduce(cr, op, o, Reduce::All)
    }

    #[convert(tosa::ReduceAnyOp, untyped)]
    fn reduce_any<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, o: &[Vec<ValueId>], _: tosa::ReduceAnyOp<'a>) -> bool {
        Self::reduce(cr, op, o, Reduce::Any)
    }

    #[convert(tosa::ReduceMinOp, untyped)]
    fn reduce_min<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, o: &[Vec<ValueId>], _: tosa::ReduceMinOp<'a>) -> bool {
        Self::reduce(cr, op, o, Reduce::Min)
    }

    #[convert(tosa::ReduceMaxOp, untyped)]
    fn reduce_max<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, o: &[Vec<ValueId>], _: tosa::ReduceMaxOp<'a>) -> bool {
        Self::reduce(cr, op, o, Reduce::Max)
    }

    #[convert(tosa::ReduceSumOp, untyped)]
    fn reduce_sum<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, o: &[Vec<ValueId>], _: tosa::ReduceSumOp<'a>) -> bool {
        Self::reduce(cr, op, o, Reduce::Sum)
    }

    #[convert(tosa::ReduceProductOp, untyped)]
    fn reduce_product<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, o: &[Vec<ValueId>], _: tosa::ReduceProductOp<'a>) -> bool {
        Self::reduce(cr, op, o, Reduce::Product)
    }

    /// A tosa reduction of `kind` as a `linalg.reduce`
    fn reduce(cr: &mut Cr<'_, '_, '_>, op: OpId, _: &[Vec<ValueId>], kind: Reduce) -> bool {
        let b = &*cr.rw.body;
        let input = b[op].operands()[0];
        let (it, rt) = (Self::ty(cr, input), Self::ty(cr, cr.rw.body[op].results[0]));
        if it.shape().is_none() || rt.shape().is_none() {
            return false;
        }
        let axis = match cr.rw.body[op].get("axis") {
            Some(Attribute::Int { lit, .. }) => lit.parse::<usize>().unwrap_or(0),
            _ => 0,
        };
        let et = elem(&rt);
        let widen = kind == Reduce::Sum && matches!(et, Type::Float(FloatKind::BF16));
        let acc = if widen { Type::Float(FloatKind::F32) } else { et.clone() };
        let idims = it.dims().unwrap_or_default();
        let mut shape = Vec::new();
        let mut dyn_dims = Vec::new();
        for (i, d) in idims.iter().enumerate() {
            if i != axis {
                shape.push(*d);
                if *d == Dim::DYNAMIC {
                    dyn_dims.push(cr.tdim(input, i as i64));
                }
            }
        }
        let empty = cr.empty(&shape, acc.clone(), &dyn_dims);
        let Some(init) = Self::reduce_init(kind, &acc) else { return false };
        let fv = cr.constant(init, acc.clone());
        let et_ty = Self::ty(cr, empty);
        let fill = cr.fill(fv, empty, et_ty.clone());
        let filled = cr.rw.body[fill].results[0];
        let mut inputs = vec![input];
        let mut outputs = vec![filled];
        let nan_ignore = matches!(kind, Reduce::Min | Reduce::Max) && matches!(et, Type::Float(_)) && Self::nan_ignore(cr, op);
        if nan_ignore {
            let t = cr.constant(Attribute::Bool(true), Type::int(1));
            let eb = cr.empty(&shape, Type::int(1), &dyn_dims);
            let ebt = Self::ty(cr, eb);
            let f = cr.fill(t, eb, ebt.clone());
            inputs.push(input);
            outputs.push(cr.rw.body[f].results[0]);
        }
        let out_types: Vec<Type> = outputs.iter().map(|v| Self::ty(cr, *v)).collect();
        let mut failed = false;
        let region = cr.rw.new_region();
        let mut operands = inputs.clone();
        operands.extend(&outputs);
        let operand_types = cr.rw.body.types(&operands);
        let reduce = linalg_hand::Reduce { operands, dimensions: Attribute::dense_i64(&[axis as i64]), combiner: region, operands_ty: operand_types, result: out_types, ..Default::default() };
        let red = cr.structured(alloc::boxed::Box::new(reduce), RegionLocs::Operands, &mut |cr, a| {
            let mut x = a[0];
            let y = if nan_ignore { a[2] } else { a[1] };
            if Self::ty(cr, x) != acc {
                x = cr.emit(arith::ExtF { input: x, in_ty: cr.ty(x), out: acc.clone(), ..Default::default() });
            }
            let Some(r) = Self::reduce_body(cr, kind, x, y, &acc) else {
                failed = true;
                return Vec::new();
            };
            if nan_ignore {
                let nan = cmpf(cr, UNO, a[0], a[0]);
                let s = cr.emit(arith::Select { condition: nan, true_value: a[2], false_value: r, condition_ty: cr.ty(nan), result: acc.clone(), ..Default::default() });
                let flag = cr.emit(arith::AndI { lhs: a[3], rhs: nan, result: cr.ty(a[3]), ..Default::default() });
                vec![s, flag]
            } else {
                vec![r]
            }
        });
        if failed {
            return false;
        }
        let mut res = cr.rw.body[red].results[0];
        if nan_ignore {
            let Type::Float(k) = acc else { return false };
            let nv = cr.constant(ap(ApFloat::nan(k), &acc), acc.clone());
            let en = cr.empty(&shape, acc.clone(), &dyn_dims);
            let ent = Self::ty(cr, en);
            let nf = cr.fill(nv, en, ent.clone());
            let nft = cr.rw.body[nf].results[0];
            let fe = cr.empty(&shape, acc.clone(), &dyn_dims);
            let fet = Self::ty(cr, fe);
            let flag = cr.rw.body[red].results[1];
            let region = cr.rw.new_region();
            let inputs = vec![flag, nft, res];
            let it = cr.rw.body.types(&inputs);
            let select = linalg_hand::Select::new(inputs, vec![fe], region, it, vec![fet.clone()], vec![fet]);
            let sel = cr.structured(alloc::boxed::Box::new(select), RegionLocs::Unknown, &mut |cr, a| {
                let ty = Self::ty(cr, a[1]);
                vec![{ let o_: &[ValueId] = &a[..3]; cr.emit(arith::Select { condition: o_[0], true_value: o_[1], false_value: o_[2], condition_ty: cr.ty(o_[0]), result: ty, ..Default::default() }) }]
            });
            res = cr.rw.body[sel].results[0];
        }
        if widen {
            let re = cr.empty(&shape, et.clone(), &dyn_dims);
            let ret = Self::ty(cr, re);
            let r = shape.len() as u32;
            let id = AffineMap::identity(r);
            let g = cr.generic(core::slice::from_ref(&ret), &[res], &[re], &[id.clone(), id], &vec![true; r as usize], &mut |cr, a| vec![cr.emit(arith::TruncF { input: a[0], in_ty: cr.ty(a[0]), out: et.clone(), ..Default::default() })]);
            res = cr.rw.body[g].results[0];
        }
        let n = (Self::ty(cr, res)).dims().unwrap_or_default().len();
        let mut reassoc: Vec<Vec<i64>> = (0..n).map(|i| vec![if i > axis { i as i64 + 1 } else { i as i64 }]).collect();
        if n != 0 {
            let e = if axis < n { axis } else { n - 1 };
            reassoc[e].push(e as i64 + 1);
        }
        let v = TosaToTensor::expand(cr, rt, res, &reassoc, false);
        cr.replace_values(op, &[v]);
        true
    }

    fn axis(cr: &Cr<'_, '_, '_>, op: OpId) -> usize {
        Self::attr_int(cr, op, "axis").map_or(0, |a| a as usize)
    }

    fn dims_map(n: usize, dims: &[usize]) -> AffineMap {
        AffineMap { dims: n as u32, syms: 0, results: dims.iter().map(|d| AffineExpr::Dim(*d as u32)).collect() }
    }

    fn dyn_dims(cr: &mut Cr<'_, '_, '_>, v: ValueId, keep: impl Fn(usize, i64) -> bool) -> Vec<ValueId> {
        let dims = (Self::ty(cr, v)).dims().unwrap_or_default();
        dims.iter().enumerate().filter(|(i, d)| keep(*i, **d)).map(|(i, _)| cr.tdim(v, i as i64)).collect()
    }

    #[convert(tosa::ReverseOp, untyped)]
    fn reverse<'a>(cr: &mut Cr<'_, '_, '_>, op: OpId, _: &[Vec<ValueId>], _: tosa::ReverseOp<'a>) -> bool {
        let input = cr.rw.body[op].operands()[0];
        let rt = Self::ty(cr, cr.rw.body[op].results[0]);
        let it = Self::ty(cr, input);
        let axis = Self::axis(cr, op);
        let dyn_dims = Self::dyn_dims(cr, input, |_, d| d == Dim::DYNAMIC);
        let size = cr.tdim(input, axis as i64);
        let empty = { let o_: &[ValueId] = &dyn_dims; cr.emit(tensor::EmptyOp { dynamic_sizes: o_[0..].to_vec(), dynamic_sizes_ty: Type::Index, result: it.clone(), ..Default::default() }) };
        let rank = rt.dims().unwrap_or_default().len();
        let g = cr.generic(core::slice::from_ref(&rt), &[], &[empty], &[AffineMap::identity(rank as u32)], &vec![true; rank], &mut |cr, _| {
            let mut idx = Vec::new();
            for i in 0..rank {
                let mut v = cr.index(i as i64);
                if i == axis {
                    let one = cr.cidx(1);
                    let m = cr.emit(arith::SubI { lhs: size, rhs: one, result: cr.ty(size), ..Default::default() });
                    v = cr.emit(arith::SubI { lhs: m, rhs: v, result: cr.ty(m), ..Default::default() });
                }
                idx.push(v);
            }
            let mut ops = vec![input];
            ops.extend(idx);
            vec![{ let o_: &[ValueId] = &ops; cr.emit(tensor::ExtractOp { tensor: o_[0], indices: o_[1..].to_vec(), tensor_ty: cr.ty(o_[0]), indices_ty: Type::Index, result: elem(&it), ..Default::default() }) }]
        });
        let r = cr.rw.body[g].results[0];
        cr.replace_values(op, &[r]);
        true
    }

    fn shape_type<'a>(n: usize) -> Type<'a> {
        Type::Extended(alloc::boxed::Box::new(mlirformat::Extended { name: "tosa.shape".into(), body: Some(alloc::format!("<{n}>").into()), params: Vec::new() }))
    }

    #[convert(tosa::TileOp, untyped)]
    fn tile<'a>(cr: &mut Cr<'_, '_, '_>, op: OpId, _: &[Vec<ValueId>], _: tosa::TileOp<'a>) -> bool {
        let (input, mv) = (cr.rw.body[op].operands()[0], cr.rw.body[op].operands()[1]);
        let Some(multiples) = TosaToTensor::const_shape(cr, mv) else { return false };
        let it = Self::ty(cr, input);
        let rt = Self::ty(cr, cr.rw.body[op].results[0]);
        let shape = it.dims().unwrap_or_default();
        let rank = shape.len();
        let mut gshape = Vec::new();
        for i in 0..rank {
            gshape.push(if multiples[i] == -1 { Dim::DYNAMIC } else { multiples[i] });
            gshape.push(shape[i]);
        }
        let dyn_dims = Self::dyn_dims(cr, input, |i, d| d == Dim::DYNAMIC || multiples[i] == -1);
        let empty = cr.empty(&gshape, elem(&it), &dyn_dims);
        let read = Self::dims_map(rank * 2, &(0..rank).map(|i| i * 2 + 1).collect::<Vec<_>>());
        let gt = Type::tensor(&gshape, elem(&it));
        let g = cr.generic(core::slice::from_ref(&gt), &[input], &[empty], &[read, AffineMap::identity(gshape.len() as u32)], &vec![true; gshape.len()], &mut |_, a| vec![a[0]]);
        let gr = cr.rw.body[g].results[0];
        let rdims: Vec<i64> = rt.dims().unwrap_or_default().iter().map(|d| if *d == Dim::DYNAMIC { -1 } else { *d }).collect();
        let values = rdims.iter().map(|x| Scalar::Int(mlirformat::ApInt::new(64, i128::from(*x)))).collect();
        let attr = Const { ty: Type::tensor(&[rdims.len() as i64], Type::Index), values, elements: true };
        let sv = cr.emit(tosa::ConstShapeOp { values: attr.into(), output: Self::shape_type(rdims.len()), ..Default::default() });
        cr.replace_by(op, tosa::ReshapeOp { input1: gr, shape: sv, input1_ty: cr.ty(gr), shape_ty: cr.ty(sv), output: rt, ..Default::default() });
        true
    }

    #[convert(tosa::ArgMaxOp, untyped)]
    fn argmax<'a>(cr: &mut Cr<'_, '_, '_>, op: OpId, _: &[Vec<ValueId>], _: tosa::ArgMaxOp<'a>) -> bool {
        let input = cr.rw.body[op].operands()[0];
        let it = Self::ty(cr, input);
        let rt = Self::ty(cr, cr.rw.body[op].results[0]);
        let (ie, oe) = (elem(&it), elem(&rt));
        let axis = Self::axis(cr, op);
        if !matches!(oe, Type::Integer { .. }) || !matches!(ie, Type::Float(_) | Type::Integer { .. }) {
            return false;
        }
        let Some(init) = Self::reduce_init(Reduce::ArgMax, &ie) else { return false };
        let rshape = rt.dims().unwrap_or_default();
        let max_ty = Type::tensor(&rshape, ie.clone());
        let dyn_dims = Self::dyn_dims(cr, input, |i, d| d == Dim::DYNAMIC && i != axis);
        let ei = cr.empty(&rshape, oe.clone(), &dyn_dims);
        let zero = cr.constant(Attribute::integer(0, oe.clone()), oe.clone());
        let fi = cr.fill(zero, ei, rt.clone());
        let fi = cr.rw.body[fi].results[0];
        let em = cr.empty(&rshape, ie.clone(), &dyn_dims);
        let mv = cr.constant(init, ie.clone());
        let fm = cr.fill(mv, em, max_ty.clone());
        let fm = cr.rw.body[fm].results[0];
        let rank = it.dims().unwrap_or_default().len();
        let dst: Vec<usize> = (0..rank).filter(|i| *i != axis).collect();
        let maps = [Self::dims_map(rank, &(0..rank).collect::<Vec<_>>()), Self::dims_map(rank, &dst), Self::dims_map(rank, &dst)];
        let iters: Vec<bool> = (0..rank).map(|i| i != axis).collect();
        let nan_ignore = Self::nan_ignore(cr, op);
        let g = cr.generic(&[rt, max_ty], &[input], &[fi, fm], &maps, &iters, &mut |cr, a| {
            let (new_v, old_i, old_v) = (a[0], a[1], a[2]);
            let ix = cr.index(axis as i64);
            let new_i = cr.emit(arith::IndexCast { input: ix, in_ty: cr.ty(ix), out: oe.clone(), ..Default::default() });
            let pred = if matches!(ie, Type::Float(_)) {
                if nan_ignore {
                    cmpf(cr, 2, new_v, old_v)
                } else {
                    let gt = cmpf(cr, 9, new_v, old_v);
                    let ord = cmpf(cr, 7, old_v, old_v);
                    cr.emit(arith::AndI { lhs: gt, rhs: ord, result: Type::int(1), ..Default::default() })
                }
            } else {
                cmpi(cr, 4, new_v, old_v)
            };
            let rm = cr.emit(arith::Select { condition: pred, true_value: new_v, false_value: old_v, condition_ty: cr.ty(pred), result: ie.clone(), ..Default::default() });
            let ri = cr.emit(arith::Select { condition: pred, true_value: new_i, false_value: old_i, condition_ty: cr.ty(pred), result: oe.clone(), ..Default::default() });
            vec![ri, rm]
        });
        let r = cr.rw.body[g].results[0];
        cr.replace_values(op, &[r]);
        true
    }

    #[convert(tosa::GatherOp)]
    fn gather<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, o: &[Vec<ValueId>], _: tosa::GatherOp<'a>) -> bool {
        let (values, indices) = (o[0][0], o[1][0]);
        let rt = Self::ty(cr, cr.rw.body[op].results[0]);
        if Self::ty(cr, cr.rw.body[op].operands()[0]).shape().is_none() || rt.shape().is_none() {
            return false;
        }
        let mut dyn_dims = Vec::new();
        for (v, d) in [(values, 0), (indices, 1), (values, 2)] {
            if let Ofr::V(x) = cr.mixed_size(v, d) {
                dyn_dims.push(x);
            }
        }
        let empty = cr.empty(&rt.dims().unwrap_or_default(), elem(&rt), &dyn_dims);
        let rank = rt.dims().unwrap_or_default().len();
        let maps = [Self::dims_map(rank, &[0, 1]), AffineMap::identity(rank as u32)];
        let g = cr.generic(core::slice::from_ref(&rt), &[indices], &[empty], &maps, &vec![true; rank], &mut |cr, a| {
            let i0 = cr.index(0);
            let i1 = cr.emit(arith::IndexCast { input: a[0], in_ty: cr.ty(a[0]), out: Type::Index, ..Default::default() });
            let i2 = cr.index(2);
            vec![cr.emit(tensor::ExtractOp { tensor: values, indices: alloc::vec![i0, i1, i2], tensor_ty: cr.ty(values), indices_ty: Type::Index, result: elem(&rt), ..Default::default() })]
        });
        let r = cr.rw.body[g].results[0];
        cr.replace_values(op, &[r]);
        true
    }

    #[convert(tosa::TableOp, untyped)]
    fn table<'a>(cr: &mut Cr<'_, '_, '_>, op: OpId, _: &[Vec<ValueId>], _: tosa::TableOp<'a>) -> bool {
        let (input, table) = (cr.rw.body[op].operands()[0], cr.rw.body[op].operands()[1]);
        let it = Self::ty(cr, input);
        let rt = Self::ty(cr, cr.rw.body[op].results[0]);
        let (ie, te, re) = (elem(&it), elem(&Self::ty(cr, table)), elem(&rt));
        let i8 = ie == Type::int(8) && te == Type::int(8) && re == Type::int(8);
        let i16 = ie == Type::int(16) && te == Type::int(16) && re == Type::int(32);
        if !i8 && !i16 {
            return false;
        }
        let rank = rt.dims().unwrap_or_default().len();
        let dyn_dims = Self::dyn_dims(cr, input, |i, d| i < rank && d == Dim::DYNAMIC);
        let empty = cr.empty(&rt.dims().unwrap_or_default(), re.clone(), &dyn_dims);
        let id = AffineMap::identity(rank as u32);
        let g = cr.generic(core::slice::from_ref(&rt), &[input], &[empty], &[id.clone(), id], &vec![true; rank], &mut |cr, a| {
            let i32t = Type::int(32);
            if i8 {
                let ix = cr.emit(arith::IndexCast { input: a[0], in_ty: cr.ty(a[0]), out: Type::Index, ..Default::default() });
                let off = cr.cidx(128);
                let ix = cr.emit(arith::AddI { lhs: ix, rhs: off, result: cr.ty(ix), ..Default::default() });
                return vec![cr.emit(tensor::ExtractOp { tensor: table, indices: alloc::vec![ix], tensor_ty: cr.ty(table), indices_ty: Type::Index, result: te.clone(), ..Default::default() })];
            }
            let ext = cr.emit(arith::ExtSI { input: a[0], in_ty: cr.ty(a[0]), out: i32t.clone(), ..Default::default() });
            let c = |cr: &mut Cr<'_, '_, '_>, v: i128| cr.constant(Attribute::integer(v, (Type::int(32)).clone()), Type::int(32));
            let off = c(cr, 32768);
            let seven = c(cr, 7);
            let one = c(cr, 1);
            let mask = c(cr, 127);
            let add = cr.emit(arith::AddI { lhs: ext, rhs: off, result: cr.ty(ext), ..Default::default() });
            let ix = cr.emit(arith::ShRUI { lhs: add, rhs: seven, result: cr.ty(add), ..Default::default() });
            let frac = cr.emit(arith::AndI { lhs: add, rhs: mask, result: cr.ty(add), ..Default::default() });
            let ix1 = cr.emit(arith::AddI { lhs: ix, rhs: one, result: cr.ty(ix), ..Default::default() });
            let ix = cr.emit(arith::IndexCast { input: ix, in_ty: cr.ty(ix), out: Type::Index, ..Default::default() });
            let ix1 = cr.emit(arith::IndexCast { input: ix1, in_ty: cr.ty(ix1), out: Type::Index, ..Default::default() });
            let base = cr.emit(tensor::ExtractOp { tensor: table, indices: alloc::vec![ix], tensor_ty: cr.ty(table), indices_ty: Type::Index, result: te.clone(), ..Default::default() });
            let next = cr.emit(tensor::ExtractOp { tensor: table, indices: alloc::vec![ix1], tensor_ty: cr.ty(table), indices_ty: Type::Index, result: te.clone(), ..Default::default() });
            let base = cr.emit(arith::ExtSI { input: base, in_ty: cr.ty(base), out: i32t.clone(), ..Default::default() });
            let next = cr.emit(arith::ExtSI { input: next, in_ty: cr.ty(next), out: i32t.clone(), ..Default::default() });
            let bs = cr.emit(arith::ShLI { lhs: base, rhs: seven, result: cr.ty(base), ..Default::default() });
            let diff = cr.emit(arith::SubI { lhs: next, rhs: base, result: cr.ty(next), ..Default::default() });
            let ds = cr.emit(arith::MulI { lhs: diff, rhs: frac, result: cr.ty(diff), ..Default::default() });
            vec![cr.emit(arith::AddI { lhs: bs, rhs: ds, result: cr.ty(bs), ..Default::default() })]
        });
        let r = cr.rw.body[g].results[0];
        cr.replace_values(op, &[r]);
        true
    }

    #[convert(tosa::RescaleOp, untyped)]
    fn rescale<'a>(cr: &mut Cr<'_, '_, '_>, op: OpId, _: &[Vec<ValueId>], _: tosa::RescaleOp<'a>) -> bool {
        let b = &*cr.rw.body;
        let mode = match b[op].get("rounding_mode") {
            Some(Attribute::Extended { ext, .. }) => alloc::string::String::from(ext.body.as_deref().unwrap_or("")),
            _ => return false,
        };
        let flag = |n: &str| b[op].has_flag(n);
        let (scale32, in_unsigned, out_unsigned) = (flag("scale32"), flag("input_unsigned"), flag("output_unsigned"));
        if mode.contains("INEXACT_ROUND") || (mode.contains("DOUBLE_ROUND") && !scale32) {
            return false;
        }
        let ops = b[op].operands();
        let input = ops[0];
        let it = b[input].ty.clone();
        let ot = b[b[op].results[0]].ty.clone();
        if !matches!(elem(&it), Type::Integer { .. }) {
            return false;
        }
        let rank = it.dims().unwrap_or_default().len();
        let dyn_dims: Vec<ValueId> = ot.dims().unwrap_or_default().iter().enumerate().filter(|(_, d)| **d == Dim::DYNAMIC).map(|(i, _)| i).collect::<Vec<_>>().into_iter().map(|i| cr.tdim(input, i as i64)).collect();
        let ints = |cr: &Cr<'_, '_, '_>, v: ValueId| -> Option<Vec<i32>> {
            let c = Const::try_from(&cr.rw.body.constant_of(v)?).ok()?;
            let n = c.ty.element_count()?;
            (0..n).map(|i| c.at(i).int().map(|x| x.signed() as i32)).collect()
        };
        let (mc, sc) = (ints(cr, ops[1]), ints(cr, ops[2]));
        let (m_const, s_const) = (mc.is_some(), sc.is_some());
        let (mut mvals, mut svals) = (Vec::new(), Vec::new());
        let double = if let (Some(m), Some(s)) = (mc, sc) {
            mvals = m;
            svals = s;
            for i in 0..mvals.len() {
                if svals[i] > 63 {
                    svals[i] = 0;
                    mvals[i] = 0;
                }
            }
            mode.contains("DOUBLE_ROUND") && svals.iter().any(|v| *v > 31)
        } else {
            mode.contains("DOUBLE_ROUND")
        };
        let mut inputs = vec![input];
        let mut maps = vec![AffineMap::identity(rank as u32)];
        let last = Self::dims_map(rank, &[rank - 1]);
        let bcast = AffineMap { dims: rank as u32, syms: 0, results: Vec::new() };
        let collapse = |cr: &mut Cr<'_, '_, '_>, v: ValueId| {
            let t = Type::tensor(&[], elem(&Self::ty(cr, v)));
            cr.collapse(v, &[], t)
        };
        let setup = |cr: &mut Cr<'_, '_, '_>, inputs: &mut Vec<ValueId>, maps: &mut Vec<AffineMap>, vals: &[i32], constant: bool, operand: ValueId, shift: bool| -> (Option<ValueId>, usize) {
            let et = Type::int(if shift { 8 } else { 32 });
            let mut c = None;
            if constant {
                if vals.len() == 1 {
                    let v = if shift { i128::from(vals[0] as i8) } else { i128::from(vals[0]) };
                    c = Some(cr.constant(Attribute::integer(v, et.clone()), et));
                } else {
                    let ty = Type::tensor(&[vals.len() as i64], et.clone());
                    let w = if shift { 8 } else { 32 };
                    let values = vals.iter().map(|x| Scalar::Int(mlirformat::ApInt::new(w, if shift { i128::from(*x as i8) } else { i128::from(*x) }))).collect();
                    let attr: Attribute = Const { ty: ty.clone(), values, elements: true }.into();
                    inputs.push(cr.constant(attr, ty));
                    maps.push(last.clone());
                }
            } else {
                let d = (Self::ty(cr, operand)).dims().unwrap_or_default();
                if d.first() == Some(&1) && !d.contains(&Dim::DYNAMIC) {
                    inputs.push(collapse(cr, operand));
                    maps.push(bcast.clone());
                } else {
                    inputs.push(operand);
                    maps.push(last.clone());
                }
            }
            (c, maps.len() - 1)
        };
        let (mconst, marg) = setup(cr, &mut inputs, &mut maps, &mvals, m_const, ops[1], false);
        let (sconst, sarg) = setup(cr, &mut inputs, &mut maps, &svals, s_const, ops[2], true);
        let zp = |cr: &Cr<'_, '_, '_>, i: usize, unsigned: bool| -> Option<i64> {
            let c = Const::try_from(&cr.rw.body.constant_of(ops[i])?).ok()?;
            Some(match c.at(0) {
                Scalar::Float(f) => if f.is_zero() { 0 } else { -1 },
                Scalar::Int(x) => if unsigned { x.unsigned() as i64 } else { x.signed() as i64 },
                Scalar::Complex(..) | Scalar::ComplexFloat(..) | Scalar::Wide(_) => return None,
            })
        };
        let (izp, ozp) = (zp(cr, 3, in_unsigned), zp(cr, 4, out_unsigned));
        let mut iarg = 0;
        if izp.is_none() {
            inputs.push(collapse(cr, ops[3]));
            maps.push(bcast.clone());
            iarg = maps.len() - 1;
        }
        let mut oarg = 0;
        if ozp.is_none() {
            inputs.push(collapse(cr, ops[4]));
            maps.push(bcast.clone());
            oarg = maps.len() - 1;
        }
        maps.push(AffineMap::identity(rank as u32));
        let empty = cr.empty(&ot.dims().unwrap_or_default(), elem(&ot), &dyn_dims);
        let ext_zp = |cr: &mut Cr<'_, '_, '_>, vt: &Type<'_>, zp: Option<i64>, a: &[ValueId], arg: usize, out: bool| -> ValueId {
            let bw = width(vt);
            let aw = if out { 32 } else { bw.max(32) };
            let et = Type::int(aw);
            let Some(z) = zp else {
                let mut r = a[arg];
                let zt = Self::ty(cr, r);
                if width(&zt) < aw {
                    let unsigned = matches!(zt, Type::Integer { signedness: Signedness::Unsigned, .. });
                    if unsigned {
                        r = cr.emit(builtin::UnrealizedConversionCast { inputs: alloc::vec![r], input_types: alloc::vec![cr.ty(r)], outputs: alloc::vec![Type::int(width(&zt))], ..Default::default() });
                        return cr.emit(arith::ExtUI { input: r, in_ty: cr.ty(r), out: et, ..Default::default() });
                    }
                    return cr.emit(arith::ExtSI { input: r, in_ty: cr.ty(r), out: et, ..Default::default() });
                }
                return r;
            };
            cr.constant(Attribute::integer(i128::from(z), et.clone()), et)
        };
        let rmode = Attribute::dialect("tosa.rounding_mode", if double { "<DOUBLE_ROUND>" } else { "<SINGLE_ROUND>" });
        let g = cr.generic(core::slice::from_ref(&ot), &inputs, &[empty], &maps, &vec![true; rank], &mut |cr, a| {
            let mut v = a[0];
            let vt = Self::ty(cr, v);
            let izv = ext_zp(cr, &vt, izp, a, iarg, false);
            let ozv = ext_zp(cr, &vt, ozp, a, oarg, true);
            let out_t = Self::ty(cr, *a.last().expect("an output"));
            let ow = width(&out_t);
            let m = mconst.unwrap_or(a[marg]);
            let s = sconst.unwrap_or(a[sarg]);
            let i32t = Type::int(32);
            if matches!(vt, Type::Integer { signedness: Signedness::Unsigned, .. }) {
                v = cr.emit(builtin::UnrealizedConversionCast { inputs: alloc::vec![v], input_types: alloc::vec![cr.ty(v)], outputs: alloc::vec![Type::int(width(&vt))], ..Default::default() });
            }
            if width(&vt) < 32 {
                v = if in_unsigned { cr.emit(arith::ExtUI { input: v, in_ty: cr.ty(v), out: i32t.clone(), ..Default::default() }) } else { cr.emit(arith::ExtSI { input: v, in_ty: cr.ty(v), out: i32t.clone(), ..Default::default() }) };
            }
            v = cr.emit(arith::SubI { lhs: v, rhs: izv, result: cr.ty(v), ..Default::default() });
            let (vt, mt, st) = (cr.ty(v), cr.ty(m), cr.ty(s));
            v = cr.emit(tosa::ApplyScaleOp { value: v, multiplier: m, shift: s, rounding_mode: rmode.clone(), value_ty: vt, multiplier_ty: mt, shift_ty: st, output: i32t.clone(), ..Default::default() });
            v = cr.emit(arith::AddI { lhs: v, rhs: ozv, result: cr.ty(v), ..Default::default() });
            let (lo, hi) = if out_unsigned { (0, (1i128 << ow) - 1) } else { (smin(ow), smax(ow)) };
            let (lo, hi) = (i128::from(lo as i32), i128::from(hi as i32));
            let mn = cr.constant(Attribute::integer(lo, i32t.clone()), i32t.clone());
            let mx = cr.constant(Attribute::integer(hi, i32t.clone()), i32t.clone());
            v = Self::clamp_int(cr, v, mn, mx, false);
            if ow < 32 {
                v = cr.emit(arith::TruncI { input: v, in_ty: cr.ty(v), out: Type::int(ow), ..Default::default() });
            }
            if matches!(out_t, Type::Integer { signedness: Signedness::Unsigned, .. }) {
                v = cr.emit(builtin::UnrealizedConversionCast { inputs: alloc::vec![v], input_types: alloc::vec![cr.ty(v)], outputs: alloc::vec![out_t.clone()], ..Default::default() });
            }
            vec![v]
        });
        let r = cr.rw.body[g].results[0];
        cr.replace_values(op, &[r]);
        true
    }

    fn index_to_float<'a>(cr: &mut Cr<'_, 'a, '_>, ty: &Type<'a>, v: ValueId) -> ValueId {
        let it = Type::int(if width(ty) > 32 { 64 } else { 32 });
        let i = cr.emit(arith::IndexCastUI { input: v, in_ty: cr.ty(v), out: it, ..Default::default() });
        cr.emit(arith::UIToFP { input: i, in_ty: cr.ty(i), out: ty.clone(), ..Default::default() })
    }

    fn zero_tensor<'a>(cr: &mut Cr<'_, 'a, '_>, ty: &Type<'a>, dynamic: &[ValueId]) -> ValueId {
        let e = { let o_: &[ValueId] = dynamic; cr.emit(tensor::EmptyOp { dynamic_sizes: o_[0..].to_vec(), dynamic_sizes_ty: Type::Index, result: ty.clone(), ..Default::default() }) };
        let et = elem(ty);
        let z = cr.constant(float(0.0, &et), et);
        let f = cr.fill(z, e, ty.clone());
        cr.rw.body[f].results[0]
    }

    #[convert(tosa::RFFT2dOp, untyped)]
    fn rfft2d<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, _: &[Vec<ValueId>], _: tosa::RFFT2dOp<'a>) -> bool {
        Self::fft(cr, op, true, false)
    }

    #[convert(tosa::FFT2dOp, untyped)]
    fn fft2d<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, _: &[Vec<ValueId>], f: tosa::FFT2dOp<'a>) -> bool {
        Self::fft(cr, op, false, f.inverse != Attribute::Bool(false))
    }

    /// A (`real`-input, `inverse`) 2-D FFT as `linalg.generic`s
    fn fft(cr: &mut Cr<'_, '_, '_>, op: OpId, real: bool, inverse: bool) -> bool {
        let b = &*cr.rw.body;
        let ranked = |v: &ValueId| b[*v].ty.shape().is_some();
        if !b[op].operands().iter().all(ranked) || !b[op].results.iter().all(ranked) {
            return false;
        }
        let inputs = b[op].operands();
        let results: Vec<Type> = b[op].results.iter().map(|r| b[*r].ty.clone()).collect();
        let input = inputs[0];
        let et = elem(&Self::ty(cr, input));
        if !matches!(et, Type::Float(_)) {
            return false;
        }
        let mut dims = cr.mixed_sizes(input);
        if real {
            let one = cr.cidx(1);
            let two = cr.cidx(2);
            let v = match dims[2] {
                Ofr::V(v) => v,
                Ofr::C(c) => cr.cidx(c),
            };
            let d = cr.rw.emit_or_fold(arith::DivUI { lhs: v, rhs: two, result: Type::Index, ..Default::default() })[0];
            let p = cr.rw.emit_or_fold(arith::AddI { lhs: d, rhs: one, result: Type::Index, ..Default::default() })[0];
            dims[2] = cr.rw.body.ofr_int(Ofr::V(p)).map_or(Ofr::V(p), Ofr::C);
        }
        let shape: Vec<i64> = dims.iter().map(|s| if let Ofr::C(c) = s { *c } else { Dim::DYNAMIC }).collect();
        let dynamic: Vec<ValueId> = dims.iter().filter_map(|s| if let Ofr::V(v) = s { Some(*v) } else { None }).collect();
        let out_ty = Type::tensor(&shape, et.clone());
        let outs = [Self::zero_tensor(cr, &out_ty, &dynamic), Self::zero_tensor(cr, &out_ty, &dynamic)];
        let (inm, outm) = (Self::dims_map(5, &[0, 3, 4]), Self::dims_map(5, &[0, 1, 2]));
        let mut maps = vec![inm; inputs.len()];
        maps.extend([outm.clone(), outm]);
        let fold_dim = |cr: &mut Cr<'_, '_, '_>, i: i64| {
            let k = cr.cidx(i);
            cr.rw.emit_or_fold(tensor::DimOp { source: input, index: k, source_ty: cr.rw.body[input].ty.clone(), index_ty: Type::Index, result: Type::Index, ..Default::default() })[0]
        };
        let dim_h = fold_dim(cr, 1);
        let dim_w = fold_dim(cr, 2);
        let two_pi = cr.constant(float(6.283185307179586, &et), et.clone());
        let ch = Self::index_to_float(cr, &et, dim_h);
        let cw = Self::index_to_float(cr, &et, dim_w);
        let iters = [true, true, true, false, false];
        let g = cr.generic(&results, &inputs, &outs, &maps, &iters, &mut |cr, a| {
            let n = inputs.len();
            let (sr, si) = (a[n], a[n + 1]);
            let [oy, ox, iy, ix] = [1, 2, 3, 4].map(|d| cr.index(d));
            let yy = cr.emit(index::MulOp { lhs: iy, rhs: oy, ty: cr.ty(iy), ..Default::default() });
            let xx = cr.emit(index::MulOp { lhs: ix, rhs: ox, ty: cr.ty(ix), ..Default::default() });
            let yr = cr.emit(index::RemUOp { lhs: yy, rhs: dim_h, ty: cr.ty(yy), ..Default::default() });
            let xr = cr.emit(index::RemUOp { lhs: xx, rhs: dim_w, ty: cr.ty(xx), ..Default::default() });
            let yf = Self::index_to_float(cr, &et, yr);
            let xf = Self::index_to_float(cr, &et, xr);
            let yc = cr.emit(arith::DivF { lhs: yf, rhs: ch, result: cr.ty(yf), ..Default::default() });
            let xc = cr.emit(arith::DivF { lhs: xf, rhs: cw, result: cr.ty(xf), ..Default::default() });
            let s = cr.emit(arith::AddF { lhs: yc, rhs: xc, result: cr.ty(yc), ..Default::default() });
            let mut angle = cr.emit(arith::MulF { lhs: two_pi, rhs: s, result: cr.ty(two_pi), ..Default::default() });
            if real {
                let cos = cr.emit(math::CosOp { operand: angle, result: et.clone(), ..Default::default() });
                let sin = cr.emit(math::SinOp { operand: angle, result: et.clone(), ..Default::default() });
                let rc = cr.emit(arith::MulF { lhs: a[0], rhs: cos, result: cr.ty(a[0]), ..Default::default() });
                let ic = cr.emit(arith::MulF { lhs: a[0], rhs: sin, result: cr.ty(a[0]), ..Default::default() });
                return vec![cr.emit(arith::AddF { lhs: sr, rhs: rc, result: cr.ty(sr), ..Default::default() }), cr.emit(arith::SubF { lhs: si, rhs: ic, result: cr.ty(si), ..Default::default() })];
            }
            if inverse {
                let m1 = cr.constant(float(-1.0, &et), et.clone());
                angle = cr.emit(arith::MulF { lhs: angle, rhs: m1, result: cr.ty(angle), ..Default::default() });
            }
            let cos = cr.emit(math::CosOp { operand: angle, result: et.clone(), ..Default::default() });
            let sin = cr.emit(math::SinOp { operand: angle, result: et.clone(), ..Default::default() });
            let rcos = cr.emit(arith::MulF { lhs: a[0], rhs: cos, result: cr.ty(a[0]), ..Default::default() });
            let rsin = cr.emit(arith::MulF { lhs: a[1], rhs: sin, result: cr.ty(a[1]), ..Default::default() });
            let rc = cr.emit(arith::AddF { lhs: rcos, rhs: rsin, result: cr.ty(rcos), ..Default::default() });
            let icos = cr.emit(arith::MulF { lhs: a[1], rhs: cos, result: cr.ty(a[1]), ..Default::default() });
            let isin = cr.emit(arith::MulF { lhs: a[0], rhs: sin, result: cr.ty(a[0]), ..Default::default() });
            let ic = cr.emit(arith::SubF { lhs: icos, rhs: isin, result: cr.ty(icos), ..Default::default() });
            vec![cr.emit(arith::AddF { lhs: sr, rhs: rc, result: cr.ty(sr), ..Default::default() }), cr.emit(arith::AddF { lhs: si, rhs: ic, result: cr.ty(si), ..Default::default() })]
        });
        let r = cr.rw.body[g].results.clone();
        cr.replace_values(op, &r);
        true
    }

    fn bilinear(cr: &Cr<'_, '_, '_>, op: OpId) -> Option<bool> {
        let Some(Attribute::Extended { ext, .. }) = cr.rw.body[op].get("mode") else { return None };
        match ext.body.as_deref()? {
            m if m.contains("BILINEAR") => Some(true),
            m if m.contains("NEAREST_NEIGHBOR") => Some(false),
            _ => None,
        }
    }

    #[convert(tosa::ResizeOp, benefit = 200, untyped)]
    fn resize_unary<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, _: &[Vec<ValueId>], _: tosa::ResizeOp<'a>) -> bool {
        let input = cr.rw.body[op].operands()[0];
        let (it, rt) = (Self::ty(cr, input), Self::ty(cr, cr.rw.body[op].results[0]));
        let (id, rd) = (it.dims().unwrap_or_default(), rt.dims().unwrap_or_default());
        if id[1] != 1 || id[2] != 1 || rd[1] != 1 || rd[2] != 1 {
            return false;
        }
        let Some(bilinear) = Self::bilinear(cr, op) else { return false };
        if it == rt {
            cr.replace_values(op, &[input]);
            return true;
        }
        let Some(scale) = TosaToTensor::const_shape(cr, cr.rw.body[op].operands()[1]) else { return false };
        let reassoc = [vec![0], vec![1, 2, 3]];
        let (ie, re) = (elem(&it), elem(&rt));
        let ct = Type::tensor(&[id[0], id[3]], ie.clone());
        let collapse = cr.collapse(input, &reassoc, ct);
        let dyn_dims = Self::dyn_dims(cr, input, |i, d| d == Dim::DYNAMIC && (i == 0 || i == 3));
        let gt = Type::tensor(&[id[0], id[3]], re.clone());
        let empty = { let o_: &[ValueId] = &dyn_dims; cr.emit(tensor::EmptyOp { dynamic_sizes: o_[0..].to_vec(), dynamic_sizes_ty: Type::Index, result: gt.clone(), ..Default::default() }) };
        let id2 = AffineMap::identity(2);
        let g = cr.generic(core::slice::from_ref(&gt), &[collapse], &[empty], &[id2.clone(), id2], &[true, true], &mut |cr, a| {
            let mut v = a[0];
            if ie != re {
                v = cr.emit(arith::ExtSI { input: v, in_ty: cr.ty(v), out: re.clone(), ..Default::default() });
                for s in [scale[0], scale[2]] {
                    if bilinear && s != 0 {
                        let c = cr.constant(Attribute::integer(i128::from(s as i32), (Type::int(32)).clone()), Type::int(32));
                        v = cr.emit(arith::MulI { lhs: v, rhs: c, result: cr.ty(v), ..Default::default() });
                    }
                }
            }
            vec![v]
        });
        let gr = cr.rw.body[g].results[0];
        let v = TosaToTensor::expand(cr, rt, gr, &reassoc, false);
        cr.replace_values(op, &[v]);
        true
    }

    #[convert(tosa::ResizeOp, benefit = 300, untyped)]
    fn resize_broadcast<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, _: &[Vec<ValueId>], _: tosa::ResizeOp<'a>) -> bool {
        let input = cr.rw.body[op].operands()[0];
        let (it, rt) = (Self::ty(cr, input), Self::ty(cr, cr.rw.body[op].results[0]));
        if it.shape().is_none() || rt.shape().is_none() {
            return false;
        }
        let (id, rd) = (it.dims().unwrap_or_default(), rt.dims().unwrap_or_default());
        let (batch, channels, ih, iw, oh, ow) = (id[0], id[3], id[1], id[2], rd[1], rd[2]);
        if (ih != 1 || oh == 1) && (iw != 1 || ow == 1) {
            return false;
        }
        let re = elem(&rt);
        let rshape = [batch, if ih == 1 { 1 } else { oh }, if iw == 1 { 1 } else { ow }, channels];
        let ins = cr.rw.body[op].operands();
        let made = cr.rw.remake(op, &ins, &[Type::tensor(&rshape, re.clone())]);
        let resize = cr.rw.body[made].results[0];
        let mut reassoc = vec![vec![0], vec![1]];
        if ih != 1 {
            reassoc.push(Vec::new());
        }
        reassoc.last_mut().expect("a group").push(2);
        if iw != 1 {
            reassoc.push(Vec::new());
        }
        reassoc.last_mut().expect("a group").push(3);
        let mut cshape = vec![batch];
        let mut in_dims = vec![0];
        if ih != 1 {
            cshape.push(oh);
            in_dims.push(1);
        }
        if iw != 1 {
            cshape.push(ow);
            in_dims.push(2);
        }
        cshape.push(channels);
        in_dims.push(3);
        let collapse = cr.collapse(resize, &reassoc, Type::tensor(&cshape, re.clone()));
        let dyn_dims = Self::dyn_dims(cr, input, |i, d| d == Dim::DYNAMIC && (i == 0 || i == 3));
        let empty = { let o_: &[ValueId] = &dyn_dims; cr.emit(tensor::EmptyOp { dynamic_sizes: o_[0..].to_vec(), dynamic_sizes_ty: Type::Index, result: rt.clone(), ..Default::default() }) };
        let maps = [Self::dims_map(4, &in_dims), AffineMap::identity(4)];
        let g = cr.generic(core::slice::from_ref(&rt), &[collapse], &[empty], &maps, &[true; 4], &mut |_, a| vec![a[0]]);
        let r = cr.rw.body[g].results[0];
        cr.replace_values(op, &[r]);
        true
    }

    #[convert(tosa::ResizeOp, benefit = 100, untyped)]
    fn resize<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, _: &[Vec<ValueId>], _: tosa::ResizeOp<'a>) -> bool {
        let ops = cr.rw.body[op].operands();
        let input = ops[0];
        let (it, rt) = (Self::ty(cr, input), Self::ty(cr, cr.rw.body[op].results[0]));
        let re = elem(&rt);
        let fp = matches!(re, Type::Float(_));
        let id = it.dims().unwrap_or_default();
        let (ih, iw) = (id[1], id[2]);
        let out = cr.rw.body[op].results[0];
        let Some(dyn_dims) = crate::TosaToLinalgNamed::dynamic_batch(cr, &[input, out]) else { return false };
        let Some(bilinear) = Self::bilinear(cr, op) else { return false };
        let (Some(scale), Some(offset), Some(border)) = (TosaToTensor::const_shape(cr, ops[1]), TosaToTensor::const_shape(cr, ops[2]), TosaToTensor::const_shape(cr, ops[3])) else { return false };
        let empty = { let o_: &[ValueId] = &dyn_dims; cr.emit(tensor::EmptyOp { dynamic_sizes: o_[0..].to_vec(), dynamic_sizes_ty: Type::Index, result: rt.clone(), ..Default::default() }) };
        let g = cr.generic(core::slice::from_ref(&rt), &[], &[empty], &[AffineMap::identity(4)], &[true; 4], &mut |cr, _| {
            let i32t = Type::int(32);
            let c32 = |cr: &mut Cr<'_, 'a, '_>, v: i64| cr.constant(Attribute::integer(i128::from(v as i32), (Type::int(32)).clone()), Type::int(32));
            let [batch, y, x, channel] = [0, 1, 2, 3].map(|d| cr.index(d));
            let zero = c32(cr, 0);
            let zero_fp = cr.constant(float(0.0, &re), re.clone());
            let hmax = c32(cr, ih - 1);
            let wmax = c32(cr, iw - 1);
            let in_y = cr.emit(arith::IndexCast { input: y, in_ty: cr.ty(y), out: i32t.clone(), ..Default::default() });
            let in_x = cr.emit(arith::IndexCast { input: x, in_ty: cr.ty(x), out: i32t.clone(), ..Default::default() });
            let [ysn, ysd, xsn, xsd] = [0, 1, 2, 3].map(|i| c32(cr, scale[i]));
            let [yo, xo] = [0, 1].map(|i| c32(cr, offset[i]));
            let _ = [0, 1].map(|i| c32(cr, border[i]));
            let index_delta = |cr: &mut Cr<'_, 'a, '_>, v: ValueId, sn: ValueId, sd: ValueId, off: ValueId, size: i64| -> (ValueId, ValueId) {
                if size == 1 {
                    return (zero, if fp { zero_fp } else { zero });
                }
                let m = cr.emit(arith::MulI { lhs: v, rhs: sd, result: cr.ty(v), ..Default::default() });
                let val = cr.emit(arith::AddI { lhs: m, rhs: off, result: cr.ty(m), ..Default::default() });
                let index = cr.emit(arith::FloorDivSI { lhs: val, rhs: sn, result: cr.ty(val), ..Default::default() });
                if fp {
                    let scaled = cr.emit(arith::MulI { lhs: index, rhs: sn, result: cr.ty(index), ..Default::default() });
                    let r = cr.emit(arith::SubI { lhs: val, rhs: scaled, result: cr.ty(val), ..Default::default() });
                    let rf = cr.emit(arith::SIToFP { input: r, in_ty: cr.ty(r), out: re.clone(), ..Default::default() });
                    let sf = cr.emit(arith::UIToFP { input: sn, in_ty: cr.ty(sn), out: re.clone(), ..Default::default() });
                    return (index, cr.emit(arith::DivF { lhs: rf, rhs: sf, result: cr.ty(rf), ..Default::default() }));
                }
                let d = cr.emit(arith::MulI { lhs: index, rhs: sn, result: cr.ty(index), ..Default::default() });
                (index, cr.emit(arith::SubI { lhs: val, rhs: d, result: cr.ty(val), ..Default::default() }))
            };
            let (iy, dy) = index_delta(cr, in_y, ysn, ysd, yo, ih);
            let (ix, dx) = index_delta(cr, in_x, xsn, xsd, xo, iw);
            if !bilinear {
                let one = c32(cr, 1);
                let nearest = |cr: &mut Cr<'_, 'a, '_>, v: ValueId, dv: ValueId, s: ValueId, max: ValueId, size: i64| -> ValueId {
                    if size == 1 {
                        return cr.cidx(0);
                    }
                    let pred = if fp {
                        let h = cr.constant(float(0.5, &re), re.clone());
                        cmpf(cr, 3, dv, h)
                    } else {
                        let dd = cr.emit(arith::ShLI { lhs: dv, rhs: one, result: cr.ty(dv), ..Default::default() });
                        cmpi(cr, 5, dd, s)
                    };
                    let off = cr.emit(arith::Select { condition: pred, true_value: one, false_value: zero, condition_ty: cr.ty(pred), result: Type::int(32), ..Default::default() });
                    let v = cr.emit(arith::AddI { lhs: v, rhs: off, result: cr.ty(v), ..Default::default() });
                    let v = Self::clamp_int(cr, v, zero, max, false);
                    cr.emit(arith::IndexCast { input: v, in_ty: cr.ty(v), out: Type::Index, ..Default::default() })
                };
                let iy = nearest(cr, iy, dy, ysn, hmax, ih);
                let ix = nearest(cr, ix, dx, xsn, wmax, iw);
                return vec![cr.emit(tensor::ExtractOp { tensor: input, indices: alloc::vec![batch, iy, ix, channel], tensor_ty: cr.ty(input), indices_ty: Type::Index, result: elem(&it), ..Default::default() })];
            }
            let one = c32(cr, 1);
            let clamped = |cr: &mut Cr<'_, 'a, '_>, v: ValueId, max: ValueId| -> (ValueId, ValueId) {
                let v1 = cr.emit(arith::AddI { lhs: v, rhs: one, result: cr.ty(v), ..Default::default() });
                let v0 = Self::clamp_int(cr, v, zero, max, false);
                let v1 = Self::clamp_int(cr, v1, zero, max, false);
                (cr.emit(arith::IndexCast { input: v0, in_ty: cr.ty(v0), out: Type::Index, ..Default::default() }), cr.emit(arith::IndexCast { input: v1, in_ty: cr.ty(v1), out: Type::Index, ..Default::default() }))
            };
            let (y0, y1) = clamped(cr, iy, hmax);
            let (x0, x1) = clamped(cr, ix, wmax);
            let ie = elem(&it);
            let ex = |cr: &mut Cr<'_, 'a, '_>, yy: ValueId, xx: ValueId| cr.emit(tensor::ExtractOp { tensor: input, indices: alloc::vec![batch, yy, xx, channel], tensor_ty: cr.ty(input), indices_ty: Type::Index, result: ie.clone(), ..Default::default() });
            let (mut v00, mut v01, mut v10, mut v11) = (ex(cr, y0, x0), ex(cr, y0, x1), ex(cr, y1, x0), ex(cr, y1, x1));
            if fp {
                let onef = cr.constant(float(1.0, &re), re.clone());
                let interp = |cr: &mut Cr<'_, 'a, '_>, a: ValueId, b: ValueId, d: ValueId, size: i64| -> ValueId {
                    if size == 1 {
                        return a;
                    }
                    let omd = cr.emit(arith::SubF { lhs: onef, rhs: d, result: cr.ty(onef), ..Default::default() });
                    let m0 = cr.emit(arith::MulF { lhs: a, rhs: omd, result: cr.ty(a), ..Default::default() });
                    let m1 = cr.emit(arith::MulF { lhs: b, rhs: d, result: cr.ty(b), ..Default::default() });
                    cr.emit(arith::AddF { lhs: m0, rhs: m1, result: cr.ty(m0), ..Default::default() })
                };
                let top = interp(cr, v00, v01, dx, iw);
                let bottom = interp(cr, v10, v11, dx, iw);
                return vec![interp(cr, top, bottom, dy, ih)];
            }
            for v in [&mut v00, &mut v01, &mut v10, &mut v11] {
                *v = cr.emit(arith::ExtSI { input: *v, in_ty: cr.ty(*v), out: re.clone(), ..Default::default() });
            }
            let (mut dx, mut dy) = (dx, dy);
            if width(&re) > width(&Self::ty(cr, dx)) {
                dx = cr.emit(arith::ExtSI { input: dx, in_ty: cr.ty(dx), out: re.clone(), ..Default::default() });
                dy = cr.emit(arith::ExtSI { input: dy, in_ty: cr.ty(dy), out: re.clone(), ..Default::default() });
            }
            let (mut ysn, mut xsn) = (ysn, xsn);
            if width(&re) > 32 {
                ysn = cr.emit(arith::ExtSI { input: ysn, in_ty: cr.ty(ysn), out: re.clone(), ..Default::default() });
                xsn = cr.emit(arith::ExtSI { input: xsn, in_ty: cr.ty(xsn), out: re.clone(), ..Default::default() });
            }
            let interp = |cr: &mut Cr<'_, 'a, '_>, a: ValueId, b: ValueId, w1: ValueId, s: ValueId, size: i64| -> ValueId {
                if size == 1 {
                    return cr.emit(arith::MulI { lhs: a, rhs: s, result: cr.ty(a), ..Default::default() });
                }
                let w0 = cr.emit(arith::SubI { lhs: s, rhs: w1, result: cr.ty(s), ..Default::default() });
                let m0 = cr.emit(arith::MulI { lhs: a, rhs: w0, result: cr.ty(a), ..Default::default() });
                let m1 = cr.emit(arith::MulI { lhs: b, rhs: w1, result: cr.ty(b), ..Default::default() });
                cr.emit(arith::AddI { lhs: m0, rhs: m1, result: cr.ty(m0), ..Default::default() })
            };
            let top = interp(cr, v00, v01, dx, xsn, iw);
            let bottom = interp(cr, v10, v11, dx, xsn, iw);
            vec![interp(cr, top, bottom, dy, ysn, ih)]
        });
        let r = cr.rw.body[g].results[0];
        cr.replace_values(op, &[r]);
        true
    }

    #[convert(tosa::IdentityOp, untyped)]
    fn identity<'a>(cr: &mut Cr<'_, '_, '_>, op: OpId, _: &[Vec<ValueId>], _: tosa::IdentityOp<'a>) -> bool {
        let ops = cr.rw.body[op].operands();
        cr.replace_values(op, &ops);
        true
    }
}

// ---- moved here as it was from crates/mlirpass/src/legacy/passes/tosa/tosa_to_linalg.rs, to port onto SSA<O> ----

use crate::{TosaToLinalg, TosaToTensor};
use mlirformat::Error;
use crate::pass;
use crate::{Action, Body, ConversionConfig, ConversionPatterns, ConversionTarget, Converter, Mode, OpId};

#[pass("tosa-to-linalg", on = "func.func", ty = TosaToLinalgPass)]
pub fn tosa_to_linalg<'a>(body: &mut Body<'a>, op: OpId) -> Result<(), Error> {
    let tc = TosaToTensor::converter();
    let mut patterns = ConversionPatterns::default();
    let i = patterns.converter(&tc);
    TosaToLinalg::populate(&mut patterns, i);
    let mut target = ConversionTarget::default();
    target.legal_dialect("linalg").legal_dialect("tensor").legal_dialect("scf").illegal_dialect("tosa");
    for o in [crate::op_key!(mlirformat::tosa::ApplyScaleOp), crate::op_key!(mlirformat::tosa::ConstOp), crate::op_key!(mlirformat::tosa::ConstShapeOp), crate::op_key!(mlirformat::tosa::ConcatOp), crate::op_key!(mlirformat::tosa::SliceOp), crate::op_key!(mlirformat::tosa::ReshapeOp), crate::op_key!(mlirformat::tosa::PadOp)] {
        target.legal_op(o);
    }
    target.unknown(Action::Legal);
    Converter::new(&target, &patterns, ConversionConfig::default()).apply(body, &[op], Mode::Full)
}
