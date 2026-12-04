//! Known bits of integer values (LLVM's `KnownBits` and the part of `computeKnownBits` for
//! scalar integer instructions, without the context: no dominating conditions, no assumes,
//! no range metadata).

use super::fold;
use crate::ir::{BinOp, CastOp, Function, InstId, Op, Type, Value};

/// How deep the operands are looked at (LLVM's `MaxAnalysisRecursionDepth`).
const MAX_DEPTH: u32 = 6;

/// The bits of a `w`-bit integer known to be 0 and known to be 1.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Known {
    pub(super) w: u32,
    pub(super) zero: u128,
    pub(super) one: u128,
}

fn mask(w: u32) -> u128 {
    if w >= 128 {
        u128::MAX
    } else {
        (1u128 << w) - 1
    }
}

impl Known {
    pub(super) fn unknown(w: u32) -> Known {
        Known { w, zero: 0, one: 0 }
    }

    pub(super) fn constant(w: u32, v: u128) -> Known {
        let v = v & mask(w);
        Known {
            w,
            zero: !v & mask(w),
            one: v,
        }
    }

    pub(super) fn is_unknown(&self) -> bool {
        self.zero == 0 && self.one == 0
    }

    pub(super) fn is_constant(&self) -> bool {
        (self.zero | self.one) == mask(self.w)
    }

    pub(super) fn min(&self) -> u128 {
        self.one
    }

    pub(super) fn max(&self) -> u128 {
        !self.zero & mask(self.w)
    }

    /// What both may be (LLVM's `intersectWith`).
    pub(super) fn meet(&self, o: &Known) -> Known {
        Known {
            w: self.w,
            zero: self.zero & o.zero,
            one: self.one & o.one,
        }
    }

    pub(super) fn trailing_zeros(&self) -> u32 {
        (self.zero | !mask(self.w)).trailing_ones().min(self.w)
    }

    pub(super) fn leading_zeros(&self) -> u32 {
        let z = self.zero << (128 - self.w);
        z.leading_ones().min(self.w)
    }

    pub(super) fn sign_bit_zero(&self) -> bool {
        self.zero >> (self.w - 1) & 1 == 1
    }

    pub(super) fn sign_bit_one(&self) -> bool {
        self.one >> (self.w - 1) & 1 == 1
    }

    /// The least value, signed: as bits.
    pub(super) fn smin(&self) -> u128 {
        let sign = 1u128 << (self.w - 1);
        if self.sign_bit_zero() {
            self.one
        } else {
            self.one | sign
        }
    }

    /// The greatest value, signed: as bits.
    pub(super) fn smax(&self) -> u128 {
        let sign = 1u128 << (self.w - 1);
        if self.sign_bit_one() {
            self.max()
        } else {
            self.max() & !sign
        }
    }

    /// How many top bits are known to be all the sign bit (at least 1).
    pub(super) fn sign_bits(&self) -> u32 {
        let lead = |z: u128| (z << (128 - self.w)).leading_ones().min(self.w);
        lead(self.zero).max(lead(self.one)).max(1)
    }

    pub(super) fn not(&self) -> Known {
        Known {
            w: self.w,
            zero: self.one,
            one: self.zero,
        }
    }

    /// LLVM's `::computeForAddCarry`.
    fn add_carry(l: &Known, r: &Known, carry_zero: bool, carry_one: bool) -> Known {
        let m = mask(l.w);
        let sum_zero = l
            .max()
            .wrapping_add(r.max())
            .wrapping_add(u128::from(!carry_zero))
            & m;
        let sum_one = l
            .min()
            .wrapping_add(r.min())
            .wrapping_add(u128::from(carry_one))
            & m;
        let carry_known_zero = !(sum_zero ^ l.zero ^ r.zero) & m;
        let carry_known_one = (sum_one ^ l.one ^ r.one) & m;
        let known = (l.zero | l.one) & (r.zero | r.one) & (carry_known_zero | carry_known_one);
        Known {
            w: l.w,
            zero: !sum_zero & known & m,
            one: sum_one & known,
        }
    }

    /// LLVM's `computeForAddSub` (without what `nsw` and `nuw` add).
    pub(super) fn add_sub(add: bool, l: &Known, r: &Known) -> Known {
        if l.is_unknown() && r.is_unknown() {
            return Known::unknown(l.w);
        }
        if !l.is_unknown() && !r.is_unknown() {
            return if add {
                Known::add_carry(l, r, true, false)
            } else {
                Known::add_carry(l, &r.not(), false, true)
            };
        }
        // only the low bits both know, as far as no carry is unknown
        let tz = (l.zero | l.one)
            .trailing_ones()
            .min((r.zero | r.one).trailing_ones())
            .min(l.w);
        let low = mask(tz);
        let (lz, lo) = (l.zero & low, l.one & low);
        let (rz, ro) = (r.zero & low, r.one & low);
        let lk = Known {
            w: l.w,
            zero: lz | !low & mask(l.w),
            one: lo,
        };
        let rk = Known {
            w: l.w,
            zero: rz | !low & mask(l.w),
            one: ro,
        };
        let full = if add {
            Known::add_carry(&lk, &rk, true, false)
        } else {
            Known::add_carry(&lk, &rk.not(), false, true)
        };
        Known {
            w: l.w,
            zero: full.zero & low,
            one: full.one & low,
        }
    }
}

fn width(f: &Function, v: &Value) -> Option<u32> {
    match f.value_type(v) {
        Type::Int(w) if w <= 128 => Some(w),
        _ => None,
    }
}

/// What is known of the bits of `v`, an integer (LLVM's `computeKnownBits`).
pub(super) fn known(f: &Function, v: &Value, depth: u32) -> Known {
    let Some(w) = width(f, v) else {
        return Known::unknown(1);
    };
    if let Some(c) = v.as_const() {
        return match fold::int(c) {
            Some((_, x)) => Known::constant(w, x),
            None => Known::unknown(w),
        };
    }
    let Value::Inst(i) = v else {
        return Known::unknown(w);
    };
    if depth >= MAX_DEPTH {
        return Known::unknown(w);
    }
    let inst = f.inst(*i);
    let a = |k: usize| known(f, &inst.args[k], depth + 1);
    let m = mask(w);
    match &inst.op {
        Op::Bin(BinOp::And, _) => {
            let (x, y) = (a(0), a(1));
            Known {
                w,
                zero: x.zero | y.zero,
                one: x.one & y.one,
            }
        }
        Op::Bin(BinOp::Or, _) => {
            let (x, y) = (a(0), a(1));
            Known {
                w,
                zero: x.zero & y.zero,
                one: x.one | y.one,
            }
        }
        Op::Bin(BinOp::Xor, _) => {
            let (x, y) = (a(0), a(1));
            Known {
                w,
                zero: (x.zero & y.zero) | (x.one & y.one),
                one: (x.zero & y.one) | (x.one & y.zero),
            }
        }
        Op::Bin(BinOp::Add, _) => Known::add_sub(true, &a(0), &a(1)),
        Op::Bin(BinOp::Sub, _) => Known::add_sub(false, &a(0), &a(1)),
        Op::Bin(BinOp::Mul, _) => {
            let (x, y) = (a(0), a(1));
            if x.is_constant() && y.is_constant() {
                return Known::constant(w, x.one.wrapping_mul(y.one));
            }
            let tz = (x.trailing_zeros() + y.trailing_zeros()).min(w);
            Known {
                w,
                zero: mask(tz),
                one: 0,
            }
        }
        Op::Bin(op @ (BinOp::Shl | BinOp::LShr | BinOp::AShr), _) => {
            let x = a(0);
            let Some((_, s)) = inst.args[1].as_const().and_then(fold::int) else {
                return Known::unknown(w);
            };
            if s >= u128::from(w) {
                return Known::unknown(w);
            }
            let s = s as u32;
            match op {
                BinOp::Shl => Known {
                    w,
                    zero: ((x.zero << s) | mask(s)) & m,
                    one: (x.one << s) & m,
                },
                BinOp::LShr => Known {
                    w,
                    zero: (x.zero >> s) | (m & !(m >> s)),
                    one: x.one >> s,
                },
                _ => {
                    let high = m & !(m >> s);
                    let zero = (x.zero >> s) | if x.sign_bit_zero() { high } else { 0 };
                    let one = (x.one >> s) | if x.sign_bit_one() { high } else { 0 };
                    Known { w, zero, one }
                }
            }
        }
        Op::Cast(CastOp::Trunc, _) => {
            let x = a(0);
            Known {
                w,
                zero: x.zero & m,
                one: x.one & m,
            }
        }
        Op::Cast(CastOp::ZExt, _) => {
            let x = a(0);
            Known {
                w,
                zero: x.zero | (m & !mask(x.w)),
                one: x.one,
            }
        }
        Op::Cast(CastOp::SExt, _) => {
            let x = a(0);
            let high = m & !mask(x.w);
            Known {
                w,
                zero: x.zero | if x.sign_bit_zero() { high } else { 0 },
                one: x.one | if x.sign_bit_one() { high } else { 0 },
            }
        }
        Op::Select(_) => a(1).meet(&a(2)),
        Op::Phi { .. } => phi(f, *i, w, depth),
        _ => Known::unknown(w),
    }
}

/// `phi [start, op(phi, step)]` (LLVM's `matchSimpleRecurrence`): the operation, the step's
/// operand index in it, the start and the step.
fn recurrence(f: &Function, p: InstId) -> Option<(InstId, Value, Value)> {
    let inst = f.inst(p);
    if inst.args.len() != 2 {
        return None;
    }
    for k in 0..2 {
        let Value::Inst(b) = &inst.args[k] else {
            continue;
        };
        let bo = f.inst(*b);
        if !matches!(bo.op, Op::Bin(..)) {
            continue;
        }
        let start = inst.args[1 - k].clone();
        if bo.args[0] == Value::Inst(p) {
            return Some((*b, start, bo.args[1].clone()));
        }
        if bo.args[1] == Value::Inst(p) {
            return Some((*b, start, bo.args[0].clone()));
        }
    }
    None
}

/// The known bits of a `phi` (LLVM's `computeKnownBits`, its `PHI` case, without what the
/// branches into it say).
fn phi(f: &Function, p: InstId, w: u32, depth: u32) -> Known {
    let mut k = Known::unknown(w);
    if let Some((bo, start, step)) = recurrence(f, p) {
        let Op::Bin(op, flags) = f.inst(bo).op else {
            unreachable!()
        };
        let first = f.inst(bo).args[0] == Value::Inst(p);
        match op {
            BinOp::LShr | BinOp::AShr | BinOp::Shl | BinOp::UDiv | BinOp::URem => {
                if first || op == BinOp::URem {
                    let s = known(f, &start, depth + 1);
                    match op {
                        BinOp::Shl => k.zero |= mask(s.trailing_zeros()),
                        BinOp::AShr => {
                            k.zero |= high(w, s.leading_zeros());
                            k.one |= high(w, s.not().leading_zeros());
                        }
                        _ => k.zero |= high(w, s.leading_zeros()),
                    }
                }
            }
            BinOp::Add | BinOp::Sub | BinOp::And | BinOp::Or | BinOp::Mul => {
                let s = known(f, &start, depth + 1);
                let t = known(f, &step, depth + 1);
                k.zero |= mask(s.trailing_zeros().min(t.trailing_zeros()));
                if flags.int.nsw {
                    let sign = 1u128 << (w - 1);
                    let (sn, sp) = (s.sign_bit_one(), s.sign_bit_zero());
                    let (tn, tp) = (t.sign_bit_one(), t.sign_bit_zero());
                    match op {
                        BinOp::Add if sp && tp => k.zero |= sign,
                        BinOp::Add if sn && tn => k.one |= sign,
                        BinOp::Sub if first && sp && tn => k.zero |= sign,
                        BinOp::Sub if first && sn && tp => k.one |= sign,
                        BinOp::Mul if sp && tp => k.zero |= sign,
                        _ => {}
                    }
                }
            }
            _ => {}
        }
    }
    let inst = f.inst(p);
    if inst.args.is_empty() || depth >= MAX_DEPTH - 1 || !k.is_unknown() {
        return k;
    }
    // what every incoming value has, each looked at shallowly
    let mut out: Option<Known> = None;
    for a in &inst.args {
        if *a == Value::Inst(p) {
            continue;
        }
        if a.as_const()
            .is_some_and(|c| fold::is_undef(c) || fold::is_poison(c))
        {
            return k;
        }
        let x = known(f, a, MAX_DEPTH - 1);
        let m = match out {
            None => x,
            Some(o) => o.meet(&x),
        };
        if m.is_unknown() {
            return m;
        }
        out = Some(m);
    }
    out.unwrap_or(k)
}

/// The top `n` bits of a `w`-bit integer.
fn high(w: u32, n: u32) -> u128 {
    mask(w) & !(mask(w) >> n.min(w))
}

/// How many top bits of `v`, an integer, are known to equal its sign bit (LLVM's
/// `ComputeNumSignBits`, for scalar integer instructions): at least 1.
pub(super) fn sign_bits(f: &Function, v: &Value, depth: u32) -> u32 {
    let Some(w) = width(f, v) else { return 1 };
    if depth >= MAX_DEPTH {
        return 1;
    }
    let mut first = 1;
    if let Value::Inst(i) = v {
        let inst = f.inst(*i);
        let s = |k: usize| sign_bits(f, &inst.args[k], depth + 1);
        let c = |k: usize| inst.args[k].as_const().and_then(fold::int).map(|x| x.1);
        let src_w = |k: usize| width(f, &inst.args[k]).unwrap_or(w);
        match &inst.op {
            Op::Cast(CastOp::SExt, _) => return s(0) + (w - src_w(0)),
            Op::Bin(BinOp::SDiv, _) => {
                if let Some(d) = c(1).filter(|&d| d != 0 && (d >> (w - 1)) & 1 == 0) {
                    return w.min(s(0) + (127 - d.leading_zeros()));
                }
            }
            Op::Bin(BinOp::SRem, _) => {
                let mut t = s(0);
                if let Some(d) = c(1).filter(|&d| d != 0 && (d >> (w - 1)) & 1 == 0) {
                    let ceil = if d <= 1 {
                        0
                    } else {
                        128 - (d - 1).leading_zeros()
                    };
                    t = t.max(w - ceil);
                }
                return t;
            }
            Op::Bin(BinOp::AShr, _) => {
                let t = s(0);
                match c(1) {
                    Some(k) if k >= u128::from(w) => {}
                    Some(k) => return (t + k as u32).min(w),
                    None => return t,
                }
            }
            Op::Bin(BinOp::Shl, _) => {
                if let Some(k) = c(1).filter(|&k| k < u128::from(w)) {
                    let x = &inst.args[0];
                    let zext = x
                        .as_inst()
                        .filter(|d| matches!(f.inst(*d).op, Op::Cast(CastOp::ZExt, _)));
                    let t = match zext {
                        Some(d)
                            if k >= u128::from(w - width(f, &f.inst(d).args[0]).unwrap_or(w)) =>
                        {
                            let xw = width(f, &f.inst(d).args[0]).unwrap_or(w);
                            sign_bits(f, &f.inst(d).args[0], depth + 1) + (w - xw)
                        }
                        _ => s(0),
                    };
                    if k < u128::from(t) {
                        return t - k as u32;
                    }
                }
            }
            Op::Bin(BinOp::And | BinOp::Or | BinOp::Xor, _) => {
                let t = s(0);
                if t != 1 {
                    first = t.min(s(1));
                }
            }
            Op::Select(_) => {
                let t = s(1);
                if t != 1 {
                    return t.min(s(2));
                }
            }
            Op::Bin(BinOp::Add, _) => {
                let t = s(0);
                if t != 1 {
                    if c(1) == Some(mask(w)) {
                        let k = known(f, &inst.args[0], depth + 1);
                        if (k.zero | 1) & mask(w) == mask(w) {
                            return w;
                        }
                        if k.sign_bit_zero() {
                            return t;
                        }
                    }
                    let t2 = s(1);
                    if t2 != 1 {
                        return t.min(t2) - 1;
                    }
                }
            }
            Op::Bin(BinOp::Sub, _) => {
                let t2 = s(1);
                if t2 != 1 {
                    if c(0) == Some(0) {
                        let k = known(f, &inst.args[1], depth + 1);
                        if (k.zero | 1) & mask(w) == mask(w) {
                            return w;
                        }
                        if k.sign_bit_zero() {
                            return t2;
                        }
                    }
                    let t = s(0);
                    if t != 1 {
                        return t.min(t2) - 1;
                    }
                }
            }
            Op::Bin(BinOp::Mul, _) => {
                let a = s(0);
                if a != 1 {
                    let b = s(1);
                    if b != 1 {
                        let valid = (w - a + 1) + (w - b + 1);
                        return if valid > w { 1 } else { w - valid + 1 };
                    }
                }
            }
            Op::Phi { .. } if (1..=4).contains(&inst.args.len()) => {
                let mut t = w;
                for a in &inst.args {
                    if t == 1 {
                        return 1;
                    }
                    t = t.min(sign_bits(f, a, depth + 1));
                }
                return t;
            }
            Op::Cast(CastOp::Trunc, _) => {
                let t = s(0);
                let d = src_w(0) - w;
                return if t > d { t - d } else { 1 };
            }
            _ => {}
        }
    }
    first.max(known(f, v, depth).sign_bits())
}
