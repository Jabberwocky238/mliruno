//! `trunc` in `instcombine` (LLVM's `visitTrunc`), the part of it there is: the expression it
//! truncates computed in the narrower type, when every value of it can be
//! (`canEvaluateTruncated`, `EvaluateInDifferentType`), or, failing that, in twice that width.
//! The same for the expressions `zext` and `sext` extend, computed in the wider type.
//!
//! Then `SimplifyDemandedInstructionBits`, LLVM's `narrowBinOp`.
//!
//! `trunc` to `i1` of shifts, of an `xor`, of `usub.sat` as compares.
//!
//! Not (yet): the other folds of shifts, of
//! `abs` and the min / max intrinsics, the cast-of-cast and select / phi folds of
//! `commonCastTransforms`.

use alloc::collections::BTreeMap;
use alloc::vec::Vec;

use super::super::known::sign_bits;
use super::{Act, Combiner, int_of};
use crate::ir::{
    BinOp, CastOp, Constant, Flags, IPred, Inst, InstId, Op, Type, Value, max_exponent,
    sign_extend, truncate,
};

/// The bits of a `w`-bit integer from bit `from` up.
fn high_bits(w: u32, from: u32) -> u128 {
    !truncate(u128::MAX, from) & truncate(u128::MAX, w)
}

/// What the walk of an expression found (LLVM's `TypeEvaluationHelper`).
#[derive(Default)]
struct Walk {
    /// Each instruction looked at, with whether it can be computed in the type.
    visited: BTreeMap<InstId, bool>,
    /// The users of the instructions of more than one use: all are to be looked at too.
    pending: Vec<InstId>,
}

impl Combiner<'_> {
    /// LLVM's `isDesirableIntType`.
    fn desirable(&self, w: u32) -> bool {
        matches!(w, 8 | 16 | 32) || self.layout.legal_int(u64::from(w))
    }

    /// LLVM's `shouldChangeType` of integer widths.
    pub(super) fn should_change(&self, from: u32, to: u32) -> bool {
        let legal = |w: u32| w == 1 || self.layout.legal_int(u64::from(w));
        if to < from && self.desirable(to) {
            return true;
        }
        if (legal(from) || self.desirable(from)) && !legal(to) {
            return false;
        }
        !(!legal(from) && !legal(to) && to > from)
    }

    pub(super) fn trunc(&mut self, i: InstId) -> Act {
        let src = self.arg(i, 0);
        let (Type::Int(sw), Type::Int(dw)) = (self.f.value_type(&src), self.f.inst(i).ty.clone())
        else {
            return Act::Nothing;
        };
        if self.should_change(sw, dw) && self.can_truncate(&src, dw) {
            let v = self.evaluate(&src, dw, false, &mut BTreeMap::new());
            return self.replace(i, v);
        }
        // twice the width: the truncation stays, but narrower
        let nw = dw * 2;
        if nw < sw && self.should_change(sw, nw) && self.can_truncate(&src, nw) {
            let v = self.evaluate(&src, nw, false, &mut BTreeMap::new());
            return Act::New(alloc::boxed::Box::new(Inst {
                op: Op::Cast(CastOp::Trunc, Flags::default()),
                ty: Type::Int(dw),
                args: alloc::vec![v],
                name: None,
            }));
        }
        if let Some(a) = self.demanded_inst(i) {
            return a;
        }
        if dw == 1
            && let Some(a) = self.trunc_to_bool(i, &src, sw)
        {
            return a;
        }
        if let Some(a) = self.narrow_bin_op(i, &src, sw, dw) {
            return a;
        }
        // what the truncation is known to drop: nothing signed (nsw), zeros (nuw)
        let Op::Cast(_, mut flags) = self.f.inst(i).op else {
            return Act::Nothing;
        };
        let before = flags;
        if !flags.int.nsw && sw - sign_bits(self.f, &src, 0) < dw {
            flags.int.nsw = true;
        }
        if !flags.int.nuw && self.known(&src).zero & high_bits(sw, dw) == high_bits(sw, dw) {
            flags.int.nuw = true;
        }
        if flags == before {
            return Act::Nothing;
        }
        self.f.inst_mut(i).op = Op::Cast(CastOp::Trunc, flags);
        Act::Same
    }

    /// The folds of `visitTrunc` of `i`, a `trunc` of `src` (of `sw` bits) to `i1`, as compares.
    fn trunc_to_bool(&mut self, i: InstId, src: &Value, sw: u32) -> Option<Act> {
        let konst = |v: u128| Value::Const(Constant::int(sw, truncate(v, sw)));
        let cmp = |p: IPred, a: Value, b: Value| Some(Act::New(alloc::boxed::Box::new(Inst { op: Op::ICmp(p, false), ty: Type::I1, args: alloc::vec![a, b], name: None })));
        let d = src.as_inst()?;
        let one_use = self.users[d.0 as usize].len() == 1;
        let inst = self.f.inst(d).clone();
        match inst.op {
            // trunc ((C1 << X) >> C2) to i1 --> X == C2 - log2(C1), C1 a power of 2
            Op::Bin(BinOp::LShr | BinOp::AShr, _)
                if one_use
                    && let Some((_, c2)) = int_of(&inst.args[1])
                    && let Some((BinOp::Shl, _, s)) = self.bin_of(&inst.args[0])
                    && let Some((_, c1)) = int_of(&self.arg(s, 0))
                    && c1.is_power_of_two() =>
            {
                let x = self.arg(s, 1);
                cmp(IPred::Eq, x, konst(c2.wrapping_sub(u128::from(c1.trailing_zeros()))))
            }
            // trunc (shr X, BW-1) to i1 --> X < 0
            Op::Bin(BinOp::LShr | BinOp::AShr, _) if int_of(&inst.args[1]).is_some_and(|(_, c)| c == u128::from(sw - 1)) => cmp(IPred::Slt, inst.args[0].clone(), konst(0)),
            // trunc (lshr X, C) to i1 --> (X & (1 << C)) != 0
            Op::Bin(BinOp::LShr, _) if one_use && let Some((_, c)) = int_of(&inst.args[1]) => {
                let mask = if c < u128::from(sw) { 1u128 << c } else { 0 };
                let and = self.build(Op::Bin(BinOp::And, Flags::default()), Type::Int(sw), alloc::vec![inst.args[0].clone(), konst(mask)], "");
                cmp(IPred::Ne, and, konst(0))
            }
            // trunc (or (lshr X, C), X) to i1 --> (X & ((1 << C) | 1)) != 0
            Op::Bin(BinOp::Or, _) if one_use => {
                for (sh, other) in [(&inst.args[0], &inst.args[1]), (&inst.args[1], &inst.args[0])] {
                    if let Some((BinOp::LShr, _, l)) = self.bin_of(sh)
                        && self.arg(l, 0) == *other
                        && let Some((_, c)) = int_of(&self.arg(l, 1))
                    {
                        let mask = if c < u128::from(sw) { 1u128 << c } else { 0 };
                        let and = self.build(Op::Bin(BinOp::And, Flags::default()), Type::Int(sw), alloc::vec![other.clone(), konst(mask | 1)], "");
                        return cmp(IPred::Ne, and, konst(0));
                    }
                }
                None
            }
            // trunc (C << X) to i1 --> X == 0, C odd
            Op::Bin(BinOp::Shl, _) if int_of(&inst.args[0]).is_some_and(|(_, c)| c & 1 == 1) => cmp(IPred::Eq, inst.args[1].clone(), konst(0)),
            // trunc nuw|nsw (xor X, Y) to i1 --> X != Y
            Op::Bin(BinOp::Xor, _) if matches!(self.f.inst(i).op, Op::Cast(_, f) if f.int.nuw || f.int.nsw) => cmp(IPred::Ne, inst.args[0].clone(), inst.args[1].clone()),
            // trunc (usub.sat(1, X)) to i1 --> X == 0
            Op::Call(_)
                if one_use
                    && matches!(&inst.args[0], Value::Const(Constant { kind: crate::ir::ConstKind::Global(n), .. }) if n.starts_with("llvm.usub.sat."))
                    && inst.args.len() == 3
                    && int_of(&inst.args[1]).is_some_and(|(_, c)| c == 1) =>
            {
                cmp(IPred::Eq, inst.args[2].clone(), konst(0))
            }
            _ => None,
        }
    }

    /// LLVM's `narrowBinOp`: `trunc (binop X, C)` as `binop (trunc X), C'` (and with an operand
    /// extended from the narrow type, that operand); `trunc (shr (trunc A), C)` as
    /// `trunc (shr A, C)` when the bits shifted in go.
    fn narrow_bin_op(&mut self, i: InstId, src: &Value, sw: u32, dw: u32) -> Option<Act> {
        if !self.should_change(sw, dw) {
            return None;
        }
        let d = src.as_inst()?;
        let Op::Bin(op, flags) = self.f.inst(d).op else {
            return None;
        };
        if self.users[d.0 as usize].len() != 1 {
            return None;
        }
        let (b0, b1) = (self.arg(d, 0), self.arg(d, 1));
        let narrow = Type::Int(dw);
        let bin = |op: BinOp, l: Value, r: Value| {
            Act::New(alloc::boxed::Box::new(Inst {
                op: Op::Bin(op, Flags::default()),
                ty: Type::Int(dw),
                args: alloc::vec![l, r],
                name: None,
            }))
        };
        let konst = |v: &Value| int_of(v).map(|(_, c)| Value::Const(Constant::int(dw, truncate(c, dw))));
        let ext_of = |s: &Self, v: &Value| {
            let e = v.as_inst()?;
            match s.f.inst(e).op {
                Op::Cast(CastOp::ZExt | CastOp::SExt, _) if s.f.value_type(&s.arg(e, 0)) == Type::Int(dw) => Some(s.arg(e, 0)),
                _ => None,
            }
        };
        match op {
            BinOp::And | BinOp::Or | BinOp::Xor | BinOp::Add | BinOp::Sub | BinOp::Mul => {
                if let Some(c) = konst(&b0) {
                    let x = self.build_cast(CastOp::Trunc, Flags::default(), b1, &narrow);
                    return Some(bin(op, c, x));
                }
                if let Some(c) = konst(&b1) {
                    let x = self.build_cast(CastOp::Trunc, Flags::default(), b0, &narrow);
                    return Some(bin(op, x, c));
                }
                if let Some(x) = ext_of(self, &b0) {
                    let y = self.build_cast(CastOp::Trunc, Flags::default(), b1, &narrow);
                    return Some(bin(op, x, y));
                }
                if let Some(x) = ext_of(self, &b1) {
                    let y = self.build_cast(CastOp::Trunc, Flags::default(), b0, &narrow);
                    return Some(bin(op, y, x));
                }
                None
            }
            BinOp::LShr | BinOp::AShr => {
                let t = b0.as_inst()?;
                let Op::Cast(CastOp::Trunc, _) = self.f.inst(t).op else {
                    return None;
                };
                let (_, c) = int_of(&b1)?;
                if c > u128::from(sw - dw) {
                    return None;
                }
                let a = self.arg(t, 0);
                let Type::Int(aw) = self.f.value_type(&a) else {
                    return None;
                };
                let mut nf = Flags::default();
                nf.int.exact = flags.int.exact;
                let name = self.f.inst(d).name.clone().unwrap_or_default();
                let shift = self.build(Op::Bin(op, nf), Type::Int(aw), alloc::vec![a, Value::Const(Constant::int(aw, c))], &name);
                Some(if aw == dw {
                    self.replace(i, shift)
                } else {
                    Act::New(alloc::boxed::Box::new(Inst {
                        op: Op::Cast(CastOp::Trunc, Flags::default()),
                        ty: narrow,
                        args: alloc::vec![shift],
                        name: None,
                    }))
                })
            }
            _ => None,
        }
    }

    /// LLVM's `canEvaluateTruncated`.
    fn can_truncate(&self, v: &Value, w: u32) -> bool {
        let mut walk = Walk::default();
        self.can_truncate_in(&mut walk, v, w)
            && walk.pending.iter().all(|u| walk.visited.contains_key(u))
    }

    /// LLVM's `canEvaluate` with `canEvaluateTruncatedPred`.
    fn can_truncate_in(&self, walk: &mut Walk, v: &Value, w: u32) -> bool {
        let i = match v {
            Value::Const(c) => return int_of(&Value::Const(c.clone())).is_some(),
            Value::Arg(_) => return false,
            Value::Inst(i) => *i,
        };
        // canAlwaysEvaluateInType: an extension or truncation of a value of the type
        if matches!(
            self.f.inst(i).op,
            Op::Cast(CastOp::ZExt | CastOp::SExt | CastOp::Trunc, _)
        ) && self.f.value_type(&self.arg(i, 0)) == Type::Int(w)
        {
            return true;
        }
        if let Some(&r) = walk.visited.get(&i) {
            return r;
        }
        walk.visited.insert(i, false);
        let users = &self.users[i.0 as usize];
        if users.len() != 1 {
            for &u in users {
                if matches!(self.f.inst(u).op, Op::Select(_))
                    && self.f.inst(u).args[0] == Value::Inst(i)
                {
                    return false;
                }
                walk.pending.push(u);
            }
        }
        let r = self.truncatable(walk, i, w);
        walk.visited.insert(i, r);
        r
    }

    /// LLVM's `canEvaluateTruncatedPred`.
    fn truncatable(&self, walk: &mut Walk, i: InstId, w: u32) -> bool {
        let inst = self.f.inst(i);
        let Type::Int(ow) = inst.ty else { return false };
        let (a, b) = (inst.args.first().cloned(), inst.args.get(1).cloned());
        let both = |s: &Self, walk: &mut Walk| {
            let (Some(a), Some(b)) = (&a, &b) else {
                return false;
            };
            s.can_truncate_in(walk, a, w) && s.can_truncate_in(walk, b, w)
        };
        let high = !truncate(u128::MAX, w) & truncate(u128::MAX, ow);
        let max_amount = |s: &Self| {
            let k = s.known(b.as_ref().expect("a shift amount"));
            !k.zero & truncate(u128::MAX, k.w)
        };
        match &inst.op {
            Op::Bin(
                BinOp::Add | BinOp::Sub | BinOp::Mul | BinOp::And | BinOp::Or | BinOp::Xor,
                _,
            ) => both(self, walk),
            Op::Bin(BinOp::UDiv | BinOp::URem, _) => {
                let zero = |v: &Value| self.known(v).zero & high == high;
                zero(&inst.args[0]) && zero(&inst.args[1]) && both(self, walk)
            }
            Op::Bin(BinOp::Shl, _) => max_amount(self) < u128::from(w) && both(self, walk),
            Op::Bin(BinOp::LShr, _) => {
                let amt = max_amount(self);
                if amt >= u128::from(w) {
                    return false;
                }
                // the only user a truncation that does not look at the bits shifted in
                if let Some(&u) = self.users[i.0 as usize].last()
                    && let (Op::Cast(CastOp::Trunc, _), Type::Int(tw)) =
                        (&self.f.inst(u).op, &self.f.inst(u).ty)
                    && amt + u128::from(*tw) <= u128::from(w)
                {
                    return both(self, walk);
                }
                self.known(&inst.args[0]).zero & high == high && both(self, walk)
            }
            Op::Bin(BinOp::AShr, _) => {
                max_amount(self) < u128::from(w)
                    && ow - w < sign_bits(self.f, &inst.args[0], 0)
                    && both(self, walk)
            }
            Op::Cast(CastOp::Trunc | CastOp::ZExt | CastOp::SExt, _) => true,
            Op::Select(_) => {
                let (t, e) = (inst.args[1].clone(), inst.args[2].clone());
                self.can_truncate_in(walk, &t, w) && self.can_truncate_in(walk, &e, w)
            }
            Op::Phi { .. } => {
                let args = inst.args.clone();
                args.iter().all(|v| self.can_truncate_in(walk, v, w))
            }
            Op::Cast(op @ (CastOp::FPToUI | CastOp::FPToSI), _) => {
                let Type::Float(k) = self.f.value_type(&inst.args[0]) else {
                    return false;
                };
                // LLVM's `semanticsIntSizeInBits`
                let need = max_exponent(k) + 1 + i64::from(*op == CastOp::FPToSI);
                i64::from(w) >= need
            }
            _ => false,
        }
    }

    /// The part of LLVM's `visitZExt`: the expression extended computed in the wider type
    /// (`canEvaluateZExtd`, `EvaluateInDifferentType`), then its high bits cleared if they may
    /// not be zero.
    pub(super) fn zext_evaluated(&mut self, i: InstId) -> Option<Act> {
        let src = self.arg(i, 0);
        let (Type::Int(sw), Type::Int(dw)) = (self.f.value_type(&src), self.f.inst(i).ty.clone()) else {
            return None;
        };
        if !self.should_change(sw, dw) {
            return None;
        }
        let clear = self.can_zext(&src, dw)?;
        let res = self.evaluate(&src, dw, false, &mut BTreeMap::new());
        let kept = sw - clear;
        if self.known(&res).zero & high_bits(dw, kept) == high_bits(dw, kept) {
            return Some(self.replace(i, res));
        }
        Some(Act::New(alloc::boxed::Box::new(Inst {
            op: Op::Bin(BinOp::And, Flags::default()),
            ty: Type::Int(dw),
            args: alloc::vec![res, Value::Const(Constant::int(dw, truncate(u128::MAX, kept)))],
            name: None,
        })))
    }

    /// LLVM's `canEvaluateZExtd`: the bits at the top of the value to clear, if `v` can be
    /// computed as an integer of `w` bits.
    fn can_zext(&self, v: &Value, w: u32) -> Option<u32> {
        let i = match v {
            Value::Const(c) => return int_of(&Value::Const(c.clone())).map(|_| 0),
            Value::Arg(_) => return None,
            Value::Inst(i) => *i,
        };
        let inst = self.f.inst(i);
        // canAlwaysEvaluateInType
        if matches!(inst.op, Op::Cast(CastOp::ZExt | CastOp::SExt | CastOp::Trunc, _))
            && self.f.value_type(&inst.args[0]) == Type::Int(w)
        {
            return Some(0);
        }
        if self.users[i.0 as usize].len() != 1 {
            return None;
        }
        let Type::Int(vw) = inst.ty else {
            return None;
        };
        match &inst.op {
            Op::Cast(CastOp::ZExt | CastOp::SExt | CastOp::Trunc, _) => Some(0),
            Op::Bin(op @ (BinOp::And | BinOp::Or | BinOp::Xor | BinOp::Add | BinOp::Sub | BinOp::Mul), _) => {
                let clear = self.can_zext(&inst.args[0], w)?;
                let tmp = self.can_zext(&inst.args[1], w)?;
                if clear == 0 && tmp == 0 {
                    return Some(0);
                }
                // the bits to clear are zero on the other side
                if tmp == 0
                    && matches!(op, BinOp::And | BinOp::Or | BinOp::Xor)
                    && self.known(&inst.args[1]).zero & high_bits(vw, vw - clear) == high_bits(vw, vw - clear)
                {
                    return Some(if *op == BinOp::And { 0 } else { clear });
                }
                None
            }
            Op::Bin(BinOp::Shl, _) => {
                let (_, k) = int_of(&inst.args[1])?;
                let clear = self.can_zext(&inst.args[0], w)?;
                Some(u32::try_from(u128::from(clear).saturating_sub(k)).unwrap_or(0))
            }
            Op::Bin(BinOp::LShr, _) => {
                let (_, k) = int_of(&inst.args[1])?;
                let clear = self.can_zext(&inst.args[0], w)?;
                Some(u32::try_from((u128::from(clear) + k).min(u128::from(vw))).unwrap_or(vw))
            }
            Op::Select(_) => {
                let tmp = self.can_zext(&inst.args[1], w)?;
                let clear = self.can_zext(&inst.args[2], w)?;
                (tmp == clear).then_some(clear)
            }
            Op::Phi { .. } => {
                let clear = self.can_zext(inst.args.first()?, w)?;
                inst.args[1..].iter().all(|a| self.can_zext(a, w) == Some(clear)).then_some(clear)
            }
            _ => None,
        }
    }

    /// The part of LLVM's `visitSExt` after its `zext nneg`: the expression extended computed
    /// in the wider type (`canEvaluateSExtd`, `EvaluateInDifferentType`), then its high bits
    /// filled with the sign bit by shifts if they may not be; `sext (trunc X)` as `X` cast, as
    /// shifts of `X`, or of `X`'s `lshr` as an `ashr`.
    pub(super) fn sext_evaluated(&mut self, i: InstId) -> Option<Act> {
        let src = self.arg(i, 0);
        let (Type::Int(sw), Type::Int(dw)) = (self.f.value_type(&src), self.f.inst(i).ty.clone()) else {
            return None;
        };
        let trunc = src.as_inst().filter(|&t| matches!(self.f.inst(t).op, Op::Cast(CastOp::Trunc, _)));
        let x = trunc.map(|t| self.arg(t, 0));
        // not when the truncated value is wider than the result
        let extend = x.as_ref().is_none_or(|x| matches!(self.f.value_type(x), Type::Int(xw) if xw <= dw));
        let shifts = |s: &mut Self, v: Value, amount: u32, name: &str| {
            let amt = Value::Const(Constant::int(dw, u128::from(amount)));
            let shl = s.build(Op::Bin(BinOp::Shl, Flags::default()), Type::Int(dw), alloc::vec![v, amt.clone()], name);
            Act::New(alloc::boxed::Box::new(Inst { op: Op::Bin(BinOp::AShr, Flags::default()), ty: Type::Int(dw), args: alloc::vec![shl, amt], name: None }))
        };
        if extend && self.should_change(sw, dw) && self.can_sext(&src, dw) {
            let res = self.evaluate(&src, dw, true, &mut BTreeMap::new());
            if sign_bits(self.f, &res, 0) > dw - sw {
                return Some(self.replace(i, res));
            }
            return Some(shifts(self, res, dw - sw, "sext"));
        }
        let (t, x) = (trunc?, x?);
        let Type::Int(xw) = self.f.value_type(&x) else { return None };
        // CastInst::CreateIntegerCast, signed
        let cast = |s: &mut Self, v: Value, nsw: bool| {
            if xw == dw {
                return s.replace(i, v);
            }
            let mut nf = Flags::default();
            let op = if xw > dw {
                nf.int.nsw = nsw;
                CastOp::Trunc
            } else {
                CastOp::SExt
            };
            Act::New(alloc::boxed::Box::new(Inst { op: Op::Cast(op, nf), ty: Type::Int(dw), args: alloc::vec![v], name: None }))
        };
        let nsw = matches!(self.f.inst(t).op, Op::Cast(_, f) if f.int.nsw);
        if nsw || sign_bits(self.f, &x, 0) > xw - sw {
            return Some(cast(self, x, nsw));
        }
        let one_use = self.users[t.0 as usize].len() == 1;
        if one_use && xw == dw {
            return Some(shifts(self, x, dw - sw, ""));
        }
        // sext (trunc (lshr Y, C)): sext / trunc (ashr Y, C)
        if one_use
            && let Some(l) = x.as_inst()
            && matches!(self.f.inst(l).op, Op::Bin(BinOp::LShr, _))
            && int_of(&self.arg(l, 1)).is_some_and(|(_, c)| c == u128::from(xw - sw))
        {
            let y = self.arg(l, 0);
            let ashr = self.build(Op::Bin(BinOp::AShr, Flags::default()), Type::Int(xw), alloc::vec![y, Value::Const(Constant::int(xw, u128::from(xw - sw)))], "");
            return Some(cast(self, ashr, false));
        }
        None
    }

    /// LLVM's `canEvaluateSExtd`.
    fn can_sext(&self, v: &Value, w: u32) -> bool {
        let mut walk = Walk::default();
        self.can_sext_in(&mut walk, v, w) && walk.pending.iter().all(|u| walk.visited.contains_key(u))
    }

    /// LLVM's `canEvaluate` with `canEvaluateSExtdPred`.
    fn can_sext_in(&self, walk: &mut Walk, v: &Value, w: u32) -> bool {
        let i = match v {
            Value::Const(c) => return int_of(&Value::Const(c.clone())).is_some(),
            Value::Arg(_) => return false,
            Value::Inst(i) => *i,
        };
        let inst = self.f.inst(i);
        if matches!(inst.op, Op::Cast(CastOp::ZExt | CastOp::SExt | CastOp::Trunc, _)) && self.f.value_type(&inst.args[0]) == Type::Int(w) {
            return true;
        }
        if let Some(&r) = walk.visited.get(&i) {
            return r;
        }
        walk.visited.insert(i, false);
        let users = &self.users[i.0 as usize];
        if users.len() != 1 {
            for &u in users {
                if matches!(self.f.inst(u).op, Op::Select(_)) && self.f.inst(u).args[0] == Value::Inst(i) {
                    return false;
                }
                walk.pending.push(u);
            }
        }
        let args = inst.args.clone();
        let r = match &inst.op {
            Op::Cast(CastOp::ZExt | CastOp::SExt | CastOp::Trunc, _) => true,
            Op::Bin(BinOp::And | BinOp::Or | BinOp::Xor | BinOp::Add | BinOp::Sub | BinOp::Mul, _) => self.can_sext_in(walk, &args[0], w) && self.can_sext_in(walk, &args[1], w),
            Op::Select(_) => self.can_sext_in(walk, &args[1], w) && self.can_sext_in(walk, &args[2], w),
            Op::Phi { .. } => args.iter().all(|a| self.can_sext_in(walk, a, w)),
            _ => false,
        };
        walk.visited.insert(i, r);
        r
    }

    /// LLVM's `EvaluateInDifferentType`: constants extended as `signed` says.
    fn evaluate(&mut self, v: &Value, w: u32, signed: bool, done: &mut BTreeMap<InstId, Value>) -> Value {
        let i = match v {
            Value::Const(c) => {
                let (cw, x) = int_of(&Value::Const(c.clone())).expect("an integer");
                let x = if signed && cw < w { sign_extend(x, cw) as u128 } else { x };
                return Value::Const(Constant::int(w, truncate(x, w)));
            }
            Value::Arg(_) => unreachable!("an argument is never evaluated narrower"),
            Value::Inst(i) => *i,
        };
        if let Some(r) = done.get(&i) {
            return r.clone();
        }
        let inst = self.f.inst(i).clone();
        let new = match &inst.op {
            Op::Bin(op, flags) => {
                let l = self.evaluate(&inst.args[0], w, signed, done);
                let r = self.evaluate(&inst.args[1], w, signed, done);
                let mut nf = Flags::default();
                if matches!(op, BinOp::LShr | BinOp::AShr) {
                    nf.int.exact = flags.int.exact;
                }
                Inst {
                    op: Op::Bin(*op, nf),
                    ty: Type::Int(w),
                    args: alloc::vec![l, r],
                    name: None,
                }
            }
            Op::Cast(op @ (CastOp::Trunc | CastOp::ZExt | CastOp::SExt), flags) => {
                let x = inst.args[0].clone();
                let Type::Int(xw) = self.f.value_type(&x) else {
                    unreachable!("an integer cast")
                };
                if xw == w {
                    return x;
                }
                // CreateIntegerCast
                let mut nf = Flags::default();
                let nop = if xw > w {
                    if *op == CastOp::Trunc && matches!(inst.ty, Type::Int(tw) if tw <= w) {
                        nf.int.nuw = flags.int.nuw;
                        nf.int.nsw = flags.int.nsw;
                    }
                    CastOp::Trunc
                } else if *op == CastOp::SExt {
                    CastOp::SExt
                } else {
                    nf.nneg = *op == CastOp::Trunc && flags.int.nuw;
                    CastOp::ZExt
                };
                Inst {
                    op: Op::Cast(nop, nf),
                    ty: Type::Int(w),
                    args: alloc::vec![x],
                    name: None,
                }
            }
            Op::Select(_) => {
                let t = self.evaluate(&inst.args[1], w, signed, done);
                let e = self.evaluate(&inst.args[2], w, signed, done);
                Inst {
                    op: Op::Select(Default::default()),
                    ty: Type::Int(w),
                    args: alloc::vec![inst.args[0].clone(), t, e],
                    name: None,
                }
            }
            Op::Phi { blocks, .. } => {
                let args = inst
                    .args
                    .iter()
                    .map(|a| self.evaluate(a, w, signed, done))
                    .collect();
                Inst {
                    op: Op::Phi {
                        blocks: blocks.clone(),
                        fmf: Default::default(),
                    },
                    ty: Type::Int(w),
                    args,
                    name: None,
                }
            }
            Op::Cast(op @ (CastOp::FPToUI | CastOp::FPToSI), _) => Inst {
                op: Op::Cast(*op, Flags::default()),
                ty: Type::Int(w),
                args: alloc::vec![inst.args[0].clone()],
                name: None,
            },
            _ => unreachable!("only what can_truncate allows"),
        };
        let n = self.insert(new, i);
        self.add(n);
        // the new instruction takes the name
        self.f.inst_mut(n).name = self.f.inst_mut(i).name.take();
        if self.users[i.0 as usize].len() != 1 {
            done.insert(i, Value::Inst(n));
        }
        Value::Inst(n)
    }
}

#[cfg(test)]
mod tests {
    use super::super::super::check;

    #[test]
    fn zext_in_the_wide_type() {
        check("instcombine", include_str!("../../../tests/opt/instcombine/zextwide.ll"), include_str!("../../../tests/opt/instcombine/zextwide.expected.ll"));
    }

    #[test]
    fn trunc_to_bool() {
        check("instcombine", include_str!("../../../tests/opt/instcombine/truncbool.ll"), include_str!("../../../tests/opt/instcombine/truncbool.expected.ll"));
    }

    #[test]
    fn sext_in_the_wide_type() {
        check("instcombine", include_str!("../../../tests/opt/instcombine/sextwide.ll"), include_str!("../../../tests/opt/instcombine/sextwide.expected.ll"));
    }
}
