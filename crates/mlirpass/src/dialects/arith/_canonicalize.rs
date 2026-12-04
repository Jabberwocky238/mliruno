//! What arith's canonicalization patterns share (upstream `ArithOps.cpp` / `ArithCanonicalization.td`):
//! reading the IR around an op, making arith ops through each op's `state` (the groups in the order
//! its declaration has them), and the rewrites several patterns are made of

use mlircontext::{Contains, OperationState, Registry, SSA};
use mlirformat::arith;

use crate::rewrite::Rewriter;

pub(super) use alloc::vec;
pub(super) use alloc::vec::Vec;
pub(super) use mlircontext::{ApFloat, ApInt, Attribute, Const, FloatKind, OpId, Type, ValueId};
pub(super) use super::_fold::{overflow, pred_of, ArithRegistry, EQ, NE, SGE, SGT, SLE, SLT, UGE, UGT, ULE, ULT};

/// The arith overflow flags of `bits` (1: nsw, 2: nuw) as an attribute
pub(super) fn overflow_attr<'a>(bits: u8) -> Attribute<'a> {
    let body = match bits {
        0 => "<none>",
        1 => "<nsw>",
        2 => "<nuw>",
        _ => "<nsw, nuw>",
    };
    Attribute::dialect("arith.overflow", body)
}

/// An `arith.cmpi` of predicate `pred` (its number, as `pred_of` gives it); mlirformat does not
/// export the predicate's enum, so it is set as the property it reads from
pub(super) fn cmpi_op<'a>(pred: i64) -> arith::CmpI<'a> {
    let mut c = arith::CmpI::default();
    // a predicate out of range is refused and the default one kept
    let _ = mlirformat::Op::set_prop(&mut c, "predicate", Some(Attribute::i64(pred)));
    c
}

/// The zero of type `ty` (a splat of a shaped one) as an attribute
pub(super) fn zero_attr<'a>(ty: &Type<'a>) -> Option<Attribute<'a>> {
    super::_fold::zero_of(ty)
}

/// The op defining `v`, if it is a `T`
pub(super) fn def_of<O: Registry + Contains<T>, T>(ssa: &SSA<'_, O>, v: ValueId) -> Option<OpId> {
    ssa.defining_op(v).filter(|d| ssa.is::<T>(*d))
}

pub(super) fn operands2<O: Registry>(ssa: &SSA<'_, O>, op: OpId) -> (ValueId, ValueId) {
    (ssa.operand(op, 0), ssa.operand(op, 1))
}

/// The type of the first result of `op`
pub(super) fn result_ty<'a, O: Registry>(ssa: &SSA<'a, O>, op: OpId) -> Type<'a> {
    ssa.value_type(ssa.result(op, 0)).clone()
}

/// The value of `v` if an `arith.constant` defines it
pub(super) fn constant_of<'a, O: ArithRegistry<'a>>(ssa: &SSA<'a, O>, v: ValueId) -> Option<Attribute<'a>> {
    def_of::<O, arith::Constant<'a>>(ssa, v).and_then(|d| ssa.get::<arith::Constant<'a>>(d)).map(|c| c.value.clone())
}

/// The integer `v` is a constant scalar of, with its type
pub(super) fn int_attr<'a, O: ArithRegistry<'a>>(ssa: &SSA<'a, O>, v: ValueId) -> Option<(ApInt, Type<'a>)> {
    let c = Const::try_from(&constant_of(ssa, v)?).ok()?;
    (!c.elements).then(|| Some((c.as_int()?, c.ty)))?
}

/// The integer `v` is a constant (or a splat) of
pub(super) fn splat_int<'a, O: ArithRegistry<'a>>(ssa: &SSA<'a, O>, v: ValueId) -> Option<ApInt> {
    Const::try_from(&constant_of(ssa, v)?).ok()?.as_int()
}

/// The bit width of the elements of `v`'s type (-1: none)
pub(super) fn elem_width<O: Registry>(ssa: &SSA<'_, O>, v: ValueId) -> i64 {
    ssa.value_type(v).bit_width().map_or(-1, i64::from)
}

/// The property `name` of op `op`
pub(super) fn prop<'a, O: ArithRegistry<'a>>(ssa: &SSA<'a, O>, op: OpId, name: &str) -> Option<Attribute<'a>> {
    mlirformat::Registry::prop(ssa.op(op), name)
}

pub(super) fn fuse_locs<'a, O: Registry>(rw: &mut Rewriter<'_, 'a, O>, ops: &[OpId]) {
    rw.fuse_locs(ops);
}

/// An `arith.constant` of `value`, of type `ty`, at the insertion point
pub(super) fn constant<'a, O: ArithRegistry<'a>>(rw: &mut Rewriter<'_, 'a, O>, value: Attribute<'a>, ty: Type<'a>) -> ValueId {
    let state = arith::Constant::state(arith::ConstantParts { result: ty }, Vec::new(), None);
    rw.put(arith::Constant { value }, state)
}

/// `op` replaced by the op made of `new` (its struct and its groups)
pub(super) fn replace_by<'a, O: Registry + Contains<T>, T>(rw: &mut Rewriter<'_, 'a, O>, op: OpId, new: (T, OperationState<'a>)) -> OpId {
    rw.replace_with(op, new.0, new.1)
}

/// The op made of `new` at the insertion point; its first result
pub(super) fn put<'a, O: Registry + Contains<T>, T>(rw: &mut Rewriter<'_, 'a, O>, new: (T, OperationState<'a>)) -> ValueId {
    rw.put(new.0, new.1)
}

/// The integer binary ops the combining patterns make
#[derive(Clone, Copy)]
pub(super) enum IntBin {
    AddI,
    SubI,
    MulI,
    XOrI,
    AndI,
    OrI,
}

impl IntBin {
    /// The op of this kind on `l` and `r` at the insertion point; its result
    pub(super) fn put<'a, O: ArithRegistry<'a>>(self, rw: &mut Rewriter<'_, 'a, O>, l: ValueId, r: ValueId, flags: Attribute<'a>, ty: Type<'a>) -> ValueId {
        match self {
            Self::AddI => rw.put(arith::AddI { overflow_flags: Some(flags), ..Default::default() }, arith::AddI::state(arith::AddIParts { lhs: l, rhs: r, result: ty }, Vec::new(), None)),
            Self::SubI => rw.put(arith::SubI { overflow_flags: Some(flags), ..Default::default() }, arith::SubI::state(arith::SubIParts { lhs: l, rhs: r, result: ty }, Vec::new(), None)),
            Self::MulI => rw.put(arith::MulI { overflow_flags: Some(flags), ..Default::default() }, arith::MulI::state(arith::MulIParts { lhs: l, rhs: r, result: ty }, Vec::new(), None)),
            Self::XOrI => rw.put(arith::XOrI::default(), arith::XOrI::state(arith::XOrIParts { lhs: l, rhs: r, result: ty }, Vec::new(), None)),
            Self::AndI => rw.put(arith::AndI::default(), arith::AndI::state(arith::AndIParts { lhs: l, rhs: r, result: ty }, Vec::new(), None)),
            Self::OrI => rw.put(arith::OrI::default(), arith::OrI::state(arith::OrIParts { lhs: l, rhs: r, result: ty }, Vec::new(), None)),
        }
    }

    /// `op` replaced by the op of this kind on `l` and `r`
    pub(super) fn replace<'a, O: ArithRegistry<'a>>(self, rw: &mut Rewriter<'_, 'a, O>, op: OpId, l: ValueId, r: ValueId, flags: Attribute<'a>, ty: Type<'a>) -> bool {
        rw.set_before(op);
        let v = self.put(rw, l, r, flags, ty);
        rw.replace_op(op, &[v]);
        true
    }
}

#[derive(Clone, Copy)]
pub(super) enum ConstFold {
    Add,
    Sub01,
    Sub10,
    Mul,
    And,
    Or,
    Xor,
}

/// `op(inner(x, c0), c1)` (the constants on either side) to `new(x, fold(c0, c1))`, the inner op
/// a `T`
pub(super) struct Combine {
    pub inner_const_first: bool,
    pub const_on_lhs: bool,
    pub fold: ConstFold,
    pub merge_flags: bool,
    pub new: IntBin,
    pub const_first: bool,
}

impl Combine {
    pub(super) fn rewrite<'a, O: ArithRegistry<'a> + Contains<T>, T>(&self, rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
        let b = rw.ssa();
        let (lhs, rhs) = operands2(b, op);
        let (inner_v, c1_v) = if self.const_on_lhs { (rhs, lhs) } else { (lhs, rhs) };
        let Some(inner) = def_of::<O, T>(b, inner_v) else { return false };
        let (il, ir) = operands2(b, inner);
        let (x, c0_v) = if self.inner_const_first { (ir, il) } else { (il, ir) };
        let (Some((c0, t0)), Some((c1, t1))) = (int_attr(b, c0_v), int_attr(b, c1_v)) else { return false };
        let res_ty = result_ty(b, op);
        let bitwise = matches!(self.fold, ConstFold::And | ConstFold::Or | ConstFold::Xor);
        if (bitwise || matches!(self.fold, ConstFold::Mul)) && (t0 != res_ty || t1 != res_ty) {
            return false;
        }
        let value: ApInt = match self.fold {
            ConstFold::Add => c0.add(c1),
            ConstFold::Sub01 => c0.sub(c1),
            ConstFold::Sub10 => c1.sub(c0),
            ConstFold::Mul => c0.mul(c1),
            ConstFold::And => c0.and(c1),
            ConstFold::Or => c0.or(c1),
            ConstFold::Xor => c0.xor(c1),
        };
        let flags = if self.merge_flags { overflow_attr(overflow(prop(b, inner, "overflowFlags").as_ref()) & overflow(prop(b, op, "overflowFlags").as_ref())) } else { overflow_attr(0) };
        let first_const = if self.const_on_lhs { c1_v } else { c0_v };
        let mut locs = vec![op];
        locs.extend(b.defining_op(first_const));
        rw.fuse_locs(&locs);
        rw.set_before(op);
        let c = constant(rw, Const::int(value, res_ty.clone()).into(), res_ty);
        let operands = if self.const_first { [c, x] } else { [x, c] };
        let ty = result_ty(rw.ssa(), op);
        self.new.replace(rw, op, operands[0], operands[1], flags, ty)
    }
}

#[derive(Clone, Copy, PartialEq)]
pub(super) enum Nneg {
    Both,
    Either,
}

/// `root(ext(x), ext(y))` to `ext(root(x, y))`, the extension unsigned or not
pub(super) fn hoist_ext<'a, O: ArithRegistry<'a>>(rw: &mut Rewriter<'_, 'a, O>, op: OpId, root: IntBin, unsigned: bool, nneg: Nneg) -> bool {
    let b = rw.ssa();
    let (l, r) = operands2(b, op);
    let find = |v: ValueId| if unsigned { def_of::<O, arith::ExtUI<'a>>(b, v) } else { def_of::<O, arith::ExtSI<'a>>(b, v) };
    let (Some(el), Some(er)) = (find(l), find(r)) else { return false };
    let (x, y) = (b.operand(el, 0), b.operand(er, 0));
    if b.value_type(x) != b.value_type(y) {
        return false;
    }
    let ty = b.value_type(x).clone();
    let (nl, nr) = (prop(b, el, "nonNeg").is_some(), prop(b, er, "nonNeg").is_some());
    let keep = unsigned && if nneg == Nneg::Both { nl && nr } else { nl || nr };
    rw.fuse_locs(&[op, el, er]);
    rw.set_before(op);
    let inner = root.put(rw, x, y, Attribute::Unit, ty.clone());
    let rt = result_ty(rw.ssa(), op);
    if unsigned {
        let state = arith::ExtUI::state(arith::ExtUIParts { input: inner, in_ty: ty, out: rt }, Vec::new(), None);
        rw.replace_with(op, arith::ExtUI { non_neg: keep, ..Default::default() }, state);
    } else {
        let state = arith::ExtSI::state(arith::ExtSIParts { input: inner, in_ty: ty, out: rt }, Vec::new(), None);
        rw.replace_with(op, arith::ExtSI::default(), state);
    }
    true
}

/// The casts `collapse` makes of a cast of a cast
#[derive(Clone, Copy)]
pub(super) enum Cast {
    SIToFP,
    UIToFP,
    IndexCast,
    IndexCastUI,
    Bitcast,
    ExtUI,
}

/// `op` (a cast of a cast, the inner one a `T`) made the one cast `new` of the inner one's
/// source, or that source itself without `new`
pub(super) fn collapse<'a, O: ArithRegistry<'a> + Contains<T>, T>(rw: &mut Rewriter<'_, 'a, O>, op: OpId, new: Option<Cast>) -> bool {
    let b = rw.ssa();
    let Some(i) = def_of::<O, T>(b, b.operand(op, 0)) else { return false };
    let x = b.operand(i, 0);
    let nneg = b.is::<arith::ExtUI<'a>>(i) && prop(b, i, "nonNeg").is_some();
    let Some(n) = new else {
        if result_ty(b, op) != *b.value_type(x) {
            return false;
        }
        rw.replace_op(op, &[x]);
        return true;
    };
    rw.fuse_locs(&[op, i]);
    let (xt, rt) = (rw.ssa().value_type(x).clone(), result_ty(rw.ssa(), op));
    match n {
        Cast::SIToFP => replace_by(rw, op, (arith::SIToFP::default(), arith::SIToFP::state(arith::SIToFPParts { input: x, in_ty: xt, out: rt }, Vec::new(), None))),
        Cast::UIToFP => replace_by(rw, op, (arith::UIToFP { non_neg: nneg, ..Default::default() }, arith::UIToFP::state(arith::UIToFPParts { input: x, in_ty: xt, out: rt }, Vec::new(), None))),
        Cast::IndexCast => replace_by(rw, op, (arith::IndexCast::default(), arith::IndexCast::state(arith::IndexCastParts { input: x, in_ty: xt, out: rt }, Vec::new(), None))),
        Cast::IndexCastUI => replace_by(rw, op, (arith::IndexCastUI { non_neg: nneg, ..Default::default() }, arith::IndexCastUI::state(arith::IndexCastUIParts { input: x, in_ty: xt, out: rt }, Vec::new(), None))),
        Cast::Bitcast => replace_by(rw, op, (arith::Bitcast::default(), arith::Bitcast::state(arith::BitcastParts { input: x, in_ty: xt, out: rt }, Vec::new(), None))),
        Cast::ExtUI => replace_by(rw, op, (arith::ExtUI { non_neg: nneg, ..Default::default() }, arith::ExtUI::state(arith::ExtUIParts { input: x, in_ty: xt, out: rt }, Vec::new(), None))),
    };
    true
}

pub(super) fn extended_to_plain<'a, O: ArithRegistry<'a>>(rw: &mut Rewriter<'_, 'a, O>, op: OpId, plain: IntBin) -> bool {
    let b = rw.ssa();
    if b.has_uses(b.result(op, 1)) {
        return false;
    }
    let (x, y) = operands2(b, op);
    let ty = b.value_type(b.result(op, 0)).clone();
    rw.set_before(op);
    let n = plain.put(rw, x, y, overflow_attr(0), ty);
    rw.replace_op(op, &[n, x]);
    true
}

pub(super) fn cmpi_of_ext<'a, O: ArithRegistry<'a> + Contains<T>, T>(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
    let b = rw.ssa();
    let (l, r) = operands2(b, op);
    let (Some(el), Some(er)) = (def_of::<O, T>(b, l), def_of::<O, T>(b, r)) else { return false };
    let (a, c) = (b.operand(el, 0), b.operand(er, 0));
    let pred = prop(b, op, "predicate");
    if b.value_type(a) != b.value_type(c) || !matches!(pred_of(pred.as_ref()), Some(EQ | NE)) {
        return false;
    }
    fuse_locs(rw, &[op, el, er]);
    {
        let (ty, rt) = (rw.ssa().value_type(a).clone(), result_ty(rw.ssa(), op));
        let p = pred_of(pred.as_ref()).expect("predicate");
        replace_by(rw, op, (cmpi_op(p), arith::CmpI::state(arith::CmpIParts { lhs: a, rhs: c, ty, result: rt }, Vec::new(), None)));
        true
    }
}

/// `trunci(ext(x))` to `ext(x)` of the narrower type, the extension unsigned or not
pub(super) fn trunc_of_ext<'a, O: ArithRegistry<'a>>(rw: &mut Rewriter<'_, 'a, O>, op: OpId, unsigned: bool) -> bool {
    let b = rw.ssa();
    let x0 = b.operand(op, 0);
    let Some(e) = (if unsigned { def_of::<O, arith::ExtUI<'a>>(b, x0) } else { def_of::<O, arith::ExtSI<'a>>(b, x0) }) else { return false };
    let x = b.operand(e, 0);
    let (we, wt, wx) = (elem_width(b, b.result(e, 0)), elem_width(b, b.result(op, 0)), elem_width(b, x));
    if !(we > wt && wt > 0 && wt > wx && wx > 0) {
        return false;
    }
    let nneg = prop(b, e, "nonNeg").is_some();
    fuse_locs(rw, &[op, e]);
    let (xt, rt) = (rw.ssa().value_type(x).clone(), result_ty(rw.ssa(), op));
    if unsigned {
        replace_by(rw, op, (arith::ExtUI { non_neg: nneg, ..Default::default() }, arith::ExtUI::state(arith::ExtUIParts { input: x, in_ty: xt, out: rt }, Vec::new(), None)));
    } else {
        replace_by(rw, op, (arith::ExtSI { ..Default::default() }, arith::ExtSI::state(arith::ExtSIParts { input: x, in_ty: xt, out: rt }, Vec::new(), None)));
    }
    true
}

/// `truncf(itofp(x))` to `itofp(x)` of the narrower type, the conversion unsigned or not
pub(super) fn truncf_of_itofp<'a, O: ArithRegistry<'a>>(rw: &mut Rewriter<'_, 'a, O>, op: OpId, unsigned: bool) -> bool {
    let b = rw.ssa();
    let x0 = b.operand(op, 0);
    let Some(fp) = (if unsigned { def_of::<O, arith::UIToFP<'a>>(b, x0) } else { def_of::<O, arith::SIToFP<'a>>(b, x0) }) else { return false };
    if prop(b, op, "roundingmode").is_some() {
        return false;
    }
    let x = b.operand(fp, 0);
    let nneg = prop(b, fp, "nonNeg").is_some();
    fuse_locs(rw, &[op, fp]);
    let (xt, rt) = (rw.ssa().value_type(x).clone(), result_ty(rw.ssa(), op));
    if unsigned {
        replace_by(rw, op, (arith::UIToFP { non_neg: nneg, ..Default::default() }, arith::UIToFP::state(arith::UIToFPParts { input: x, in_ty: xt, out: rt }, Vec::new(), None)));
    } else {
        replace_by(rw, op, (arith::SIToFP { ..Default::default() }, arith::SIToFP::state(arith::SIToFPParts { input: x, in_ty: xt, out: rt }, Vec::new(), None)));
    }
    true
}

/// `op(negf(x), negf(y))` to `op(x, y)`, `op` a mulf (`mul`) or a divf
pub(super) fn negf_pair<'a, O: ArithRegistry<'a>>(rw: &mut Rewriter<'_, 'a, O>, op: OpId, mul: bool) -> bool {
    let b = rw.ssa();
    let (l, r) = operands2(b, op);
    let (Some(nl), Some(nr)) = (def_of::<O, arith::NegF<'a>>(b, l), def_of::<O, arith::NegF<'a>>(b, r)) else { return false };
    let (x, y) = (b.operand(nl, 0), b.operand(nr, 0));
    if b.value_type(x) != b.value_type(y) || prop(b, op, "roundingmode").is_some() {
        return false;
    }
    let fmf = prop(b, op, "fastmath");
    fuse_locs(rw, &[op, nl, nr]);
    let ty = result_ty(rw.ssa(), op);
    if mul {
        replace_by(rw, op, (arith::MulF { fastmath: fmf, ..Default::default() }, arith::MulF::state(arith::MulFParts { lhs: x, rhs: y, result: ty }, Vec::new(), None)));
    } else {
        replace_by(rw, op, (arith::DivF { fastmath: fmf, ..Default::default() }, arith::DivF::state(arith::DivFParts { lhs: x, rhs: y, result: ty }, Vec::new(), None)));
    }
    true
}

pub(super) fn cmpf_int_to_fp_const<'a, O: ArithRegistry<'a>>(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
    let b = rw.ssa();
    let (l, r) = operands2(b, op);
    let Some(rc) = constant_of(b, r).and_then(|a| Const::try_from(&a).ok()).filter(|c| !c.elements) else { return false };
    let Some(rhs) = rc.as_float() else { return false };
    if rhs.is_nan() {
        return false;
    }
    let &Type::Float(fk) = b.value_type(r) else { return false };
    let mantissa: i32 = match fk {
        FloatKind::F16 => 11,
        FloatKind::BF16 => 8,
        FloatKind::TF32 => 11,
        FloatKind::F32 => 24,
        FloatKind::F64 => 53,
        _ => return false,
    };
    let (unsigned, x) = if let Some(si) = def_of::<O, arith::SIToFP<'a>>(b, l) {
        (false, b.operand(si, 0))
    } else if let Some(ui) = def_of::<O, arith::UIToFP<'a>>(b, l) {
        (true, b.operand(ui, 0))
    } else {
        return false;
    };
    let &Type::Integer { width, .. } = b.value_type(x) else { return false };
    if width > 64 {
        return false;
    }
    let value_bits = if unsigned { width } else { width - 1 } as i32;
    if width as i32 > mantissa {
        let v = rhs.to_f64();
        if v.is_infinite() {
            let max_exp = match fk {
                FloatKind::F16 => 15,
                FloatKind::BF16 | FloatKind::TF32 | FloatKind::F32 => 127,
                _ => 1023,
            };
            if max_exp < value_bits {
                return false;
            }
        } else if v != 0.0 {
            let bits = v.abs().to_bits();
            let exp = match (bits >> 52) as i32 {
                0 => 63 - bits.leading_zeros() as i32 - 1074,
                e => e - 1023,
            };
            if mantissa <= exp && exp <= value_bits {
                return false;
            }
        }
    }
    let Some(fpred) = pred_of(prop(b, op, "predicate").as_ref()) else { return false };
    let fixed = |rw: &mut Rewriter<'_, 'a, O>, v: bool| {
        let t = replace_by(rw, op, (arith::Constant { value: Attribute::Bool(v), ..Default::default() }, arith::Constant::state(arith::ConstantParts { result: Type::I1 }, Vec::new(), None)));
        let _ = t;
        true
    };
    let mut pred = match fpred {
        7 => return fixed(rw, true),
        14 => return fixed(rw, false),
        1 | 8 => EQ,
        2 | 9 => if unsigned { UGT } else { SGT },
        3 | 10 => if unsigned { UGE } else { SGE },
        4 | 11 => if unsigned { ULT } else { SLT },
        5 | 12 => if unsigned { ULE } else { SLE },
        6 | 13 => NE,
        _ => return false,
    };
    let to_f = |i: ApInt, signed: bool| -> f64 {
        let x = if signed { i.signed() as f64 } else { i.unsigned() as f64 };
        ApFloat::from_f64(fk, x).map_or(x, ApFloat::to_f64)
    };
    let rv = rhs.to_f64();
    let w = width;
    if !unsigned {
        if to_f(ApInt::signed_max(w), true) < rv {
            return fixed(rw, matches!(pred, NE | SLT | SLE));
        }
        if to_f(ApInt::signed_min(w), true) > rv {
            return fixed(rw, matches!(pred, NE | SGT | SGE));
        }
    } else {
        if to_f(ApInt::all_ones(w), false) < rv {
            return fixed(rw, matches!(pred, NE | ULT | ULE));
        }
        if 0.0 > rv {
            return fixed(rw, matches!(pred, NE | UGT | UGE));
        }
    }
    let t = libm::trunc(rv);
    let fits = if unsigned { t >= 0.0 && t < libm::ldexp(1.0, w as i32) } else { t >= -libm::ldexp(1.0, w as i32 - 1) && t < libm::ldexp(1.0, w as i32 - 1) };
    if !fits {
        return false;
    }
    let rhs_int = ApInt::new(w, t as i128);
    if rv != 0.0 && to_f(rhs_int, !unsigned) != rv {
        let neg = rhs.is_negative();
        match pred {
            NE => return fixed(rw, true),
            EQ => return fixed(rw, false),
            ULE if neg => return fixed(rw, false),
            SLE if neg => pred = SLT,
            ULT if neg => return fixed(rw, false),
            ULT => pred = ULE,
            SLT if !neg => pred = SLE,
            UGT if neg => return fixed(rw, true),
            SGT if neg => pred = SGE,
            UGE if neg => return fixed(rw, true),
            UGE => pred = UGT,
            SGE if !neg => pred = SGT,
            _ => {}
        }
    }
    let ity = b.value_type(x).clone();
    rw.set_before(op);
    let c = constant(rw, Const::int(rhs_int, ity.clone()).into(), ity);
    {
        let (ty, rt) = (rw.ssa().value_type(x).clone(), result_ty(rw.ssa(), op));
        replace_by(rw, op, (cmpi_op(pred), arith::CmpI::state(arith::CmpIParts { lhs: x, rhs: c, ty, result: rt }, Vec::new(), None)));
        true
    }
}

