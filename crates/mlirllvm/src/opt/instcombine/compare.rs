//! Comparisons in `instcombine`, the part of them there is: a comparison of extensions, or of an
//! extension with a constant the narrower type holds, made there (`foldICmpWithZextOrSext`);
//! two comparisons of one value with constants under an `and` / `or` made one range check
//! (`foldAndOrOfICmpsUsingRanges`); `zext (x <s 0)` as the sign bit shifted down
//! (`transformZExtICmp`); `X - (Y >> (w-1))` as `X + (Y >> (w-1))`, the other shift, (the `Negator`, that much
//! of it).
//!
//! Not (yet): the rest of `foldAndOrOfICmps` (same operands, constant equalities, power-of-two
//! checks), logical `and` / `or` (selects), the rest of the `Negator`.

use alloc::boxed::Box;
use alloc::format;
use alloc::vec;

use super::super::range::Range;
use super::super::simplifycfg::value_name;
use super::{Act, Combiner, int_of, ones};
use crate::ir::{
    BinOp, CastOp, Constant, Flags, IPred, Inst, InstId, Op, Type, Value, sign_extend, truncate,
};

/// The predicate compared unsigned (LLVM's `getUnsignedPredicate`).
fn unsigned(p: IPred) -> IPred {
    match p {
        IPred::Sgt => IPred::Ugt,
        IPred::Sge => IPred::Uge,
        IPred::Slt => IPred::Ult,
        IPred::Sle => IPred::Ule,
        _ => p,
    }
}

fn icmp(p: IPred, a: Value, b: Value) -> Act {
    Act::New(Box::new(Inst {
        op: Op::ICmp(p, false),
        ty: Type::I1,
        args: vec![a, b],
        name: None,
    }))
}

impl Combiner<'_> {
    /// LLVM's `foldICmpWithZextOrSext`.
    pub(super) fn icmp_ext(&mut self, i: InstId, pred: IPred) -> Option<Act> {
        let d = self.arg(i, 0).as_inst()?;
        let Op::Cast(op0 @ (CastOp::ZExt | CastOp::SExt), f0) = self.f.inst(d).op else {
            return None;
        };
        let mut x = self.arg(d, 0);
        let mut signed_ext = op0 == CastOp::SExt;
        let pick = |signed_ext: bool| {
            if matches!(pred, IPred::Eq | IPred::Ne) || (signed_ext && pred.is_signed()) {
                pred
            } else {
                unsigned(pred)
            }
        };
        let rhs = self.arg(i, 1);
        if let Some(e) = rhs.as_inst()
            && let Op::Cast(op1 @ (CastOp::ZExt | CastOp::SExt), f1) = self.f.inst(e).op
        {
            let mut y = self.arg(e, 0);
            let (xt, yt) = (self.f.value_type(&x), self.f.value_type(&y));
            if op0 != op1 {
                // (icmp eq/ne (zext X) (sext Y)), both i1: (X | Y) eq/ne 0
                if matches!(pred, IPred::Eq | IPred::Ne) && xt == Type::I1 && yt == Type::I1 {
                    let or = self.build(
                        Op::Bin(BinOp::Or, Flags::default()),
                        Type::I1,
                        vec![x, y],
                        "",
                    );
                    return Some(icmp(pred, or, Value::Const(Constant::bool(false))));
                }
                if (op0 == CastOp::ZExt && f0.nneg) || (op1 == CastOp::ZExt && f1.nneg) {
                    signed_ext = true;
                } else {
                    return None;
                }
            }
            let (Type::Int(wx), Type::Int(wy)) = (xt, yt) else {
                return None;
            };
            if wx != wy {
                if self.users[d.0 as usize].len() != 1 && self.users[e.0 as usize].len() != 1 {
                    return None;
                }
                let cast = Op::Cast(
                    if signed_ext {
                        CastOp::SExt
                    } else {
                        CastOp::ZExt
                    },
                    Flags::default(),
                );
                if wx < wy {
                    x = self.build(cast, Type::Int(wy), vec![x], "");
                } else {
                    y = self.build(cast, Type::Int(wx), vec![y], "");
                }
            }
            return Some(icmp(pick(signed_ext), x, y));
        }
        // a constant the narrower type holds (`getLosslessInvCast`)
        let (w, c) = int_of(&rhs)?;
        let Type::Int(sw) = self.f.value_type(&x) else {
            return None;
        };
        let t = truncate(c, sw);
        let back = if signed_ext {
            truncate(sign_extend(t, sw) as u128, w)
        } else {
            t
        };
        if back != c {
            return None;
        }
        Some(icmp(
            pick(signed_ext),
            x,
            Value::Const(Constant::int(sw, t)),
        ))
    }

    /// The value a comparison checks the range of, and the range (LLVM's
    /// `MatchExactRangeCheck`).
    fn range_check(&self, c: InstId) -> Option<(Value, Range)> {
        let Op::ICmp(pred, _) = self.f.inst(c).op else {
            return None;
        };
        let (w, k) = int_of(&self.arg(c, 1))?;
        let lhs = self.arg(c, 0);
        let tz = |v: u128| if v == 0 { w } else { v.trailing_zeros().min(w) };
        if let Some(d) = lhs.as_inst()
            && let Op::Bin(op, flags) = self.f.inst(d).op
            && let Some((_, m)) = int_of(&self.arg(d, 1))
        {
            // (x & NegPow2) ==/!= C
            if op == BinOp::And
                && matches!(pred, IPred::Eq | IPred::Ne)
                && self.users[d.0 as usize].len() == 1
                && m != 0
                && truncate(m.wrapping_neg(), w).is_power_of_two()
                && tz(k) >= tz(m)
            {
                let cr = Range::new(w, k, truncate(k.wrapping_sub(m), w));
                let cr = if pred == IPred::Ne { cr.inverse() } else { cr };
                return Some((self.arg(d, 0), cr));
            }
            // (add X, C1) pred C
            if op == BinOp::Add || (op == BinOp::Or && flags.int.disjoint) {
                let cr = Range::exact_icmp(pred, w, k);
                let cr = if cr.is_full() || cr.is_empty() {
                    cr
                } else {
                    Range::new(
                        w,
                        truncate(cr.lower().wrapping_sub(m), w),
                        truncate(cr.upper().wrapping_sub(m), w),
                    )
                };
                return Some((self.arg(d, 0), cr));
            }
        }
        Some((lhs, Range::exact_icmp(pred, w, k)))
    }

    /// LLVM's `foldAndOrOfICmpsUsingRanges` on a (bitwise) `and` / `or`.
    pub(super) fn and_or_ranges(&mut self, i: InstId, and: bool) -> Option<Act> {
        let (l, r) = (self.arg(i, 0).as_inst()?, self.arg(i, 1).as_inst()?);
        let (v1, mut c1) = self.range_check(l)?;
        let (v2, mut c2) = self.range_check(r)?;
        if v1 != v2 {
            return None;
        }
        // De Morgan for `and`
        if and {
            c1 = c1.inverse();
            c2 = c2.inverse();
        }
        let w = c1.width();
        let mut v = v1;
        let cr = match c1.exact_union(&c2) {
            Some(cr) => cr,
            None => {
                if self.users[l.0 as usize].len() != 1
                    || self.users[r.0 as usize].len() != 1
                    || c1.is_wrapped()
                    || c2.is_wrapped()
                {
                    return None;
                }
                // equal sizes, apart by one bit: a mask maps one onto the other
                let low = c1.lower() ^ c2.lower();
                let high = truncate(c1.upper().wrapping_sub(1), w)
                    ^ truncate(c2.upper().wrapping_sub(1), w);
                let size = |c: &Range| truncate(c.upper().wrapping_sub(c.lower()), w);
                if !low.is_power_of_two() || low != high || size(&c1) != size(&c2) {
                    return None;
                }
                let cr = if c1.lower() < c2.lower() { c1 } else { c2 };
                v = self.build(
                    Op::Bin(BinOp::And, Flags::default()),
                    Type::Int(w),
                    vec![v, Value::Const(Constant::int(w, !low & ones(w)))],
                    "",
                );
                cr
            }
        };
        let cr = if and { cr.inverse() } else { cr };
        // LLVM's `getEquivalentICmp` with an offset
        let (p, k, offset) = match cr.equivalent_icmp() {
            Some((p, k)) => (p, k, 0),
            None => (
                IPred::Ult,
                truncate(cr.upper().wrapping_sub(cr.lower()), w),
                truncate(cr.lower().wrapping_neg(), w),
            ),
        };
        if offset != 0 {
            v = self.build(
                Op::Bin(BinOp::Add, Flags::default()),
                Type::Int(w),
                vec![v, Value::Const(Constant::int(w, offset))],
                "",
            );
        }
        Some(icmp(p, v, Value::Const(Constant::int(w, k))))
    }

    /// `zext (x <s 0)`: `x >>u (w-1)` (`transformZExtICmp`, its first case).
    pub(super) fn zext_sign(&mut self, i: InstId) -> Option<Act> {
        let c = self.arg(i, 0).as_inst()?;
        if !matches!(self.f.inst(c).op, Op::ICmp(IPred::Slt, _))
            || int_of(&self.arg(c, 1)).is_none_or(|(_, k)| k != 0)
        {
            return None;
        }
        let x = self.arg(c, 0);
        let Type::Int(w) = self.f.value_type(&x) else {
            return None;
        };
        let name = format!("{}.lobit", value_name(self.f, &x));
        let mut v = self.build(
            Op::Bin(BinOp::LShr, Flags::default()),
            Type::Int(w),
            vec![x, Value::Const(Constant::int(w, u128::from(w - 1)))],
            &name,
        );
        let ty = self.f.inst(i).ty.clone();
        if let Type::Int(to) = ty
            && to != w
        {
            let op = if to < w { CastOp::Trunc } else { CastOp::ZExt };
            v = self.build(Op::Cast(op, Flags::default()), ty, vec![v], "");
        }
        Some(self.replace(i, v))
    }

    /// `X - Y` as `-Y + X` where `Y` is a sign bit smeared by one shift, `-Y` by the other (the
    /// `Negator`, that much).
    pub(super) fn sub_negated(&mut self, i: InstId) -> Option<Act> {
        let (x, y) = (self.arg(i, 0), self.arg(i, 1));
        let d = y.as_inst()?;
        let Op::Bin(op @ (BinOp::LShr | BinOp::AShr), flags) = self.f.inst(d).op else {
            return None;
        };
        let Type::Int(w) = self.f.inst(d).ty else {
            return None;
        };
        if self.users[d.0 as usize].len() != 1
            || int_of(&self.arg(d, 1)).is_none_or(|(_, k)| k != u128::from(w - 1))
        {
            return None;
        }
        let name = format!("{}.neg", value_name(self.f, &y));
        let mut nf = Flags::default();
        nf.int.exact = flags.int.exact;
        let a = self.arg(d, 0);
        let s = self.arg(d, 1);
        let flip = if op == BinOp::LShr {
            BinOp::AShr
        } else {
            BinOp::LShr
        };
        let neg = self.build(Op::Bin(flip, nf), Type::Int(w), vec![a, s], &name);
        Some(Act::New(Box::new(Inst {
            op: Op::Bin(BinOp::Add, Flags::default()),
            ty: Type::Int(w),
            args: vec![neg, x],
            name: None,
        })))
    }
}
