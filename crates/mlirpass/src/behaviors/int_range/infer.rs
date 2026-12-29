//! 各种整数运算的范围推导（MLIR `InferIntRangeCommon.cpp`）。

use mlirformat::dialects::arith::IntegerOverflowFlags;
use alloc::vec::Vec;

use mlirformat::ApInt;

use super::{low_bits, sge, sgt, sle, slt, uge, ugt, ule, ult, ConstantIntRanges, INDEX_MAX_WIDTH, INDEX_MIN_WIDTH};

/// index op 要求 32 位、64 位两种结果的哪些界一致（上游 `intrange::CmpMode`）
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum CmpMode {
    Both,
    Signed,
    Unsigned,
}

/// 比较谓词（与 `arith.cmpi` / `index.cmp` 同序）
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum CmpPred {
    Eq,
    Ne,
    Slt,
    Sle,
    Sgt,
    Sge,
    Ult,
    Ule,
    Ugt,
    Uge,
}

fn uadd_sat(a: ApInt, b: ApInt) -> ApInt {
    let (r, ov) = a.uadd_ov(b);
    if ov { ApInt::all_ones(a.width) } else { r }
}
fn sadd_sat(a: ApInt, b: ApInt) -> ApInt {
    let (r, ov) = a.sadd_ov(b);
    if !ov {
        r
    } else if a.is_negative() {
        ApInt::signed_min(a.width)
    } else {
        ApInt::signed_max(a.width)
    }
}
fn usub_sat(a: ApInt, b: ApInt) -> ApInt {
    let (r, ov) = a.usub_ov(b);
    if ov { ApInt::zero(a.width) } else { r }
}
fn ssub_sat(a: ApInt, b: ApInt) -> ApInt {
    let (r, ov) = a.ssub_ov(b);
    if !ov {
        r
    } else if a.is_negative() {
        ApInt::signed_min(a.width)
    } else {
        ApInt::signed_max(a.width)
    }
}
fn umul_sat(a: ApInt, b: ApInt) -> ApInt {
    let (r, ov) = a.umul_ov(b);
    if ov { ApInt::all_ones(a.width) } else { r }
}
fn smul_sat(a: ApInt, b: ApInt) -> ApInt {
    let (r, ov) = a.smul_ov(b);
    if !ov {
        r
    } else if a.is_negative() != b.is_negative() {
        ApInt::signed_min(a.width)
    } else {
        ApInt::signed_max(a.width)
    }
}
/// 移位量（不小于位宽时 `None`）
fn amount(r: ApInt, w: u32) -> Option<u32> {
    let k = r.unsigned();
    (k < u128::from(w)).then_some(k as u32)
}
fn ushl_ov(l: ApInt, r: ApInt) -> (ApInt, bool) {
    match amount(r, l.width) {
        Some(k) => {
            let x = l.shl(k);
            (x, x.lshr(k) != l)
        }
        None => (ApInt::zero(l.width), true),
    }
}
fn sshl_ov(l: ApInt, r: ApInt) -> (ApInt, bool) {
    match amount(r, l.width) {
        Some(k) => {
            let x = l.shl(k);
            (x, x.ashr(k) != l)
        }
        None => (ApInt::zero(l.width), true),
    }
}
fn ushl_sat(l: ApInt, r: ApInt) -> ApInt {
    let (x, ov) = ushl_ov(l, r);
    if ov { ApInt::all_ones(l.width) } else { x }
}
fn sshl_sat(l: ApInt, r: ApInt) -> ApInt {
    let (x, ov) = sshl_ov(l, r);
    if !ov {
        x
    } else if l.is_negative() {
        ApInt::signed_min(l.width)
    } else {
        ApInt::signed_max(l.width)
    }
}

/// 两端分别算（上游 `computeBoundsBy`）
fn bounds_by(op: impl Fn(ApInt, ApInt) -> Option<ApInt>, min_l: ApInt, min_r: ApInt, max_l: ApInt, max_r: ApInt, signed: bool) -> ConstantIntRanges {
    match (op(min_l, min_r), op(max_l, max_r)) {
        (Some(a), Some(b)) => ConstantIntRanges::range(a, b, signed),
        _ => ConstantIntRanges::max_range(min_l.width),
    }
}

/// 各组合取最小最大（上游 `minMaxBy`）
fn min_max_by(op: impl Fn(ApInt, ApInt) -> Option<ApInt>, lhs: &[ApInt], rhs: &[ApInt], signed: bool) -> ConstantIntRanges {
    let w = lhs[0].width;
    let mut min = if signed { ApInt::signed_max(w) } else { ApInt::all_ones(w) };
    let mut max = if signed { ApInt::signed_min(w) } else { ApInt::zero(w) };
    for &l in lhs {
        for &r in rhs {
            let Some(x) = op(l, r) else { return ConstantIntRanges::max_range(w) };
            if if signed { slt(x, min) } else { ult(x, min) } {
                min = x;
            }
            if if signed { sgt(x, max) } else { ugt(x, max) } {
                max = x;
            }
        }
    }
    ConstantIntRanges::range(min, max, signed)
}

impl ConstantIntRanges {
    /// index op：按 64 位与 32 位各推一次，两者不一致时并上 32 位的结果（上游 `inferIndexOp`）
    pub(crate) fn index_op(f: impl Fn(&[ConstantIntRanges]) -> ConstantIntRanges, args: &[ConstantIntRanges], mode: CmpMode) -> ConstantIntRanges {
        let sixty_four = f(args);
        let truncated: Vec<ConstantIntRanges> = args.iter().map(|r| r.trunc(INDEX_MIN_WIDTH)).collect();
        let thirty_two = f(&truncated);
        let as64 = thirty_two.ext(INDEX_MAX_WIDTH);
        let as32 = sixty_four.trunc(INDEX_MIN_WIDTH);
        let equal = match mode {
            CmpMode::Both => thirty_two == as32,
            CmpMode::Signed => thirty_two.smin == as32.smin && thirty_two.smax == as32.smax,
            CmpMode::Unsigned => thirty_two.umin == as32.umin && thirty_two.umax == as32.umax,
        };
        if equal { sixty_four } else { sixty_four.union(&as64) }
    }

    pub fn add(a: &[ConstantIntRanges], f: IntegerOverflowFlags) -> ConstantIntRanges {
        let (l, r) = (a[0], a[1]);
        let nuw = f.contains(IntegerOverflowFlags::nuw);
        let nsw = f.contains(IntegerOverflowFlags::nsw);
        let u = bounds_by(
            |x, y| {
                if nuw {
                    return Some(uadd_sat(x, y));
                }
                let (z, ov) = x.uadd_ov(y);
                (!ov).then_some(z)
            },
            l.umin,
            r.umin,
            l.umax,
            r.umax,
            false,
        );
        let s = bounds_by(
            |x, y| {
                if nsw {
                    return Some(sadd_sat(x, y));
                }
                let (z, ov) = x.sadd_ov(y);
                (!ov).then_some(z)
            },
            l.smin,
            r.smin,
            l.smax,
            r.smax,
            true,
        );
        u.intersection(&s)
    }

    pub fn sub(a: &[ConstantIntRanges], f: IntegerOverflowFlags) -> ConstantIntRanges {
        let (l, r) = (a[0], a[1]);
        let nuw = f.contains(IntegerOverflowFlags::nuw);
        let nsw = f.contains(IntegerOverflowFlags::nsw);
        let u = bounds_by(
            |x, y| {
                if nuw {
                    return Some(usub_sat(x, y));
                }
                let (z, ov) = x.usub_ov(y);
                (!ov).then_some(z)
            },
            l.umin,
            r.umax,
            l.umax,
            r.umin,
            false,
        );
        let s = bounds_by(
            |x, y| {
                if nsw {
                    return Some(ssub_sat(x, y));
                }
                let (z, ov) = x.ssub_ov(y);
                (!ov).then_some(z)
            },
            l.smin,
            r.smax,
            l.smax,
            r.smin,
            true,
        );
        u.intersection(&s)
    }

    pub fn mul(a: &[ConstantIntRanges], f: IntegerOverflowFlags) -> ConstantIntRanges {
        let (l, r) = (a[0], a[1]);
        let nuw = f.contains(IntegerOverflowFlags::nuw);
        let nsw = f.contains(IntegerOverflowFlags::nsw);
        let u = min_max_by(
            |x, y| {
                if nuw {
                    return Some(umul_sat(x, y));
                }
                let (z, ov) = x.umul_ov(y);
                (!ov).then_some(z)
            },
            &[l.umin, l.umax],
            &[r.umin, r.umax],
            false,
        );
        let s = min_max_by(
            |x, y| {
                if nsw {
                    return Some(smul_sat(x, y));
                }
                let (z, ov) = x.smul_ov(y);
                (!ov).then_some(z)
            },
            &[l.smin, l.smax],
            &[r.smin, r.smax],
            true,
        );
        u.intersection(&s)
    }

    fn div_u_range(l: &ConstantIntRanges, r: &ConstantIntRanges, fix: impl Fn(ApInt, ApInt, ApInt) -> Option<ApInt>) -> ConstantIntRanges {
        if !r.umin.is_zero() && !r.umax.is_zero() {
            return min_max_by(|a, b| fix(a, b, a.udiv(b)?), &[l.umin, l.umax], &[r.umin, r.umax], false);
        }
        let mut umin = ApInt::zero(r.umin.width);
        if uge(l.umin, r.umax) && !r.umax.is_zero()
            && let Some(q) = l.umin.udiv(r.umax)
        {
            umin = q;
        }
        ConstantIntRanges::from_unsigned(umin, l.umax)
    }

    pub fn div_u(a: &[ConstantIntRanges]) -> ConstantIntRanges {
        Self::div_u_range(&a[0], &a[1], |_, _, q| Some(q))
    }

    pub fn ceil_div_u(a: &[ConstantIntRanges]) -> ConstantIntRanges {
        Self::div_u_range(&a[0], &a[1], |l, r, q| {
            if l.urem(r).is_some_and(|x| !x.is_zero()) {
                let (c, ov) = q.uadd_ov(ApInt::new(q.width, 1));
                return (!ov).then_some(c);
            }
            Some(q)
        })
    }

    fn div_s_range(l: &ConstantIntRanges, r: &ConstantIntRanges, fix: impl Fn(ApInt, ApInt, ApInt) -> Option<ApInt>) -> ConstantIntRanges {
        let positive = !r.smin.is_negative() && !r.smin.is_zero();
        if positive || r.smax.is_negative() {
            return min_max_by(
                |a, b| {
                    let (q, ov) = a.sdiv_ov(b)?;
                    if ov { None } else { fix(a, b, q) }
                },
                &[l.smin, l.smax],
                &[r.smin, r.smax],
                true,
            );
        }
        ConstantIntRanges::max_range(r.smin.width)
    }

    pub fn div_s(a: &[ConstantIntRanges]) -> ConstantIntRanges {
        Self::div_s_range(&a[0], &a[1], |_, _, q| Some(q))
    }

    pub fn ceil_div_s(a: &[ConstantIntRanges]) -> ConstantIntRanges {
        let (l, r) = (a[0], a[1]);
        let fix = |x: ApInt, y: ApInt, q: ApInt| -> Option<ApInt> {
            if x.srem(y).is_some_and(|m| !m.is_zero()) && x.is_negative() == y.is_negative() {
                let (c, ov) = q.sadd_ov(ApInt::new(q.width, 1));
                return (!ov).then_some(c);
            }
            if x.is_signed_min() && sgt(y, ApInt::new(y.width, 1)) {
                return Some(q.neg());
            }
            Some(q)
        };
        let mut result = Self::div_s_range(&l, &r, fix);
        if l.smin.is_signed_min() && sgt(l.smax, l.smin) {
            let n = ConstantIntRanges::from_signed(l.smin.add(ApInt::new(l.smin.width, 1)), l.smax);
            result = result.union(&Self::div_s_range(&n, &r, fix));
        }
        result
    }

    pub fn floor_div_s(a: &[ConstantIntRanges]) -> ConstantIntRanges {
        Self::div_s_range(&a[0], &a[1], |x, y, q| {
            if x.srem(y).is_some_and(|m| !m.is_zero()) && x.is_negative() != y.is_negative() {
                let (c, ov) = q.ssub_ov(ApInt::new(q.width, 1));
                return (!ov).then_some(c);
            }
            Some(q)
        })
    }

    pub fn rem_s(a: &[ConstantIntRanges]) -> ConstantIntRanges {
        let (l, r) = (a[0], a[1]);
        let w = r.smax.width;
        let mut smin = ApInt::signed_min(w);
        let mut smax = ApInt::signed_max(w);
        let positive = |x: ApInt| !x.is_negative() && !x.is_zero();
        if positive(r.smin) || r.smax.is_negative() {
            let max_div = if positive(r.smin) { r.smax } else if r.smin.is_negative() { r.smin.neg() } else { r.smin };
            let zero = ApInt::zero(w);
            let max_pos = max_div.sub(ApInt::new(w, 1));
            let min_neg = max_pos.neg();
            smin = if l.smin.is_negative() { min_neg } else { zero };
            smax = if positive(l.smax) { max_pos } else { zero };
            if r.smin == r.smax && ult(l.smax.sub(l.smin), max_div)
                && let (Some(lo), Some(hi)) = (l.smin.srem(max_div), l.smax.srem(max_div))
                && sle(lo, hi)
            {
                smin = lo;
                smax = hi;
            }
        }
        ConstantIntRanges::from_signed(smin, smax)
    }

    pub fn rem_u(a: &[ConstantIntRanges]) -> ConstantIntRanges {
        let (l, r) = (a[0], a[1]);
        let w = r.umin.width;
        let mut umin = ApInt::zero(w);
        let m = r.umax.sub(ApInt::new(w, 1));
        let mut umax = if ult(m, l.umax) { m } else { l.umax };
        if !r.umin.is_zero() && r.umin == r.umax && ult(l.umax.sub(l.umin), r.umax)
            && let (Some(lo), Some(hi)) = (l.umin.urem(r.umax), l.umax.urem(r.umax))
            && ule(lo, hi)
        {
            umin = lo;
            umax = hi;
        }
        ConstantIntRanges::from_unsigned(umin, umax)
    }

    pub fn max_s(a: &[ConstantIntRanges]) -> ConstantIntRanges {
        let (l, r) = (a[0], a[1]);
        ConstantIntRanges::from_signed(if sgt(l.smin, r.smin) { l.smin } else { r.smin }, if sgt(l.smax, r.smax) { l.smax } else { r.smax })
    }

    pub fn max_u(a: &[ConstantIntRanges]) -> ConstantIntRanges {
        let (l, r) = (a[0], a[1]);
        ConstantIntRanges::from_unsigned(if ugt(l.umin, r.umin) { l.umin } else { r.umin }, if ugt(l.umax, r.umax) { l.umax } else { r.umax })
    }

    pub fn min_s(a: &[ConstantIntRanges]) -> ConstantIntRanges {
        let (l, r) = (a[0], a[1]);
        ConstantIntRanges::from_signed(if slt(l.smin, r.smin) { l.smin } else { r.smin }, if slt(l.smax, r.smax) { l.smax } else { r.smax })
    }

    pub fn min_u(a: &[ConstantIntRanges]) -> ConstantIntRanges {
        let (l, r) = (a[0], a[1]);
        ConstantIntRanges::from_unsigned(if ult(l.umin, r.umin) { l.umin } else { r.umin }, if ult(l.umax, r.umax) { l.umax } else { r.umax })
    }

    /// 上下界不同的那些低位都放开（上游 `widenBitwiseBounds`）
    fn widen_bitwise(&self) -> (ApInt, ApInt) {
        let w = self.umin.width;
        let differing = w - self.umin.xor(self.umax).count_leading_zeros();
        let mask = low_bits(w, differing);
        (self.umin.and(mask.not()), self.umax.or(mask))
    }

    pub fn and(a: &[ConstantIntRanges]) -> ConstantIntRanges {
        let (lz, lo) = a[0].widen_bitwise();
        let (rz, ro) = a[1].widen_bitwise();
        min_max_by(|x, y| Some(x.and(y)), &[lz, lo], &[rz, ro], false)
    }

    pub fn or(a: &[ConstantIntRanges]) -> ConstantIntRanges {
        let (lz, lo) = a[0].widen_bitwise();
        let (rz, ro) = a[1].widen_bitwise();
        min_max_by(|x, y| Some(x.or(y)), &[lz, lo], &[rz, ro], false)
    }

    fn varying_bits(&self) -> ApInt {
        let w = self.umin.width;
        low_bits(w, w - self.umin.xor(self.umax).count_leading_zeros())
    }

    pub fn xor(a: &[ConstantIntRanges]) -> ConstantIntRanges {
        let mask = a[0].varying_bits().or(a[1].varying_bits());
        let res = a[0].umin.xor(a[1].umin);
        ConstantIntRanges::from_unsigned(res.and(mask.not()), res.or(mask))
    }

    pub fn shl(a: &[ConstantIntRanges], f: IntegerOverflowFlags) -> ConstantIntRanges {
        let (l, r) = (a[0], a[1]);
        let nuw = f.contains(IntegerOverflowFlags::nuw);
        let nsw = f.contains(IntegerOverflowFlags::nsw);
        let u = min_max_by(
            |x, y| {
                if nuw {
                    return Some(ushl_sat(x, y));
                }
                let (z, ov) = ushl_ov(x, y);
                (!ov).then_some(z)
            },
            &[l.umin, l.umax],
            &[r.umin, r.umax],
            false,
        );
        let s = min_max_by(
            |x, y| {
                if nsw {
                    return Some(sshl_sat(x, y));
                }
                let (z, ov) = sshl_ov(x, y);
                (!ov).then_some(z)
            },
            &[l.smin, l.smax],
            &[r.umin, r.umax],
            true,
        );
        u.intersection(&s)
    }

    pub fn shr_s(a: &[ConstantIntRanges]) -> ConstantIntRanges {
        let (l, r) = (a[0], a[1]);
        min_max_by(|x, y| amount(y, y.width).map(|k| x.ashr(k)), &[l.smin, l.smax], &[r.umin, r.umax], true)
    }

    pub fn shr_u(a: &[ConstantIntRanges]) -> ConstantIntRanges {
        let (l, r) = (a[0], a[1]);
        min_max_by(|x, y| amount(y, y.width).map(|k| x.lshr(k)), &[l.umin, l.umax], &[r.umin, r.umax], false)
    }

    /// 比较一定成立 / 一定不成立（上游 `evaluatePred`）
    pub fn evaluate(pred: CmpPred, l: &ConstantIntRanges, r: &ConstantIntRanges) -> Option<bool> {
        if Self::statically_true(pred, l, r) {
            return Some(true);
        }
        if Self::statically_true(pred.invert(), l, r) {
            return Some(false);
        }
        None
    }

    fn statically_true(pred: CmpPred, l: &ConstantIntRanges, r: &ConstantIntRanges) -> bool {
        match pred {
            CmpPred::Sle => sle(l.smax, r.smin),
            CmpPred::Slt => slt(l.smax, r.smin),
            CmpPred::Ule => ule(l.umax, r.umin),
            CmpPred::Ult => ult(l.umax, r.umin),
            CmpPred::Sge => sge(l.smin, r.smax),
            CmpPred::Sgt => sgt(l.smin, r.smax),
            CmpPred::Uge => uge(l.umin, r.umax),
            CmpPred::Ugt => ugt(l.umin, r.umax),
            CmpPred::Eq => matches!((l.constant_value(), r.constant_value()), (Some(a), Some(b)) if a == b),
            CmpPred::Ne => {
                let sne = Self::statically_true(CmpPred::Slt, l, r) || Self::statically_true(CmpPred::Sgt, l, r);
                let une = Self::statically_true(CmpPred::Ult, l, r) || Self::statically_true(CmpPred::Ugt, l, r);
                sne && une
            }
        }
    }

    /// `i1` 的比较结果范围
    pub fn of_truth(t: Option<bool>) -> ConstantIntRanges {
        let (mut min, mut max) = (ApInt::zero(1), ApInt::all_ones(1));
        match t {
            Some(true) => min = max,
            Some(false) => max = min,
            None => {}
        }
        ConstantIntRanges::from_unsigned(min, max)
    }
}

impl ConstantIntRanges {
    /// 比较 `pred(l, r)` 成立时 `l`、`r` 各自不会超出的范围（只用对方的界）；收不紧为 `None`。
    /// 结果是约束，用时与值原来的范围取交（[`Self::intersection`]）
    pub fn narrow(pred: CmpPred, l: &ConstantIntRanges, r: &ConstantIntRanges) -> (Option<ConstantIntRanges>, Option<ConstantIntRanges>) {
        let w = l.width();
        let one = ApInt::new(w, 1);
        let (smin, smax, umax) = (ApInt::signed_min(w), ApInt::signed_max(w), ApInt::all_ones(w));
        let zero = ApInt::zero(w);
        let s = |lo: ApInt, hi: ApInt| Some(ConstantIntRanges::from_signed(lo, hi));
        let u = |lo: ApInt, hi: ApInt| Some(ConstantIntRanges::from_unsigned(lo, hi));
        match pred {
            CmpPred::Eq => (Some(*r), Some(*l)),
            CmpPred::Ne => (None, None),
            // l < r：l ≤ r.smax − 1，r ≥ l.smin + 1（对方已在极值时这条边走不到，不收紧）
            CmpPred::Slt => (if r.smax == smin { None } else { s(smin, r.smax.sub(one)) }, if l.smin == smax { None } else { s(l.smin.add(one), smax) }),
            CmpPred::Sle => (s(smin, r.smax), s(l.smin, smax)),
            CmpPred::Sgt => (if r.smin == smax { None } else { s(r.smin.add(one), smax) }, if l.smax == smin { None } else { s(smin, l.smax.sub(one)) }),
            CmpPred::Sge => (s(r.smin, smax), s(smin, l.smax)),
            CmpPred::Ult => (if r.umax.is_zero() { None } else { u(zero, r.umax.sub(one)) }, if l.umin == umax { None } else { u(l.umin.add(one), umax) }),
            CmpPred::Ule => (u(zero, r.umax), u(l.umin, umax)),
            CmpPred::Ugt => (if r.umin == umax { None } else { u(r.umin.add(one), umax) }, if l.umax.is_zero() { None } else { u(zero, l.umax.sub(one)) }),
            CmpPred::Uge => (u(r.umin, umax), u(zero, l.umax)),
        }
    }
}

impl CmpPred {
    /// 取反（比较不成立时的谓词）
    pub fn invert(self) -> Self {
        match self {
            Self::Eq => Self::Ne,
            Self::Ne => Self::Eq,
            Self::Slt => Self::Sge,
            Self::Sle => Self::Sgt,
            Self::Sgt => Self::Sle,
            Self::Sge => Self::Slt,
            Self::Ult => Self::Uge,
            Self::Ule => Self::Ugt,
            Self::Ugt => Self::Ule,
            Self::Uge => Self::Ult,
        }
    }
}
