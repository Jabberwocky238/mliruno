//! Known bits of integer values (LLVM's `KnownBits` and the part of `computeKnownBits` for
//! scalar integer instructions), with what the conditions of the branches dominating a
//! context say ([`known_at`], LLVM's `computeKnownBitsFromContext` with a `DomConditionCache`);
//! no assumes, no range metadata.

use super::dom::DomTree;
use super::fold;
use super::range::Range;
use alloc::collections::BTreeMap;
use alloc::vec::Vec;
use crate::ir::{BinOp, BlockId, CastOp, Function, IPred, InstId, Op, Type, Value};

/// Where known bits are asked for (LLVM's `SimplifyQuery` with a context instruction and a
/// `DomConditionCache`): the context's block, and the conditional branches seen so far (each
/// with its block).
#[derive(Clone, Copy)]
pub(super) struct Cx<'a> {
    pub(super) dt: &'a DomTree,
    pub(super) block: BlockId,
    pub(super) branches: &'a Branches,
}

/// The conditional branches seen so far, each with its block, by the values their conditions
/// say something of (LLVM's `DomConditionCache` and `findValuesAffectedByCondition`).
#[derive(Default)]
pub(super) struct Branches {
    of: BTreeMap<(bool, u32), Vec<(BlockId, InstId)>>,
}

impl Branches {
    /// Adds the branch `br` ending `b`.
    pub(super) fn register(&mut self, f: &Function, b: BlockId, br: InstId) {
        let mut vs = Vec::new();
        affected(f, &f.inst(br).args[0], 0, &mut vs);
        for v in vs {
            let list = self.of.entry(v).or_default();
            if !list.contains(&(b, br)) {
                list.push((b, br));
            }
        }
    }

    fn of(&self, v: &Value) -> &[(BlockId, InstId)] {
        key(v).and_then(|k| self.of.get(&k)).map_or(&[], Vec::as_slice)
    }
}

fn key(v: &Value) -> Option<(bool, u32)> {
    match v {
        Value::Inst(i) => Some((false, i.0)),
        Value::Arg(a) => Some((true, *a)),
        Value::Const(_) => None,
    }
}

/// The values a branch on `cond` may say something of (LLVM's `findValuesAffectedByCondition`
/// for a branch).
fn affected(f: &Function, cond: &Value, depth: u32, out: &mut Vec<(bool, u32)>) {
    // addValueAffectedByCondition: `v`, and what a trunc or ptrtoint of it is of
    let mut add = |v: &Value| {
        let mut push = |v: &Value| {
            if let Some(k) = key(v)
                && !out.contains(&k)
            {
                out.push(k);
            }
        };
        push(v);
        if let Value::Inst(i) = v
            && let Op::Cast(CastOp::Trunc | CastOp::PtrToInt, _) = f.inst(*i).op
        {
            push(&f.inst(*i).args[0]);
        }
    };
    let Value::Inst(c) = cond else { return };
    let inst = f.inst(*c);
    let int = |v: &Value| v.as_const().and_then(fold::int).is_some();
    // `v` as `op x, y`
    let bin = |v: &Value| match v {
        Value::Inst(i) => match f.inst(*i).op {
            Op::Bin(op, fl) => Some((op, fl, &f.inst(*i).args[0], &f.inst(*i).args[1])),
            _ => None,
        },
        _ => None,
    };
    match &inst.op {
        Op::Bin(BinOp::And | BinOp::Or, _) | Op::Select(_) if inst.ty == Type::I1 => {
            if depth >= MAX_DEPTH {
                return;
            }
            let logical = match inst.op {
                Op::Select(_) => {
                    let c = |k: usize| inst.args[k].as_const().and_then(fold::int);
                    matches!(c(2), Some((1, 0))) || matches!(c(1), Some((1, 1)))
                }
                _ => true,
            };
            if logical {
                affected(f, &inst.args[0], depth + 1, out);
                let other = match inst.op {
                    Op::Select(_) if matches!(inst.args[2].as_const().and_then(fold::int), Some((1, 0))) => &inst.args[1],
                    Op::Select(_) => &inst.args[2],
                    _ => &inst.args[1],
                };
                affected(f, other, depth + 1, out);
            }
        }
        Op::ICmp(pred, _) => {
            let (a, b) = (&inst.args[0], &inst.args[1]);
            let rhs_c = int(b);
            if matches!(pred, IPred::Eq | IPred::Ne) {
                add(a);
                if rhs_c && let Some((op, _, x, y)) = bin(a) {
                    match op {
                        BinOp::Shl | BinOp::LShr | BinOp::AShr if int(y) => add(x),
                        BinOp::And | BinOp::Or | BinOp::Sub => {
                            add(x);
                            add(y);
                        }
                        _ => {}
                    }
                }
            } else if rhs_c {
                add(a);
                if let Some((op, fl, x, y)) = bin(a) {
                    // (A + C1) u< C2
                    if (op == BinOp::Add || (op == BinOp::Or && fl.int.disjoint)) && int(y) {
                        add(x);
                    }
                    if matches!(pred, IPred::Ugt | IPred::Uge | IPred::Ult | IPred::Ule) {
                        if op == BinOp::And || op == BinOp::Or || (op == BinOp::Add && fl.int.nuw) {
                            add(x);
                            add(y);
                        }
                        if op == BinOp::Sub && fl.int.nuw {
                            add(x);
                        }
                    }
                }
            }
        }
        Op::Cast(CastOp::Trunc, _) => add(&inst.args[0]),
        Op::Bin(BinOp::Xor, _) if depth < MAX_DEPTH && inst.args[1].as_const().and_then(fold::int).is_some_and(|(w, x)| x == mask(w)) => {
            affected(f, &inst.args[0], depth + 1, out)
        }
        _ => {}
    }
}

/// How many of the branches whose conditions say something of a value are looked at, the
/// latest seen first: LLVM looks at them all, which is quadratic in a long chain of compares
/// of one value.
const CONDITION_BUDGET: usize = 32;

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

    /// LLVM's `computeForAddSub` with what `nsw` and `nuw` add.
    pub(super) fn add_sub_wrap(add: bool, nsw: bool, nuw: bool, l: &Known, r: &Known) -> Known {
        let w = l.w;
        let mut k = Known::add_sub(add, l, r);
        if !nsw && !nuw {
            return k;
        }
        // the bits [lo, hi)
        let bits = |lo: u32, hi: u32| mask(hi) & !mask(lo);
        // leading ones / zeros of `v` in `n` bits
        let lead_ones = |v: u128, n: u32| (!v & mask(n)).leading_zeros().saturating_sub(128 - n);
        let lead_zeros = |v: u128, n: u32| (v & mask(n)).leading_zeros().saturating_sub(128 - n);
        let all = mask(w);
        if nuw {
            if add {
                let min = l.min().checked_add(r.min()).filter(|&m| m <= all).unwrap_or(all);
                if nsw {
                    let nb = lead_ones(min, w - 1);
                    k.one |= bits(w - 1 - nb, w - 1);
                }
                k.one |= high(w, lead_ones(min, w));
            } else {
                let max = l.max().saturating_sub(r.min());
                if nsw {
                    let nb = lead_zeros(max, w - 1);
                    k.zero |= bits(w - 1 - nb, w - 1);
                }
                k.zero |= high(w, lead_zeros(max, w));
            }
        }
        if nsw {
            let s = |v: u128| crate::ir::sign_extend(v, w);
            let (smin, smax) = if w >= 128 {
                (i128::MIN, i128::MAX)
            } else {
                (-(1i128 << (w - 1)), (1i128 << (w - 1)) - 1)
            };
            let sat = |v: Option<i128>, neg: bool| match v {
                Some(v) => v.clamp(smin, smax),
                None if neg => smin,
                None => smax,
            };
            let (min, max) = if add {
                (
                    sat(s(l.smin()).checked_add(s(r.smin())), s(l.smin()) < 0),
                    sat(s(l.smax()).checked_add(s(r.smax())), s(l.smax()) < 0),
                )
            } else {
                (
                    sat(s(l.smin()).checked_sub(s(r.smax())), s(l.smin()) < 0),
                    sat(s(l.smax()).checked_sub(s(r.smin())), s(l.smax()) < 0),
                )
            };
            let sign = 1u128 << (w - 1);
            if min >= 0 {
                let nb = lead_ones(min as u128, w - 1);
                k.one |= bits(w - 1 - nb, w - 1);
                k.zero |= sign;
            }
            if max < 0 {
                let nb = lead_zeros(max as u128, w - 1);
                k.zero |= bits(w - 1 - nb, w - 1);
                k.one |= sign;
            }
        }
        if k.zero & k.one != 0 {
            k.zero = all;
            k.one = 0;
        }
        k
    }

    /// LLVM's `computeForAddSub` without what `nsw` and `nuw` add.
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

/// The bits of an integer, or of each element of a vector of integers.
fn width(f: &Function, v: &Value) -> Option<u32> {
    match f.value_type(v) {
        Type::Int(w) if w <= 128 => Some(w),
        Type::Vector { scalable: false, elem, .. } => match *elem {
            Type::Int(w) if w <= 128 => Some(w),
            _ => None,
        },
        _ => None,
    }
}

fn is_vector(f: &Function, v: &Value) -> bool {
    matches!(f.value_type(v), Type::Vector { .. })
}

/// What is known of the bits of `v`, an integer (LLVM's `computeKnownBits`); nothing of a
/// vector (see [`known_elems`]).
pub(super) fn known(f: &Function, v: &Value, depth: u32) -> Known {
    known_at(f, v, depth, None)
}

/// [`known`], with what the conditions of the branches dominating `cx` say of each value
/// looked at.
pub(super) fn known_at(f: &Function, v: &Value, depth: u32, cx: Option<&Cx<'_>>) -> Known {
    if is_vector(f, v) {
        return Known::unknown(1);
    }
    known_any(f, v, depth, cx)
}

/// What is known of the bits of `v`, an integer or a vector of integers: of every element
/// (LLVM's `computeKnownBits` with all elements demanded).
pub(super) fn known_elems(f: &Function, v: &Value, depth: u32, cx: Option<&Cx<'_>>) -> Known {
    known_any(f, v, depth, cx)
}

fn known_any(f: &Function, v: &Value, depth: u32, cx: Option<&Cx<'_>>) -> Known {
    if fold::wide(&f.value_type(v)) {
        return Known::unknown(1);
    }
    let k = compute(f, v, depth, cx);
    match cx {
        // the conditions of branches are of scalars
        Some(cx) if depth < MAX_DEPTH && matches!(v, Value::Inst(_) | Value::Arg(_)) && width(f, v).is_some() && !is_vector(f, v) => context(f, v, k, depth, cx),
        _ => k,
    }
}

/// The integer a constant is, or every element of a vector constant is.
fn uniform(v: &Value) -> Option<u128> {
    let xs = const_elems(v.as_const()?)?;
    let first = *xs.first()?;
    xs.iter().all(|&x| x == first).then_some(first)
}

/// The integer elements of a vector constant, or the constant itself if an integer; `None`
/// if any is not an integer.
fn const_elems(c: &crate::ir::Constant) -> Option<Vec<u128>> {
    match &c.kind {
        crate::ir::ConstKind::Splat(e) => fold::int(e).map(|(_, x)| alloc::vec![x]),
        crate::ir::ConstKind::Aggregate(es) if matches!(c.ty, Type::Vector { .. }) => es.iter().map(|e| fold::int(e).map(|(_, x)| x)).collect(),
        _ => fold::int(c).map(|(_, x)| alloc::vec![x]),
    }
}

fn compute(f: &Function, v: &Value, depth: u32, cx: Option<&Cx<'_>>) -> Known {
    let Some(w) = width(f, v) else {
        return Known::unknown(1);
    };
    if let Some(c) = v.as_const() {
        // of a vector, what all its elements have
        return match const_elems(c) {
            Some(xs) => xs.iter().map(|&x| Known::constant(w, x)).reduce(|a, b| a.meet(&b)).unwrap_or(Known::unknown(w)),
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
    let a = |k: usize| known_any(f, &inst.args[k], depth + 1, cx);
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
        Op::Bin(BinOp::Add, fl) => Known::add_sub_wrap(true, fl.int.nsw, fl.int.nuw, &a(0), &a(1)),
        Op::Bin(BinOp::Sub, fl) => Known::add_sub_wrap(false, fl.int.nsw, fl.int.nuw, &a(0), &a(1)),
        Op::Bin(BinOp::Mul, fl) => {
            let (x, y) = (a(0), a(1));
            if x.is_constant() && y.is_constant() {
                return Known::constant(w, x.one.wrapping_mul(y.one));
            }
            let tz = (x.trailing_zeros() + y.trailing_zeros()).min(w);
            // the product's bound: leading zeros (`KnownBits::mul`)
            let lz = (x.leading_zeros() + y.leading_zeros()).saturating_sub(w);
            let mut k = Known {
                w,
                zero: mask(tz) | high(w, lz),
                one: 0,
            };
            // computeKnownBitsMul's signs of an `nsw` product
            if fl.int.nsw {
                let non_negative = inst.args[0] == inst.args[1]
                    || (x.sign_bit_zero() && y.sign_bit_zero())
                    || (x.sign_bit_one() && y.sign_bit_one());
                let nonzero = |k: &Known| k.one != 0;
                let negative = !non_negative
                    && ((x.sign_bit_one() && y.sign_bit_zero() && nonzero(&y))
                        || (y.sign_bit_one() && x.sign_bit_zero() && nonzero(&x)));
                let sign = 1u128 << (w - 1);
                if non_negative && !k.sign_bit_one() {
                    k.zero |= sign;
                } else if negative && !k.sign_bit_zero() {
                    k.one |= sign;
                }
            }
            k
        }
        Op::Bin(op @ (BinOp::Shl | BinOp::LShr | BinOp::AShr), _) => {
            let x = a(0);
            let Some(s) = uniform(&inst.args[1]) else {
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
        Op::Bin(BinOp::URem, _) => urem(&a(0), &a(1)),
        Op::Bin(BinOp::SRem, _) => srem(&a(0), &a(1)),
        Op::Bin(BinOp::UDiv, fl) => udiv(&a(0), &a(1), fl.int.exact),
        Op::Select(_) => a(1).meet(&a(2)),
        Op::Phi { .. } => phi(f, *i, w, depth, cx),
        Op::Call(_) => match abs_of(f, *i) {
            // KnownBits::abs
            Some(poison) => {
                let x = a(1);
                if x.sign_bit_zero() {
                    return x;
                }
                let sign = 1u128 << (w - 1);
                let mut k = Known { w, zero: mask(x.trailing_zeros()), one: 0 };
                if poison || (x.one != 0 && x.one != sign) {
                    k.zero |= sign;
                }
                k
            }
            None => Known::unknown(w),
        },
        _ => Known::unknown(w),
    }
}

/// Whether call `i` is of `llvm.abs`: whether it has INT_MIN poison.
pub(super) fn abs_of(f: &Function, i: InstId) -> Option<bool> {
    let inst = f.inst(i);
    let Value::Const(c) = inst.args.first()? else {
        return None;
    };
    let crate::ir::ConstKind::Global(n) = &c.kind else {
        return None;
    };
    n.strip_prefix("llvm.abs.")?;
    let (_, p) = inst.args.get(2)?.as_const().and_then(fold::int)?;
    Some(p != 0)
}

/// LLVM's `KnownBits::remGetLowBits`: the low bits a divisor's known trailing zeros keep.
fn rem_low(l: &Known, r: &Known) -> Known {
    let zero = r.is_constant() && r.one == 0;
    if !zero && r.zero & 1 == 1 {
        let m = mask(r.trailing_zeros());
        return Known { w: l.w, zero: l.zero & m, one: l.one & m };
    }
    Known::unknown(l.w)
}

/// LLVM's `KnownBits::urem`.
fn urem(l: &Known, r: &Known) -> Known {
    let w = l.w;
    let mut k = rem_low(l, r);
    if r.is_constant() && r.one.is_power_of_two() {
        k.zero |= !(r.one - 1) & mask(w);
        return k;
    }
    k.zero |= high(w, l.leading_zeros().max(r.leading_zeros()));
    k
}

/// LLVM's `KnownBits::srem`.
fn srem(l: &Known, r: &Known) -> Known {
    let w = l.w;
    let m = mask(w);
    let mut k = rem_low(l, r);
    if r.is_constant() && r.one.is_power_of_two() {
        let low = r.one - 1;
        if l.sign_bit_zero() || low & !l.zero == 0 {
            k.zero |= !low & m;
        }
        if l.sign_bit_one() && low & l.one != 0 {
            k.one |= !low & m;
        }
        return k;
    }
    let lead_ones = (l.one << (128 - w)).leading_ones().min(w);
    if l.sign_bit_one() && k.one != 0 {
        k.one |= high(w, lead_ones.max(r.sign_bits()));
    } else if l.sign_bit_zero() {
        k.zero |= high(w, l.leading_zeros().max(r.sign_bits()));
    }
    k
}

/// LLVM's `KnownBits::udiv` (with `divComputeLowBit`).
fn udiv(l: &Known, r: &Known, exact: bool) -> Known {
    let w = l.w;
    let is_zero = |k: &Known| k.is_constant() && k.one == 0;
    if is_zero(l) || is_zero(r) {
        return Known::constant(w, 0);
    }
    let (min_denom, max_num) = (r.min(), l.max());
    let max_res = max_num.checked_div(min_denom).unwrap_or(max_num);
    let lz = (max_res << (128 - w)).leading_zeros().min(w);
    let mut k = Known { w, zero: high(w, lz), one: 0 };
    if !exact {
        return k;
    }
    if l.one & 1 == 1 {
        k.one |= 1;
    }
    let max_tz = |x: &Known| (x.one | !mask(w)).trailing_zeros().min(w) as i64;
    let min_tz = l.trailing_zeros() as i64 - max_tz(r);
    let most_tz = max_tz(l) - r.trailing_zeros() as i64;
    if min_tz >= 0 {
        k.zero |= mask(min_tz as u32);
        if min_tz == most_tz {
            k.one |= 1 << min_tz;
        }
    } else if most_tz < 0 {
        return Known::constant(w, 0);
    }
    if k.zero & k.one != 0 {
        return Known::constant(w, 0);
    }
    k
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
fn phi(f: &Function, p: InstId, w: u32, depth: u32, cx: Option<&Cx<'_>>) -> Known {
    let mut k = Known::unknown(w);
    if let Some((bo, start, step)) = recurrence(f, p) {
        let Op::Bin(op, flags) = f.inst(bo).op else {
            unreachable!()
        };
        let first = f.inst(bo).args[0] == Value::Inst(p);
        match op {
            BinOp::LShr | BinOp::AShr | BinOp::Shl | BinOp::UDiv | BinOp::URem => {
                if first || op == BinOp::URem {
                    let s = known_any(f, &start, depth + 1, cx);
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
                let s = known_any(f, &start, depth + 1, cx);
                let t = known_any(f, &step, depth + 1, cx);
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
    // what every incoming value has, each looked at shallowly (at the end of the block it
    // comes from)
    let Op::Phi { blocks, .. } = &inst.op else { unreachable!() };
    let mut out: Option<Known> = None;
    for (a, &from) in inst.args.iter().zip(blocks) {
        if *a == Value::Inst(p) {
            continue;
        }
        if a.as_const()
            .is_some_and(|c| fold::is_undef(c) || fold::is_poison(c))
        {
            return k;
        }
        let (a, from) = break_self(f, p, a, from);
        if a == Value::Inst(p) {
            continue;
        }
        let a = &a;
        let at = cx.map(|c| Cx { block: from, ..*c });
        let x = known_any(f, a, MAX_DEPTH - 1, at.as_ref());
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

/// The incoming value `a` of phi `p` from `from`, made not to go round through `p` (LLVM's
/// `breakSelfRecursivePHI`): of a `select` with `p` as an arm, the other arm; of a phi of two
/// incoming values one of which is `p`, the other (from its block).
fn break_self(f: &Function, p: InstId, a: &Value, from: BlockId) -> (Value, BlockId) {
    let me = Value::Inst(p);
    let mut v = a.clone();
    if let Some(i) = v.as_inst()
        && let Op::Select(_) = f.inst(i).op
    {
        let args = &f.inst(i).args;
        if args[1] == me {
            v = args[2].clone();
        } else if args[2] == me {
            v = args[1].clone();
        }
    }
    if let Some(i) = v.as_inst()
        && let Op::Phi { blocks, .. } = &f.inst(i).op
        && blocks.len() == 2
    {
        let args = &f.inst(i).args;
        for k in 0..2 {
            if args[k] == me {
                return (args[1 - k].clone(), blocks[1 - k]);
            }
        }
    }
    (v, from)
}

/// Whether the edge `src` to `dst` dominates `b` (LLVM's `dominates(BasicBlockEdge, BB)`).
fn edge_dominates(dt: &DomTree, src: BlockId, dst: BlockId, b: BlockId) -> bool {
    if !dt.dominates(dst, b) {
        return false;
    }
    let mut seen = false;
    for &p in dt.preds(dst) {
        if p == src {
            if seen {
                return false;
            }
            seen = true;
        } else if !dt.dominates(dst, p) {
            return false;
        }
    }
    true
}

/// LLVM's `computeKnownBitsFromContext`, its dominating conditions: `k` with what each branch
/// whose edge dominates the context says of `v`; nothing known when they disagree.
fn context(f: &Function, v: &Value, mut k: Known, depth: u32, cx: &Cx<'_>) -> Known {
    for &(b, br) in cx.branches.of(v).iter().rev().take(CONDITION_BUDGET) {
        if f.terminator(b) != Some(br) {
            continue;
        }
        let Op::CondBr(t, e) = f.inst(br).op else { continue };
        let cond = &f.inst(br).args[0];
        if edge_dominates(cx.dt, b, t, cx.block) {
            from_cond(f, v, cond, false, depth, &mut k);
        }
        if edge_dominates(cx.dt, b, e, cx.block) {
            from_cond(f, v, cond, true, depth, &mut k);
        }
    }
    if k.zero & k.one != 0 {
        return Known::unknown(k.w);
    }
    k
}

/// LLVM's `computeKnownBitsFromCond`: what `cond` (or, `invert`ed, its negation) holding says
/// of `v`, added to `k`.
fn from_cond(f: &Function, v: &Value, cond: &Value, invert: bool, depth: u32, k: &mut Known) {
    let Value::Inst(c) = cond else { return };
    let inst = f.inst(*c);
    // a logical and / or
    let logical = match &inst.op {
        Op::Bin(BinOp::And, _) if inst.ty == Type::I1 => Some(true),
        Op::Bin(BinOp::Or, _) if inst.ty == Type::I1 => Some(false),
        Op::Select(_) if inst.ty == Type::I1 && matches!(inst.args[2].as_const().and_then(fold::int), Some((1, 0))) => Some(true),
        Op::Select(_) if inst.ty == Type::I1 && matches!(inst.args[1].as_const().and_then(fold::int), Some((1, 1))) => Some(false),
        _ => None,
    };
    if depth < MAX_DEPTH
        && let Some(and) = logical
    {
        let (a, b) = match inst.op {
            Op::Select(_) if and => (&inst.args[0], &inst.args[1]),
            Op::Select(_) => (&inst.args[0], &inst.args[2]),
            _ => (&inst.args[0], &inst.args[1]),
        };
        let (mut k2, mut k3) = (Known::unknown(k.w), Known::unknown(k.w));
        from_cond(f, v, a, invert, depth + 1, &mut k2);
        from_cond(f, v, b, invert, depth + 1, &mut k3);
        let both = if invert { !and } else { and };
        let m = if both { Known { w: k.w, zero: k2.zero | k3.zero, one: k2.one | k3.one } } else { k2.meet(&k3) };
        k.zero |= m.zero;
        k.one |= m.one;
        return;
    }
    match &inst.op {
        Op::ICmp(pred, _) => {
            let pred = if invert { pred.inverse() } else { *pred };
            let (l, r) = (&inst.args[0], &inst.args[1]);
            // icmp pred (trunc v), C
            if let Value::Inst(t) = l
                && let Op::Cast(CastOp::Trunc, fl) = f.inst(*t).op
                && f.inst(*t).args[0] == *v
                && let Some(tw) = width(f, l)
            {
                let mut d = Known::unknown(tw);
                from_cmp(f, l, pred, l, r, &mut d);
                k.zero |= d.zero | if fl.int.nuw { mask(k.w) & !mask(tw) } else { 0 };
                k.one |= d.one;
                return;
            }
            from_cmp(f, v, pred, l, r, k);
        }
        Op::Cast(CastOp::Trunc, fl) if inst.args[0] == *v && inst.ty == Type::I1 => {
            if invert {
                k.zero |= 1;
            } else {
                k.one |= 1;
            }
            if fl.int.nuw {
                k.zero |= mask(k.w) & !1;
            }
        }
        Op::Bin(BinOp::Xor, _) if depth < MAX_DEPTH && inst.args[1].as_const().and_then(fold::int).is_some_and(|(w, x)| x == mask(w)) => {
            from_cond(f, v, &inst.args[0], !invert, depth + 1, k);
        }
        _ => {}
    }
}

/// LLVM's `computeKnownBitsFromCmp`: what `l pred r` (`r` a constant) says of `v`.
fn from_cmp(f: &Function, v: &Value, pred: IPred, l: &Value, r: &Value, k: &mut Known) {
    let Some((cw, c)) = r.as_const().and_then(fold::int) else { return };
    let w = k.w;
    if cw != w && *l == *v {
        return;
    }
    let m = mask(w);
    // l as `op v, y` (either way round when `commutes`): y
    let other = |op: BinOp, commutes: bool| -> Option<Value> {
        let Value::Inst(i) = l else { return None };
        let inst = f.inst(*i);
        let Op::Bin(o, _) = inst.op else { return None };
        if o != op {
            return None;
        }
        if inst.args[0] == *v {
            Some(inst.args[1].clone())
        } else if commutes && inst.args[1] == *v {
            Some(inst.args[0].clone())
        } else {
            None
        }
    };
    let flags = |op: BinOp| match l {
        Value::Inst(i) => match f.inst(*i).op {
            Op::Bin(o, fl) if o == op => Some(fl),
            _ => None,
        },
        _ => None,
    };
    let int = |x: &Value| x.as_const().and_then(fold::int).map(|(_, x)| x);
    match pred {
        IPred::Eq => {
            if *l == *v {
                k.zero |= !c & m;
                k.one |= c;
            } else if let Some(y) = other(BinOp::And, true) {
                k.one |= c;
                if let Some(mk) = int(&y) {
                    k.zero |= !c & mk & m;
                }
            } else if let Some(y) = other(BinOp::Or, true) {
                k.zero |= !c & m;
                if let Some(mk) = int(&y) {
                    k.one |= c & !mk & m;
                }
            } else if let Some(s) = other(BinOp::Shl, false).as_ref().and_then(int)
                && s < u128::from(w)
            {
                k.zero |= (!c & m) >> s;
                k.one |= c >> s;
            } else if let Some(s) = other(BinOp::LShr, false).or_else(|| other(BinOp::AShr, false)).as_ref().and_then(int)
                && s < u128::from(w)
            {
                k.zero |= ((!c & m) << s) & m;
                k.one |= (c << s) & m;
            }
        }
        IPred::Ne => {
            if c == 0
                && let Some(b) = other(BinOp::And, false).as_ref().and_then(int)
                && b.is_power_of_two()
            {
                k.one |= b;
            }
        }
        _ => {
            let offset = if *l == *v {
                Some(None)
            } else if let Some(o) = other(BinOp::Add, false).as_ref().and_then(int) {
                Some(Some(o))
            } else if flags(BinOp::Or).is_some_and(|fl| fl.int.disjoint)
                && let Some(o) = other(BinOp::Or, false).as_ref().and_then(int)
            {
                Some(Some(o))
            } else {
                None
            };
            if let Some(off) = offset {
                let mut range = Range::allowed_icmp(pred, &Range::single(w, c));
                if let Some(o) = off {
                    range = range.sub(&Range::single(w, o));
                }
                if !range.is_empty() {
                    let (lo, hi) = (range.umin(), range.umax());
                    let diff = lo ^ hi;
                    let low = if diff == 0 { 0 } else { mask(128 - diff.leading_zeros()) };
                    k.zero |= !lo & m & !low;
                    k.one |= lo & !low;
                }
            }
            let high_of = |n: u32| m & !(m >> n.min(w));
            let lead_ones = |x: u128| ((!x & m) << (128 - w)).leading_zeros().min(w);
            let lead_zeros = |x: u128| (x << (128 - w)).leading_zeros().min(w);
            if matches!(pred, IPred::Ugt | IPred::Uge) && (other(BinOp::And, true).is_some() || (flags(BinOp::Sub).is_some_and(|fl| fl.int.nuw) && other(BinOp::Sub, false).is_some())) {
                let x = c.wrapping_add(u128::from(pred == IPred::Ugt)) & m;
                k.one |= high_of(lead_ones(x));
            }
            if matches!(pred, IPred::Ult | IPred::Ule) && (other(BinOp::Or, true).is_some() || (flags(BinOp::Add).is_some_and(|fl| fl.int.nuw) && other(BinOp::Add, true).is_some())) {
                let x = c.wrapping_sub(u128::from(pred == IPred::Ult)) & m;
                k.zero |= high_of(lead_zeros(x));
            }
        }
    }
}

/// The top `n` bits of a `w`-bit integer.
fn high(w: u32, n: u32) -> u128 {
    mask(w) & !(mask(w) >> n.min(w))
}

/// How many top bits of `v`, an integer, are known to equal its sign bit (LLVM's
/// `ComputeNumSignBits`, for scalar integer instructions): at least 1.
pub(super) fn sign_bits(f: &Function, v: &Value, depth: u32) -> u32 {
    if is_vector(f, v) {
        return 1;
    }
    sign_bits_any(f, v, depth)
}

/// [`sign_bits`] of an integer or of every element of a vector of integers.
pub(super) fn sign_bits_elems(f: &Function, v: &Value, depth: u32) -> u32 {
    sign_bits_any(f, v, depth)
}

fn sign_bits_any(f: &Function, v: &Value, depth: u32) -> u32 {
    let Some(w) = width(f, v) else { return 1 };
    if w > 128 {
        return 1;
    }
    if depth >= MAX_DEPTH {
        return 1;
    }
    // of a constant vector, the fewest of its elements'
    if let Some(c) = v.as_const()
        && let Some(xs) = const_elems(c)
    {
        return xs.iter().map(|&x| Known::constant(w, x).sign_bits()).min().unwrap_or(1);
    }
    let mut first = 1;
    if let Value::Inst(i) = v {
        let inst = f.inst(*i);
        let s = |k: usize| sign_bits_any(f, &inst.args[k], depth + 1);
        let c = |k: usize| uniform(&inst.args[k]);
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
                            sign_bits_any(f, &f.inst(d).args[0], depth + 1) + (w - xw)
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
                        let k = known_any(f, &inst.args[0], depth + 1, None);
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
                        let k = known_any(f, &inst.args[1], depth + 1, None);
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
                    t = t.min(sign_bits_any(f, a, depth + 1));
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
    first.max(known_any(f, v, depth, None).sign_bits())
}

/// Whether `v` is a power of two (or zero, with `or_zero`) (LLVM's `isKnownToBeAPowerOfTwo`, the
/// part of it there is: constants, `shl 1, X`, `lshr signmask, X`, extensions and truncations,
/// shifts that keep the bit, exact divisions, products, masks, selects).
pub(super) fn power_of_two(f: &Function, v: &Value, or_zero: bool, depth: u32) -> bool {
    let one = |c: &crate::ir::Constant| fold::int(c).is_some_and(|(_, x)| x.is_power_of_two() || (or_zero && x == 0));
    if let Some(c) = v.as_const() {
        return match &c.kind {
            crate::ir::ConstKind::Splat(e) => one(e),
            crate::ir::ConstKind::Aggregate(es) if matches!(c.ty, Type::Vector { .. }) => es.iter().all(one),
            _ => one(c),
        };
    }
    if or_zero && f.value_type(v).scalar() == &Type::I1 {
        return true;
    }
    let Value::Inst(i) = v else { return false };
    let inst = f.inst(*i);
    let int = |k: usize| inst.args.get(k).and_then(Value::as_const).and_then(fold::int);
    if let Op::Bin(BinOp::Shl, _) = inst.op
        && int(0).is_some_and(|(_, x)| x == 1)
    {
        return true;
    }
    if let Op::Bin(BinOp::LShr, _) = inst.op
        && int(0).is_some_and(|(w, x)| x == 1u128 << (w - 1))
    {
        return true;
    }
    if depth >= MAX_DEPTH {
        return false;
    }
    let rec = |k: usize, z: bool| power_of_two(f, &inst.args[k], z, depth + 1);
    match &inst.op {
        Op::Cast(CastOp::ZExt, _) => rec(0, or_zero),
        Op::Cast(CastOp::Trunc, _) => or_zero && rec(0, or_zero),
        Op::Bin(BinOp::Shl, fl) if or_zero || fl.int.nuw || fl.int.nsw => rec(0, or_zero),
        Op::Bin(BinOp::LShr, fl) if or_zero || fl.int.exact => rec(0, or_zero),
        Op::Bin(BinOp::UDiv, fl) if fl.int.exact => rec(0, or_zero),
        Op::Bin(BinOp::Mul, _) if or_zero => rec(1, true) && rec(0, true),
        Op::Bin(BinOp::And, _) if or_zero => rec(1, true) || rec(0, true),
        Op::Select(_) => rec(1, or_zero) && rec(2, or_zero),
        _ => false,
    }
}
