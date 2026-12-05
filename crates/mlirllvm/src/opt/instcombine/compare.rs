//! Comparisons in `instcombine`, the part of them there is: a comparison of extensions, or of an
//! extension with a constant the narrower type holds, made there (`foldICmpWithZextOrSext`);
//! two comparisons of one value with constants under an `and` / `or` made one range check
//! (`foldAndOrOfICmpsUsingRanges`); `zext (x <s 0)` as the sign bit shifted down
//! (`transformZExtICmp`).
//!
//! Not (yet): the rest of `foldAndOrOfICmps` (same operands, constant equalities, power-of-two
//! checks), logical `and` / `or` (selects).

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

/// What a predicate says of `x` against `y`: its signedness (`None` for an equality) and the
/// outcomes it holds for (less, equal, greater, bits 0 to 2).
fn outcomes(p: IPred) -> (Option<bool>, u8) {
    match p {
        IPred::Eq => (None, 0b010),
        IPred::Ne => (None, 0b101),
        IPred::Ult => (Some(false), 0b001),
        IPred::Ule => (Some(false), 0b011),
        IPred::Ugt => (Some(false), 0b100),
        IPred::Uge => (Some(false), 0b110),
        IPred::Slt => (Some(true), 0b001),
        IPred::Sle => (Some(true), 0b011),
        IPred::Sgt => (Some(true), 0b100),
        IPred::Sge => (Some(true), 0b110),
    }
}

/// LLVM's `ICmpInst::isImpliedByMatchingCmp`: whether `x l y` makes `x r y` true or false.
fn implied_by_matching(l: IPred, r: IPred) -> Option<bool> {
    let ((ls, lm), (rs, rm)) = (outcomes(l), outcomes(r));
    if ls.is_some() && rs.is_some() && ls != rs {
        return None;
    }
    if lm & !rm == 0 {
        Some(true)
    } else if lm & rm == 0 {
        Some(false)
    } else {
        None
    }
}

impl Combiner<'_> {
    /// The rest of LLVM's `foldICmpAddConstant`, the part of it there is: `icmp pred (add X,
    /// C2), C` with `C - C2`'s range one side open; the offset made a sign change; a range check
    /// of an `add` of one use the `ult` form.
    fn icmp_add_const(&mut self, add: InstId, pred: IPred, x: Value, w: u32, c: u128, k: u128) -> Option<Act> {
        let max = ones(w);
        let konst = |v: u128| Value::Const(Constant::int(w, v & max));
        let cr = Range::exact_icmp(pred, w, c);
        if !cr.is_full() && !cr.is_empty() {
            let (lower, upper) = (cr.lower().wrapping_sub(k) & max, cr.upper().wrapping_sub(k) & max);
            let sign = 1u128 << (w - 1);
            let signed = matches!(pred, IPred::Sgt | IPred::Sge | IPred::Slt | IPred::Sle);
            if signed {
                if lower == sign {
                    return Some(icmp(IPred::Slt, x, konst(upper)));
                }
                if upper == sign {
                    return Some(icmp(IPred::Sge, x, konst(lower)));
                }
            } else {
                if lower == 0 {
                    return Some(icmp(IPred::Ult, x, konst(upper)));
                }
                if upper == 0 {
                    return Some(icmp(IPred::Uge, x, konst(lower)));
                }
            }
        }
        let (smax, smin) = (max >> 1, 1u128 << (w - 1));
        match pred {
            IPred::Ugt if c == k.wrapping_add(smax) & max => {
                return Some(icmp(IPred::Slt, x, konst(k.wrapping_neg())));
            }
            IPred::Ult if c == k.wrapping_add(smin) & max => {
                return Some(icmp(IPred::Sgt, x, konst(!k)));
            }
            IPred::Sgt if c == k.wrapping_sub(1) & max => {
                return Some(icmp(IPred::Ult, x, konst(smax.wrapping_sub(c))));
            }
            IPred::Slt if c == k => return Some(icmp(IPred::Ugt, x, konst(c ^ smax))),
            _ => {}
        }
        if self.users[add.0 as usize].len() != 1 {
            return None;
        }
        let and = |s: &mut Self, m: u128| {
            s.build(Op::Bin(BinOp::And, Flags::default()), Type::Int(w), vec![x.clone(), konst(m)], "")
        };
        if pred == IPred::Ult && c.is_power_of_two() && k & (c - 1) == 0 {
            let a = and(self, c.wrapping_neg());
            return Some(icmp(IPred::Eq, a, konst(k.wrapping_neg())));
        }
        if pred == IPred::Ult && k.is_power_of_two() && c == k.wrapping_neg() & max {
            let a = and(self, c);
            return Some(icmp(IPred::Ne, a, konst(c.wrapping_mul(2))));
        }
        if pred == IPred::Ugt && (c.wrapping_add(1) & max).is_power_of_two() && k & c == 0 {
            let a = and(self, !c);
            return Some(icmp(IPred::Ne, a, konst(k.wrapping_neg())));
        }
        if pred == IPred::Ugt {
            let a = self.build(
                Op::Bin(BinOp::Add, Flags::default()),
                Type::Int(w),
                vec![x.clone(), konst(k.wrapping_sub(c).wrapping_sub(1))],
                "",
            );
            return Some(icmp(IPred::Ult, a, konst(!c)));
        }
        None
    }

    /// LLVM's `isImpliedByDomCondition` at the instruction visited, the part of it there is:
    /// the condition of the branch of the block's single predecessor, a comparison, with a
    /// common operand and a constant (`isImpliedCondCommonOperandWithCR`), or the same
    /// operands (`isImpliedByMatchingCmp`).
    pub(super) fn implied_by_dom(&self, pred: IPred, lhs: &Value, rhs: &Value) -> Option<bool> {
        let b = self.block[self.at.0 as usize]?;
        let &[p] = self.dt.preds(b) else {
            return None;
        };
        let br = self.f.terminator(p)?;
        let Op::CondBr(t, e) = self.f.inst(br).op else {
            return None;
        };
        if t == e {
            return None;
        }
        let c = self.f.inst(br).args[0].as_inst()?;
        let Op::ICmp(lp, _) = self.f.inst(c).op else {
            return None;
        };
        let mut lp = if t == b { lp } else { lp.inverse() };
        let (mut l0, mut l1) = (self.arg(c, 0), self.arg(c, 1));
        let (mut rp, mut r0, mut r1) = (pred, lhs.clone(), rhs.clone());
        if l0 == r1 {
            core::mem::swap(&mut r0, &mut r1);
            rp = rp.swapped();
        }
        if r0 == l1 {
            core::mem::swap(&mut l0, &mut l1);
            lp = lp.swapped();
        }
        if l1 == r1 && (l0 != r0 || l0.as_const().is_some()) {
            core::mem::swap(&mut l0, &mut l1);
            lp = lp.swapped();
            core::mem::swap(&mut r0, &mut r1);
            rp = rp.swapped();
        }
        if l0 != r0 {
            return None;
        }
        let (lc, rc) = (int_of(&l1), int_of(&r1));
        if lc.is_some() || rc.is_some() {
            let Type::Int(w) = self.f.value_type(&l0) else {
                return None;
            };
            let cr = |c: Option<(u32, u128)>| c.map_or(Range::full(w), |(_, v)| Range::single(w, v));
            let (lcr, rcr) = (cr(lc), cr(rc));
            let allowed = Range::allowed_icmp(lp, &lcr);
            if allowed.icmp(rp, &rcr) {
                return Some(true);
            }
            if allowed.icmp(rp.inverse(), &rcr) {
                return Some(false);
            }
            if lc.is_some() && rc.is_some() {
                return None;
            }
        }
        if l1 == r1 {
            return implied_by_matching(lp, rp);
        }
        None
    }

    /// LLVM's `foldICmpBinOpWithConstant`, the part of it there is: `icmp (udiv X, C2), C` a
    /// range check of `X` (`foldICmpDivConstant`, unsigned), `icmp (add nuw|nsw X, C2), C`
    /// with `C - C2` (`foldICmpAddConstant`, and `foldICmpBinOpEqualityWithConstant` of an
    /// equality).
    pub(super) fn icmp_binop_const(&mut self, i: InstId, pred: IPred, samesign: bool) -> Option<Act> {
        let (w, c) = int_of(&self.arg(i, 1))?;
        let d = self.arg(i, 0).as_inst()?;
        let Op::Bin(op, flags) = self.f.inst(d).op else {
            return None;
        };
        let (x, k) = (self.arg(d, 0), int_of(&self.arg(d, 1))?.1);
        let konst = |v: u128| Value::Const(Constant::int(w, truncate(v, w)));
        let max = ones(w);
        match op {
            BinOp::UDiv => {
                if !matches!(pred, IPred::Eq | IPred::Ne | IPred::Ult | IPred::Ugt) || k <= 1 {
                    return None;
                }
                let prod = c.wrapping_mul(k) & max;
                let prod_ov = c.checked_mul(k).is_none_or(|p| p > max);
                let size = if flags.int.exact { 1 } else { k };
                let lo = prod;
                let (hi, hi_ov) = if prod_ov {
                    (0, true)
                } else {
                    match lo.checked_add(size) {
                        Some(h) if h <= max => (h, false),
                        _ => (0, true),
                    }
                };
                let lo_ov = prod_ov;
                Some(match pred {
                    IPred::Eq | IPred::Ne => {
                        let eq = pred == IPred::Eq;
                        if lo_ov && hi_ov {
                            return Some(self.replace(i, Value::Const(Constant::bool(!eq))));
                        }
                        if hi_ov {
                            return Some(icmp(if eq { IPred::Uge } else { IPred::Ult }, x, konst(lo)));
                        }
                        if lo == 0 {
                            return Some(icmp(if eq { IPred::Ult } else { IPred::Uge }, x, konst(hi)));
                        }
                        let name = format!("{}.off", value_name(self.f, &x));
                        let off = self.build(
                            Op::Bin(BinOp::Sub, Flags::default()),
                            Type::Int(w),
                            vec![x, konst(lo)],
                            &name,
                        );
                        icmp(if eq { IPred::Ult } else { IPred::Uge }, off, konst(hi - lo))
                    }
                    IPred::Ult if lo_ov => self.replace(i, Value::Const(Constant::bool(true))),
                    IPred::Ult => icmp(IPred::Ult, x, konst(lo)),
                    _ if hi_ov => self.replace(i, Value::Const(Constant::bool(false))),
                    _ => icmp(IPred::Uge, x, konst(hi)),
                })
            }
            BinOp::Add => {
                // foldICmpBinOpEqualityWithConstant: (X + C2) == C --> X == C - C2, the add of
                // one use
                if matches!(pred, IPred::Eq | IPred::Ne) {
                    if self.users[d.0 as usize].len() != 1 {
                        return None;
                    }
                    return Some(icmp(pred, x, konst(c.wrapping_sub(k))));
                }
                if flags.int.nuw && matches!(pred, IPred::Ugt | IPred::Ult) && c >= k {
                    return Some(icmp(pred, x, konst(c - k)));
                }
                // getPreferredSignedPredicate
                let chosen = match pred {
                    IPred::Ugt if samesign => IPred::Sgt,
                    IPred::Ult if samesign => IPred::Slt,
                    p => p,
                };
                if flags.int.nsw && matches!(chosen, IPred::Sgt | IPred::Slt) {
                    let (sc, sk) = (sign_extend(c, w), sign_extend(k, w));
                    let r = sc.checked_sub(sk)?;
                    let (min, mx) = (-(1i128 << (w - 1)), (1i128 << (w - 1)) - 1);
                    if w < 128 && (r < min || r > mx) {
                        return None;
                    }
                    return Some(icmp(chosen, x, konst(r as u128)));
                }
                self.icmp_add_const(d, pred, x, w, c, k)
            }
            BinOp::LShr | BinOp::AShr => self.icmp_shr_const(i, d, pred, op == BinOp::AShr, flags.int.exact, x, w, c, k),
            BinOp::And => self.icmp_and_const(i, d, pred, x, w, c, k),
            _ => None,
        }
    }

    /// LLVM's `foldICmpShrConstant` of a constant shift amount `k`: `icmp (shr X, k), C` a
    /// compare of `X` with `C` shifted back, or, an equality, of `X`'s high bits.
    #[allow(clippy::too_many_arguments)]
    fn icmp_shr_const(&mut self, i: InstId, d: InstId, pred: IPred, ashr: bool, exact: bool, x: Value, w: u32, c: u128, k: u128) -> Option<Act> {
        let konst = |v: u128| Value::Const(Constant::int(w, truncate(v, w)));
        let eq = matches!(pred, IPred::Eq | IPred::Ne);
        // an exact shift shifts out only zeros
        if eq && exact && c == 0 {
            return Some(icmp(pred, x, self.arg(i, 1)));
        }
        if k == 0 || k >= u128::from(w) {
            return None;
        }
        let sh = k as u32;
        let t = |v: u128| truncate(v, w);
        let shl = |v: u128| t(v << sh);
        let lshr = |v: u128| t(v) >> sh;
        let ashr_ = |v: u128| t((sign_extend(t(v), w) >> sh) as u128);
        let (smin, smax) = (1u128 << (w - 1), ones(w) >> 1);
        // the leading zeros of `w` bits
        let lz = |v: u128| t(v).leading_zeros() - (128 - w);
        if ashr && self.users[d.0 as usize].len() == 1 {
            let c1 = t(c.wrapping_sub(1));
            if exact && matches!(pred, IPred::Slt | IPred::Ult) && c1.is_power_of_two() && lz(c) > sh {
                return Some(icmp(pred, x, konst(shl(c1).wrapping_add(1))));
            }
            if exact || matches!(pred, IPred::Slt | IPred::Ult) {
                let s = shl(c);
                if ashr_(s) == c {
                    return Some(icmp(pred, x, konst(s)));
                }
            }
            let cp = t(c.wrapping_add(1));
            let s = t(shl(cp).wrapping_sub(1));
            if pred == IPred::Sgt && c != smax && shl(cp) != smin && ashr_(s.wrapping_add(1)) == cp {
                return Some(icmp(pred, x, konst(s)));
            }
            if pred == IPred::Ugt && (ashr_(s.wrapping_add(1)) == cp || shl(cp) == smin) {
                return Some(icmp(pred, x, konst(s)));
            }
            // the compare's constant has bits above the lowest sign bit: a sign test
            let sign_bits = if c & smin != 0 { t(!c).leading_zeros() - (128 - w) } else { lz(c) };
            if w > 2 && sign_bits <= sh {
                match pred {
                    IPred::Ugt => return Some(icmp(IPred::Slt, x, konst(0))),
                    IPred::Ult => return Some(icmp(IPred::Sgt, x, konst(ones(w)))),
                    _ => {}
                }
            }
        } else if !ashr {
            if pred == IPred::Ult || (pred == IPred::Ugt && exact) {
                let s = shl(c);
                if lshr(s) == c {
                    return Some(icmp(pred, x, konst(s)));
                }
            }
            if pred == IPred::Ugt {
                let cp = t(c.wrapping_add(1));
                let s = t(shl(cp).wrapping_sub(1));
                if lshr(s.wrapping_add(1)) == cp {
                    return Some(icmp(pred, x, konst(s)));
                }
            }
        }
        if !eq {
            return None;
        }
        if exact {
            return Some(icmp(pred, x, konst(shl(c))));
        }
        if self.users[d.0 as usize].len() == 1 {
            // icmp eq/ne (shr X, k), C --> icmp eq/ne (and X, HiMask), (C << k)
            let name = format!("{}.mask", value_name(self.f, &Value::Inst(d)));
            let and = self.build(Op::Bin(BinOp::And, Flags::default()), Type::Int(w), vec![x, konst(shl(ones(w)))], &name);
            return Some(icmp(pred, and, konst(shl(c))));
        }
        None
    }

    /// LLVM's `foldICmpAndConstConst`, the part of it there is: `icmp ne (and X, 1), 0` a
    /// truncation; a high mask compared signed, or with zero, a compare of `X`.
    #[allow(clippy::too_many_arguments)]
    fn icmp_and_const(&mut self, i: InstId, d: InstId, pred: IPred, x: Value, w: u32, c: u128, k: u128) -> Option<Act> {
        let konst = |v: u128| Value::Const(Constant::int(w, truncate(v, w)));
        if pred == IPred::Ne && c == 0 && k == 1 {
            return Some(Act::New(Box::new(Inst { op: Op::Cast(CastOp::Trunc, Flags::default()), ty: Type::I1, args: vec![x], name: None })));
        }
        let t = |v: u128| truncate(v, w);
        let smin = 1u128 << (w - 1);
        // APInt::isNegatedPowerOf2: ones, then zeros
        let neg_pow2 = |v: u128| v & smin != 0 && t(v).leading_zeros() - (128 - w) == 0 && (t(!v).leading_zeros() - (128 - w)) + t(v).trailing_zeros().min(w) == w;
        let not_k = t(!k);
        if pred == IPred::Sgt && c <= not_k && neg_pow2(k) {
            return Some(icmp(IPred::Sgt, x, konst(not_k)));
        }
        if pred == IPred::Slt && c != smin && t(c.wrapping_sub(1)) <= not_k && neg_pow2(k) && k != smin {
            return Some(icmp(IPred::Slt, x, konst(k.wrapping_neg())));
        }
        if self.users[d.0 as usize].len() != 1 {
            return None;
        }
        if matches!(pred, IPred::Eq | IPred::Ne) && c == 0 {
            let ne = pred == IPred::Ne;
            if k == smin {
                return Some(icmp(if ne { IPred::Slt } else { IPred::Sge }, x, konst(0)));
            }
            // with the high bits known zero set
            let known = self.known(&x);
            let high_zeros = (known.zero << (128 - w)).leading_ones().min(w);
            let high = if high_zeros == 0 { 0 } else { t(ones(w) << (w - high_zeros)) };
            let nk = k | high;
            if neg_pow2(nk) {
                return Some(icmp(if ne { IPred::Uge } else { IPred::Ult }, x, konst(nk.wrapping_neg())));
            }
        }
        self.icmp_and_shift(i, pred, x, w, c, k)
    }

    /// LLVM's `foldICmpAndShift`: `icmp (and (shift X, C3), C2), C1` as `icmp (and X, C2'), C1'`,
    /// the constants shifted back (or the compare's result if `C1` loses bits); `(X >> Y) & C2
    /// == 0` as `X & (C2 << Y) == 0`.
    fn icmp_and_shift(&mut self, i: InstId, pred: IPred, x: Value, w: u32, c1: u128, c2: u128) -> Option<Act> {
        let konst = |v: u128| Value::Const(Constant::int(w, truncate(v, w)));
        let (sop, _, sh) = self.bin_of(&x)?;
        if !matches!(sop, BinOp::Shl | BinOp::LShr | BinOp::AShr) {
            return None;
        }
        let t = |v: u128| truncate(v, w);
        let smin = 1u128 << (w - 1);
        let neg = |v: u128| v & smin != 0;
        let signed = pred.is_signed();
        let eq = matches!(pred, IPred::Eq | IPred::Ne);
        let x0 = self.arg(sh, 0);
        if let Some((_, c3)) = int_of(&self.arg(sh, 1)) {
            if c3 >= u128::from(w) {
                return None;
            }
            let s = c3 as u32;
            let ashr = |v: u128| t((sign_extend(v, w) >> s) as u128);
            let (cmp, and, lost) = match sop {
                BinOp::Shl => {
                    if signed && (neg(c2) || neg(c1)) {
                        return None;
                    }
                    let (nc, na) = (c1 >> s, c2 >> s);
                    (nc, na, t(nc << s) != c1)
                }
                BinOp::LShr => {
                    let (nc, na) = (t(c1 << s), t(c2 << s));
                    if signed && (neg(na) || neg(nc)) {
                        return None;
                    }
                    (nc, na, nc >> s != c1)
                }
                _ => {
                    let (nc, na) = (t(c1 << s), t(c2 << s));
                    if ashr(na) != c2 {
                        return None;
                    }
                    (nc, na, ashr(nc) != c1)
                }
            };
            if lost {
                return match pred {
                    IPred::Eq => Some(self.replace(i, Value::Const(Constant::bool(false)))),
                    IPred::Ne => Some(self.replace(i, Value::Const(Constant::bool(true)))),
                    _ => None,
                };
            }
            let new_and = self.build(Op::Bin(BinOp::And, Flags::default()), Type::Int(w), vec![x0, konst(and)], "");
            return Some(icmp(pred, new_and, konst(cmp)));
        }
        let is_shl = sop == BinOp::Shl;
        if self.users[sh.0 as usize].len() == 1 && c1 == 0 && eq && sop != BinOp::AShr && ((!is_shl && c2 == 1) || x0.as_const().is_none()) {
            let y = self.arg(sh, 1);
            let back = if is_shl { BinOp::LShr } else { BinOp::Shl };
            let shifted = self.build(Op::Bin(back, Flags::default()), Type::Int(w), vec![konst(c2), y], "");
            let new_and = self.build(Op::Bin(BinOp::And, Flags::default()), Type::Int(w), vec![x0, shifted], "");
            return Some(icmp(pred, new_and, konst(0)));
        }
        None
    }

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

    /// `zext (x <s 0)`: `x >>u (w-1)`; `sext (x <s 0)`: `x >>s (w-1)` (`transformZExtICmp`,
    /// `transformSExtICmp`, their first cases), as extension `op`.
    pub(super) fn ext_sign(&mut self, i: InstId, op: CastOp) -> Option<Act> {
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
        let shift = if op == CastOp::SExt { BinOp::AShr } else { BinOp::LShr };
        let mut v = self.build(
            Op::Bin(shift, Flags::default()),
            Type::Int(w),
            vec![x, Value::Const(Constant::int(w, u128::from(w - 1)))],
            &name,
        );
        let ty = self.f.inst(i).ty.clone();
        if let Type::Int(to) = ty
            && to != w
        {
            let op = if to < w { CastOp::Trunc } else { op };
            v = self.build(Op::Cast(op, Flags::default()), ty, vec![v], "");
        }
        Some(self.replace(i, v))
    }
}

#[cfg(test)]
mod tests {
    use super::super::super::check;

    #[test]
    fn equality_compares() {
        check("instcombine", include_str!("../../../tests/opt/instcombine/icmpeq.ll"), include_str!("../../../tests/opt/instcombine/icmpeq.expected.ll"));
    }

    #[test]
    fn shift_and_mask_compares() {
        check("instcombine", include_str!("../../../tests/opt/instcombine/icmpshr.ll"), include_str!("../../../tests/opt/instcombine/icmpshr.expected.ll"));
    }
}
