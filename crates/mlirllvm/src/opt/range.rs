//! LLVM's `ConstantRange`: the integers of a width from `lo` up to (not with) `hi`, going round
//! past the largest; `lo == hi` is every value (both the largest) or none (both 0).
//!
//! Values are `u128`s holding the width's bits. Products are worked out on twice the width, so
//! `multiply` of more than 64 bits gives only what its one / minus one rules give.

use crate::ir::{BinOp, IPred};

/// Bits held, of `w`.
fn mask(w: u32) -> u128 {
    if w >= 128 { u128::MAX } else { (1u128 << w) - 1 }
}

/// `v` as a signed number of `w` bits.
fn sx(v: u128, w: u32) -> i128 {
    if w >= 128 {
        return v as i128;
    }
    let s = 128 - w;
    ((v << s) as i128) >> s
}

/// The value `w` bits hold of `v`.
fn tr(v: i128, w: u32) -> u128 {
    (v as u128) & mask(w)
}

fn smin_v(w: u32) -> u128 {
    1u128 << (w - 1)
}

fn smax_v(w: u32) -> u128 {
    smin_v(w) - 1
}

/// The bits `v` needs as unsigned (LLVM's `getActiveBits`).
fn active_bits(v: u128) -> u32 {
    128 - v.leading_zeros()
}

/// Leading zeros of `v` among `w` bits.
fn clz(v: u128, w: u32) -> u32 {
    v.leading_zeros() - (128 - w)
}

/// Leading ones of `v` among `w` bits.
fn clo(v: u128, w: u32) -> u32 {
    clz(!v & mask(w), w)
}

/// The bits `v` needs as signed (LLVM's `getSignificantBits`).
fn significant_bits(v: u128, w: u32) -> u32 {
    let sign = if sx(v, w) < 0 { clo(v, w) } else { clz(v, w) };
    w - sign + 1
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Range {
    w: u32,
    lo: u128,
    hi: u128,
}

/// Which of two ranges holding a result to keep when neither is exact.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Prefer {
    Smallest,
    Unsigned,
    Signed,
}

/// Known zero and one bits.
#[derive(Clone, Copy)]
struct Known {
    zero: u128,
    one: u128,
}

impl Range {
    pub fn new(w: u32, lo: u128, hi: u128) -> Range {
        Range { w, lo: lo & mask(w), hi: hi & mask(w) }
    }

    pub fn full(w: u32) -> Range {
        Range { w, lo: mask(w), hi: mask(w) }
    }

    pub fn empty(w: u32) -> Range {
        Range { w, lo: 0, hi: 0 }
    }

    pub fn single(w: u32, v: u128) -> Range {
        Range::new(w, v, v.wrapping_add(1))
    }

    /// `[lo, hi)`, every value when they are the same.
    pub fn non_empty(w: u32, lo: u128, hi: u128) -> Range {
        let r = Range::new(w, lo, hi);
        if r.lo == r.hi { Range::full(w) } else { r }
    }

    pub fn width(&self) -> u32 {
        self.w
    }

    pub fn lower(&self) -> u128 {
        self.lo
    }

    pub fn upper(&self) -> u128 {
        self.hi
    }

    fn m(&self) -> u128 {
        mask(self.w)
    }

    fn add_v(&self, a: u128, b: u128) -> u128 {
        a.wrapping_add(b) & self.m()
    }

    fn sub_v(&self, a: u128, b: u128) -> u128 {
        a.wrapping_sub(b) & self.m()
    }

    fn slt(&self, a: u128, b: u128) -> bool {
        sx(a, self.w) < sx(b, self.w)
    }

    fn is_neg(&self, v: u128) -> bool {
        sx(v, self.w) < 0
    }

    pub fn is_full(&self) -> bool {
        self.lo == self.hi && self.lo == self.m()
    }

    pub fn is_empty(&self) -> bool {
        self.lo == self.hi && self.lo == 0
    }

    pub fn is_wrapped(&self) -> bool {
        self.lo > self.hi && self.hi != 0
    }

    fn is_upper_wrapped(&self) -> bool {
        self.lo > self.hi
    }

    fn is_sign_wrapped(&self) -> bool {
        self.slt(self.hi, self.lo) && self.hi != smin_v(self.w)
    }

    fn is_upper_sign_wrapped(&self) -> bool {
        self.slt(self.hi, self.lo)
    }

    pub fn single_element(&self) -> Option<u128> {
        (self.hi == self.add_v(self.lo, 1)).then_some(self.lo)
    }

    pub fn single_missing(&self) -> Option<u128> {
        (self.lo == self.add_v(self.hi, 1)).then_some(self.hi)
    }

    fn size_smaller(&self, o: &Range) -> bool {
        if self.is_full() {
            return false;
        }
        if o.is_full() {
            return true;
        }
        self.sub_v(self.hi, self.lo) < self.sub_v(o.hi, o.lo)
    }

    /// Whether it has more than `n` values.
    pub fn size_larger_than(&self, n: u64) -> bool {
        if self.is_full() {
            return n == 0 || self.m() > u128::from(n) - 1;
        }
        self.sub_v(self.hi, self.lo) > u128::from(n)
    }

    pub fn all_negative(&self) -> bool {
        if self.is_empty() {
            return true;
        }
        if self.is_full() {
            return false;
        }
        !self.is_upper_sign_wrapped() && sx(self.hi, self.w) <= 0
    }

    pub fn all_non_negative(&self) -> bool {
        !self.is_sign_wrapped() && !self.is_neg(self.lo)
    }

    pub fn umax(&self) -> u128 {
        if self.is_full() || self.is_upper_wrapped() { self.m() } else { self.sub_v(self.hi, 1) }
    }

    pub fn umin(&self) -> u128 {
        if self.is_full() || self.is_wrapped() { 0 } else { self.lo }
    }

    pub fn smax(&self) -> u128 {
        if self.is_full() || self.is_upper_sign_wrapped() { smax_v(self.w) } else { self.sub_v(self.hi, 1) }
    }

    pub fn smin(&self) -> u128 {
        if self.is_full() || self.is_sign_wrapped() { smin_v(self.w) } else { self.lo }
    }

    pub fn contains_value(&self, v: u128) -> bool {
        if self.lo == self.hi {
            return self.is_full();
        }
        if !self.is_upper_wrapped() { self.lo <= v && v < self.hi } else { self.lo <= v || v < self.hi }
    }

    pub fn contains(&self, o: &Range) -> bool {
        if self.is_full() || o.is_empty() {
            return true;
        }
        if self.is_empty() || o.is_full() {
            return false;
        }
        if !self.is_upper_wrapped() {
            if o.is_upper_wrapped() {
                return false;
            }
            return self.lo <= o.lo && o.hi <= self.hi;
        }
        if !o.is_upper_wrapped() {
            return o.hi <= self.hi || self.lo <= o.lo;
        }
        o.hi <= self.hi && self.lo <= o.lo
    }

    pub fn active_bits(&self) -> u32 {
        if self.is_empty() { 0 } else { active_bits(self.umax()) }
    }

    pub fn min_signed_bits(&self) -> u32 {
        if self.is_empty() {
            return 0;
        }
        significant_bits(self.smin(), self.w).max(significant_bits(self.smax(), self.w))
    }

    pub fn inverse(&self) -> Range {
        if self.is_full() {
            return Range::empty(self.w);
        }
        if self.is_empty() {
            return Range::full(self.w);
        }
        Range { w: self.w, lo: self.hi, hi: self.lo }
    }

    fn preferred(a: Range, b: Range, p: Prefer) -> Range {
        match p {
            Prefer::Unsigned if !a.is_wrapped() && b.is_wrapped() => return a,
            Prefer::Unsigned if a.is_wrapped() && !b.is_wrapped() => return b,
            Prefer::Signed if !a.is_sign_wrapped() && b.is_sign_wrapped() => return a,
            Prefer::Signed if a.is_sign_wrapped() && !b.is_sign_wrapped() => return b,
            _ => {}
        }
        if a.size_smaller(&b) { a } else { b }
    }

    pub fn intersect(&self, cr: &Range) -> Range {
        self.intersect_with(cr, Prefer::Smallest)
    }

    pub fn intersect_with(&self, cr: &Range, p: Prefer) -> Range {
        let w = self.w;
        let r = |lo, hi| Range { w, lo, hi };
        if self.is_empty() || cr.is_full() {
            return *self;
        }
        if cr.is_empty() || self.is_full() {
            return *cr;
        }
        if !self.is_upper_wrapped() && cr.is_upper_wrapped() {
            return cr.intersect_with(self, p);
        }
        let (lo, hi) = (self.lo, self.hi);
        if !self.is_upper_wrapped() && !cr.is_upper_wrapped() {
            if lo < cr.lo {
                if hi <= cr.lo {
                    return Range::empty(w);
                }
                if hi < cr.hi {
                    return r(cr.lo, hi);
                }
                return *cr;
            }
            if hi < cr.hi {
                return *self;
            }
            if lo < cr.hi {
                return r(lo, cr.hi);
            }
            return Range::empty(w);
        }
        if self.is_upper_wrapped() && !cr.is_upper_wrapped() {
            if cr.lo < hi {
                if cr.hi < hi {
                    return *cr;
                }
                if cr.hi <= lo {
                    return r(cr.lo, hi);
                }
                return Range::preferred(*self, *cr, p);
            }
            if cr.lo < lo {
                if cr.hi <= lo {
                    return Range::empty(w);
                }
                return r(lo, cr.hi);
            }
            return *cr;
        }
        if cr.hi < hi {
            if cr.lo < hi {
                return Range::preferred(*self, *cr, p);
            }
            if cr.lo < lo {
                return r(lo, cr.hi);
            }
            return *cr;
        }
        if cr.hi <= lo {
            if cr.lo < lo {
                return *self;
            }
            return r(cr.lo, hi);
        }
        Range::preferred(*self, *cr, p)
    }

    pub fn union(&self, cr: &Range) -> Range {
        self.union_with(cr, Prefer::Smallest)
    }

    pub fn union_with(&self, cr: &Range, p: Prefer) -> Range {
        let w = self.w;
        let r = |lo, hi| Range { w, lo, hi };
        if self.is_full() || cr.is_empty() {
            return *self;
        }
        if cr.is_full() || self.is_empty() {
            return *cr;
        }
        if !self.is_upper_wrapped() && cr.is_upper_wrapped() {
            return cr.union_with(self, p);
        }
        let (lo, hi) = (self.lo, self.hi);
        if !self.is_upper_wrapped() && !cr.is_upper_wrapped() {
            if cr.hi < lo || hi < cr.lo {
                return Range::preferred(r(lo, cr.hi), r(cr.lo, hi), p);
            }
            let l = if cr.lo < lo { cr.lo } else { lo };
            let u = if self.sub_v(cr.hi, 1) > self.sub_v(hi, 1) { cr.hi } else { hi };
            if l == 0 && u == 0 {
                return Range::full(w);
            }
            return r(l, u);
        }
        if !cr.is_upper_wrapped() {
            if cr.hi <= hi || cr.lo >= lo {
                return *self;
            }
            if cr.lo <= hi && lo <= cr.hi {
                return Range::full(w);
            }
            if hi < cr.lo && cr.hi < lo {
                return Range::preferred(r(lo, cr.hi), r(cr.lo, hi), p);
            }
            if hi < cr.lo && lo <= cr.hi {
                return r(cr.lo, hi);
            }
            return r(lo, cr.hi);
        }
        if cr.lo <= hi || lo <= cr.hi {
            return Range::full(w);
        }
        let l = if cr.lo < lo { cr.lo } else { lo };
        let u = if cr.hi > hi { cr.hi } else { hi };
        r(l, u)
    }

    pub fn exact_intersect(&self, cr: &Range) -> Option<Range> {
        let r = self.intersect(cr);
        (r == self.inverse().union(&cr.inverse()).inverse()).then_some(r)
    }

    pub fn exact_union(&self, cr: &Range) -> Option<Range> {
        let r = self.union(cr);
        (r == self.inverse().intersect(&cr.inverse()).inverse()).then_some(r)
    }

    /// What `x pred y` allows of `x`, `y` in `cr` (LLVM's `makeAllowedICmpRegion`).
    pub fn allowed_icmp(pred: IPred, cr: &Range) -> Range {
        if cr.is_empty() {
            return *cr;
        }
        let w = cr.w;
        let m = mask(w);
        match pred {
            IPred::Eq => *cr,
            IPred::Ne => match cr.single_element() {
                Some(_) => Range { w, lo: cr.hi, hi: cr.lo },
                None => Range::full(w),
            },
            IPred::Ult => {
                let u = cr.umax();
                if u == 0 { Range::empty(w) } else { Range::new(w, 0, u) }
            }
            IPred::Slt => {
                let s = cr.smax();
                if s == smin_v(w) { Range::empty(w) } else { Range::new(w, smin_v(w), s) }
            }
            IPred::Ule => Range::non_empty(w, 0, cr.umax().wrapping_add(1)),
            IPred::Sle => Range::non_empty(w, smin_v(w), cr.smax().wrapping_add(1)),
            IPred::Ugt => {
                let u = cr.umin();
                if u == m { Range::empty(w) } else { Range::new(w, u + 1, 0) }
            }
            IPred::Sgt => {
                let s = cr.smin();
                if s == smax_v(w) { Range::empty(w) } else { Range::new(w, s.wrapping_add(1), smin_v(w)) }
            }
            IPred::Uge => Range::non_empty(w, cr.umin(), 0),
            IPred::Sge => Range::non_empty(w, cr.smin(), smin_v(w)),
        }
    }

    /// The values `x` with `x pred c` (LLVM's `makeExactICmpRegion`).
    pub fn exact_icmp(pred: IPred, w: u32, c: u128) -> Range {
        Range::allowed_icmp(pred, &Range::single(w, c))
    }

    /// `pred` and `rhs` with `x pred rhs` exactly when `x` is in the range, if there are (LLVM's
    /// `getEquivalentICmp` without an offset).
    pub fn equivalent_icmp(&self) -> Option<(IPred, u128)> {
        let w = self.w;
        if self.is_full() || self.is_empty() {
            return Some((if self.is_empty() { IPred::Ult } else { IPred::Uge }, 0));
        }
        if let Some(v) = self.single_element() {
            return Some((IPred::Eq, v));
        }
        if let Some(v) = self.single_missing() {
            return Some((IPred::Ne, v));
        }
        if self.lo == smin_v(w) || self.lo == 0 {
            return Some((if self.lo == smin_v(w) { IPred::Slt } else { IPred::Ult }, self.hi));
        }
        if self.hi == smin_v(w) || self.hi == 0 {
            return Some((if self.hi == smin_v(w) { IPred::Sge } else { IPred::Uge }, self.lo));
        }
        None
    }

    /// Whether `x pred y` for every `x` of it and `y` of `o`.
    pub fn icmp(&self, pred: IPred, o: &Range) -> bool {
        if self.is_empty() || o.is_empty() {
            return true;
        }
        let w = self.w;
        let s = |v| sx(v, w);
        match pred {
            IPred::Eq => matches!((self.single_element(), o.single_element()), (Some(a), Some(b)) if a == b),
            IPred::Ne => self.inverse().contains(o),
            IPred::Ult => self.umax() < o.umin(),
            IPred::Ule => self.umax() <= o.umin(),
            IPred::Ugt => self.umin() > o.umax(),
            IPred::Uge => self.umin() >= o.umax(),
            IPred::Slt => s(self.smax()) < s(o.smin()),
            IPred::Sle => s(self.smax()) <= s(o.smin()),
            IPred::Sgt => s(self.smin()) > s(o.smax()),
            IPred::Sge => s(self.smin()) >= s(o.smax()),
        }
    }

    /// The `x` for which `x op y` cannot wrap for any `y` of `o` (LLVM's
    /// `makeGuaranteedNoWrapRegion`): `unsigned` for `nuw`, else `nsw`.
    pub fn no_wrap_region(op: BinOp, o: &Range, unsigned: bool) -> Range {
        let w = o.w;
        let m = mask(w);
        let smin = smin_v(w);
        match op {
            BinOp::Add => {
                if unsigned {
                    return Range::non_empty(w, 0, o.umax().wrapping_neg() & m);
                }
                let (a, b) = (o.smin(), o.smax());
                Range::non_empty(w, if o.is_neg(a) { smin.wrapping_sub(a) } else { smin }, if sx(b, w) > 0 { smin.wrapping_sub(b) } else { smin })
            }
            BinOp::Sub => {
                if unsigned {
                    return Range::non_empty(w, o.umax(), 0);
                }
                let (a, b) = (o.smin(), o.smax());
                Range::non_empty(w, if sx(b, w) > 0 { smin.wrapping_add(b) } else { smin }, if o.is_neg(a) { smin.wrapping_add(a) } else { smin })
            }
            BinOp::Mul => {
                if unsigned {
                    return mul_nuw_region(w, o.umax());
                }
                if let Some(c) = o.single_element() {
                    return mul_nsw_region(w, c);
                }
                mul_nsw_region(w, o.smin()).intersect(&mul_nsw_region(w, o.smax()))
            }
            BinOp::Shl => {
                let amt = o.intersect(&Range::new(w, 0, u128::from(w)));
                if amt.is_empty() {
                    return Range::full(w);
                }
                let s = amt.umax() as u32;
                if unsigned {
                    return Range::non_empty(w, 0, (m >> s).wrapping_add(1));
                }
                Range::non_empty(w, tr(sx(smin, w) >> s, w), tr(sx(smax_v(w), w) >> s, w).wrapping_add(1))
            }
            _ => Range::full(w),
        }
    }

    pub fn add(&self, o: &Range) -> Range {
        let w = self.w;
        if self.is_empty() || o.is_empty() {
            return Range::empty(w);
        }
        if self.is_full() || o.is_full() {
            return Range::full(w);
        }
        let l = self.add_v(self.lo, o.lo);
        let u = self.sub_v(self.add_v(self.hi, o.hi), 1);
        if l == u {
            return Range::full(w);
        }
        let x = Range { w, lo: l, hi: u };
        if x.size_smaller(self) || x.size_smaller(o) { Range::full(w) } else { x }
    }

    pub fn sub(&self, o: &Range) -> Range {
        let w = self.w;
        if self.is_empty() || o.is_empty() {
            return Range::empty(w);
        }
        if self.is_full() || o.is_full() {
            return Range::full(w);
        }
        let l = self.add_v(self.sub_v(self.lo, o.hi), 1);
        let u = self.sub_v(self.hi, o.lo);
        if l == u {
            return Range::full(w);
        }
        let x = Range { w, lo: l, hi: u };
        if x.size_smaller(self) || x.size_smaller(o) { Range::full(w) } else { x }
    }

    fn add_no_wrap(&self, o: &Range, nuw: bool, nsw: bool) -> Range {
        if self.is_empty() || o.is_empty() {
            return Range::empty(self.w);
        }
        if self.is_full() && o.is_full() {
            return Range::full(self.w);
        }
        let mut r = self.add(o);
        if nsw {
            r = r.intersect(&self.sadd_sat(o));
        }
        if nuw {
            r = r.intersect(&self.uadd_sat(o));
        }
        r
    }

    fn sub_no_wrap(&self, o: &Range, nuw: bool, nsw: bool) -> Range {
        if self.is_empty() || o.is_empty() {
            return Range::empty(self.w);
        }
        if self.is_full() && o.is_full() {
            return Range::full(self.w);
        }
        let mut r = self.sub(o);
        if nsw {
            r = r.intersect(&self.ssub_sat(o));
        }
        if nuw {
            if self.umax() < o.umin() {
                return Range::empty(self.w);
            }
            r = r.intersect(&self.usub_sat(o));
        }
        r
    }

    fn uadd_sat(&self, o: &Range) -> Range {
        if self.is_empty() || o.is_empty() {
            return Range::empty(self.w);
        }
        let sat = |a: u128, b: u128| a.checked_add(b).filter(|&s| s <= self.m()).unwrap_or(self.m());
        Range::non_empty(self.w, sat(self.umin(), o.umin()), sat(self.umax(), o.umax()).wrapping_add(1))
    }

    fn sadd_sat(&self, o: &Range) -> Range {
        if self.is_empty() || o.is_empty() {
            return Range::empty(self.w);
        }
        let w = self.w;
        let sat = |a: u128, b: u128| tr((sx(a, w).saturating_add(sx(b, w))).clamp(sx(smin_v(w), w), smax_v(w) as i128), w);
        Range::non_empty(w, sat(self.smin(), o.smin()), sat(self.smax(), o.smax()).wrapping_add(1))
    }

    fn usub_sat(&self, o: &Range) -> Range {
        if self.is_empty() || o.is_empty() {
            return Range::empty(self.w);
        }
        Range::non_empty(self.w, self.umin().saturating_sub(o.umax()), self.umax().saturating_sub(o.umin()).wrapping_add(1))
    }

    fn ssub_sat(&self, o: &Range) -> Range {
        if self.is_empty() || o.is_empty() {
            return Range::empty(self.w);
        }
        let w = self.w;
        let sat = |a: u128, b: u128| tr((sx(a, w).saturating_sub(sx(b, w))).clamp(sx(smin_v(w), w), smax_v(w) as i128), w);
        Range::non_empty(w, sat(self.smin(), o.smax()), sat(self.smax(), o.smin()).wrapping_add(1))
    }

    pub fn multiply(&self, o: &Range, nuw: bool, nsw: bool) -> Range {
        let w = self.w;
        let m = self.m();
        if self.is_empty() || o.is_empty() {
            return Range::empty(w);
        }
        for (a, b) in [(self, o), (o, self)] {
            if let Some(c) = a.single_element() {
                if c == 1 {
                    return *b;
                }
                if c == m {
                    return Range::single(w, 0).sub(b);
                }
            }
        }
        if w > 64 {
            return Range::full(w);
        }
        let w2 = 2 * w;
        let ur = if nuw {
            let Some(min) = self.umin().checked_mul(o.umin()).filter(|&p| p <= m) else { return Range::empty(w) };
            let max = self.umax().checked_mul(o.umax()).filter(|&p| p <= m).unwrap_or(m);
            Range::non_empty(w, min, max.wrapping_add(1))
        } else {
            Range::new(w2, self.umin() * o.umin(), (self.umax() * o.umax()).wrapping_add(1)).truncate(w, false, false)
        };
        if !nsw && !ur.is_upper_wrapped() && (!ur.is_neg(ur.hi) || ur.hi == smin_v(w)) {
            return ur;
        }
        let (a0, a1, b0, b1) = (sx(self.smin(), w), sx(self.smax(), w), sx(o.smin(), w), sx(o.smax(), w));
        let l = [a0 * b0, a0 * b1, a1 * b0, a1 * b1];
        let (mn, mx) = (*l.iter().min().expect("four"), *l.iter().max().expect("four"));
        let mut rs = Range::new(w2, tr(mn, w2), tr(mx, w2).wrapping_add(1));
        if nsw {
            rs = rs.intersect(&Range::new(w2, tr(sx(smin_v(w), w), w2), smin_v(w)));
        }
        let sr = rs.truncate(w, false, false);
        let mut r = if ur.size_smaller(&sr) { ur } else { sr };
        if nuw && nsw && !r.all_non_negative() && (sx(self.smin(), w) > 1 || sx(o.smin(), w) > 1) {
            r = r.intersect(&Range::non_empty(w, 0, smin_v(w)));
        }
        r
    }

    fn udiv(&self, o: &Range) -> Range {
        let w = self.w;
        if self.is_empty() || o.is_empty() || o.umax() == 0 {
            return Range::empty(w);
        }
        let lower = self.umin() / o.umax();
        let mut rmin = o.umin();
        if rmin == 0 {
            rmin = if o.hi == 1 { o.lo } else { 1 };
        }
        Range::non_empty(w, lower, (self.umax() / rmin).wrapping_add(1))
    }

    /// The non-negative and the negative values (LLVM's `splitPosNeg`): positive without 0.
    fn split(&self) -> (Range, Range) {
        let w = self.w;
        let pos = if w == 1 { Range::empty(w) } else { Range::new(w, 1, smin_v(w)) };
        (self.intersect(&pos), self.intersect(&Range::new(w, smin_v(w), 0)))
    }

    fn sdiv(&self, o: &Range) -> Range {
        let w = self.w;
        let smin = smin_v(w);
        let d = |a: u128, b: u128| tr(sx(a, w).wrapping_div(sx(b, w)), w);
        let one = |v: u128| v.wrapping_sub(1) & mask(w);
        let plus = |v: u128| v.wrapping_add(1) & mask(w);
        let (pl, nl) = self.split();
        let (pr, nr) = o.split();
        let mut pos = Range::empty(w);
        if !pl.is_empty() && !pr.is_empty() {
            pos = Range::new(w, d(pl.lo, one(pr.hi)), plus(d(one(pl.hi), pr.lo)));
        }
        if !nl.is_empty() && !nr.is_empty() {
            let lo = d(one(nl.hi), nr.lo);
            if nl.lo == smin && nr.hi == 0 {
                if nr.lo != mask(w) {
                    let adj = if o.lo == mask(w) { o.hi } else { one(nr.hi) };
                    pos = pos.union(&Range::new(w, lo, plus(d(nl.lo, one(adj)))));
                }
                if nl.hi != plus(smin) {
                    let adj = if self.hi == plus(smin) { self.lo } else { plus(nl.lo) };
                    pos = pos.union(&Range::new(w, lo, plus(d(adj, one(nr.hi)))));
                }
            } else {
                pos = pos.union(&Range::new(w, lo, plus(d(nl.lo, one(nr.hi)))));
            }
        }
        let mut negr = Range::empty(w);
        if !pl.is_empty() && !nr.is_empty() {
            negr = Range::new(w, d(one(pl.hi), one(nr.hi)), plus(d(pl.lo, nr.lo)));
        }
        if !nl.is_empty() && !pr.is_empty() {
            negr = negr.union(&Range::new(w, d(nl.lo, pr.lo), plus(d(one(nl.hi), one(pr.hi)))));
        }
        let mut r = negr.union_with(&pos, Prefer::Signed);
        if self.contains_value(0) && (!pr.is_empty() || !nr.is_empty()) {
            r = r.union(&Range::single(w, 0));
        }
        r
    }

    fn urem(&self, o: &Range) -> Range {
        let w = self.w;
        if self.is_empty() || o.is_empty() || o.umax() == 0 {
            return Range::empty(w);
        }
        if let Some(c) = o.single_element() {
            if c == 0 {
                return Range::empty(w);
            }
            if let Some(l) = self.single_element() {
                return Range::single(w, l % c);
            }
        }
        if self.umax() < o.umin() {
            return *self;
        }
        Range::non_empty(w, 0, self.umax().min(o.umax() - 1).wrapping_add(1))
    }

    fn srem(&self, o: &Range) -> Range {
        let w = self.w;
        if self.is_empty() || o.is_empty() {
            return Range::empty(w);
        }
        if let Some(c) = o.single_element() {
            if c == 0 {
                return Range::empty(w);
            }
            if let Some(l) = self.single_element() {
                return Range::single(w, tr(sx(l, w).wrapping_rem(sx(c, w)), w));
            }
        }
        let abs = o.abs(false);
        let (mut mn, mx) = (abs.umin(), abs.umax());
        if mx == 0 {
            return Range::empty(w);
        }
        if mn == 0 {
            mn = 1;
        }
        let (lmin, lmax) = (self.smin(), self.smax());
        let negv = |v: u128| v.wrapping_neg() & mask(w);
        if !self.is_neg(lmin) {
            if lmax < mn {
                return *self;
            }
            return Range::new(w, 0, lmax.min(mx - 1).wrapping_add(1));
        }
        if self.is_neg(lmax) {
            if lmin > negv(mn) {
                return *self;
            }
            return Range::new(w, lmin.max(negv(mx).wrapping_add(1) & mask(w)), 1);
        }
        let lower = lmin.max(negv(mx).wrapping_add(1) & mask(w));
        let upper = lmax.min(mx - 1).wrapping_add(1);
        Range::new(w, lower, upper)
    }

    pub fn abs(&self, int_min_poison: bool) -> Range {
        let w = self.w;
        if self.is_empty() {
            return Range::empty(w);
        }
        let negv = |v: u128| v.wrapping_neg() & mask(w);
        if self.is_sign_wrapped() {
            let lo = if sx(self.hi, w) > 0 || sx(self.lo, w) <= 0 { 0 } else { self.lo.min(negv(self.hi).wrapping_add(1) & mask(w)) };
            return Range::new(w, lo, if int_min_poison { smin_v(w) } else { smin_v(w) + 1 });
        }
        let (mut a, b) = (self.smin(), self.smax());
        if int_min_poison && a == smin_v(w) {
            if b == smin_v(w) {
                return Range::empty(w);
            }
            a += 1;
        }
        if !self.is_neg(a) {
            return Range::new(w, a, b.wrapping_add(1));
        }
        if self.is_neg(b) {
            return Range::new(w, negv(b), negv(a).wrapping_add(1));
        }
        Range::non_empty(w, 0, negv(a).max(b).wrapping_add(1))
    }

    pub fn umax_of(&self, o: &Range) -> Range {
        if self.is_empty() || o.is_empty() {
            return Range::empty(self.w);
        }
        let r = Range::non_empty(self.w, self.umin().max(o.umin()), self.umax().max(o.umax()).wrapping_add(1));
        if self.is_wrapped() || o.is_wrapped() { r.intersect_with(&self.union_with(o, Prefer::Unsigned), Prefer::Unsigned) } else { r }
    }

    pub fn umin_of(&self, o: &Range) -> Range {
        if self.is_empty() || o.is_empty() {
            return Range::empty(self.w);
        }
        let r = Range::non_empty(self.w, self.umin().min(o.umin()), self.umax().min(o.umax()).wrapping_add(1));
        if self.is_wrapped() || o.is_wrapped() { r.intersect_with(&self.union_with(o, Prefer::Unsigned), Prefer::Unsigned) } else { r }
    }

    pub fn smax_of(&self, o: &Range) -> Range {
        if self.is_empty() || o.is_empty() {
            return Range::empty(self.w);
        }
        let max = |a: u128, b: u128| if self.slt(a, b) { b } else { a };
        let r = Range::non_empty(self.w, max(self.smin(), o.smin()), max(self.smax(), o.smax()).wrapping_add(1));
        if self.is_sign_wrapped() || o.is_sign_wrapped() { r.intersect_with(&self.union_with(o, Prefer::Signed), Prefer::Signed) } else { r }
    }

    pub fn smin_of(&self, o: &Range) -> Range {
        if self.is_empty() || o.is_empty() {
            return Range::empty(self.w);
        }
        let min = |a: u128, b: u128| if self.slt(b, a) { b } else { a };
        let r = Range::non_empty(self.w, min(self.smin(), o.smin()), min(self.smax(), o.smax()).wrapping_add(1));
        if self.is_sign_wrapped() || o.is_sign_wrapped() { r.intersect_with(&self.union_with(o, Prefer::Signed), Prefer::Signed) } else { r }
    }

    fn known(&self) -> Known {
        let m = self.m();
        if self.is_empty() {
            return Known { zero: 0, one: 0 };
        }
        let (a, b) = (self.umin(), self.umax());
        let mut k = Known { zero: !a & m, one: a };
        let diff = a ^ b;
        if diff != 0 {
            let bit = 127 - diff.leading_zeros();
            let low = if bit >= 127 { u128::MAX } else { (1u128 << (bit + 1)) - 1 };
            k.zero &= !low;
            k.one &= !low;
        }
        k
    }

    fn from_known(w: u32, k: Known) -> Range {
        let m = mask(w);
        if k.zero & k.one != 0 {
            return Range::empty(w);
        }
        if (k.zero | k.one) & m == 0 {
            return Range::full(w);
        }
        Range::new(w, k.one, (!k.zero & m).wrapping_add(1))
    }

    fn not(&self) -> Range {
        Range::single(self.w, self.m()).sub(self)
    }

    fn and(&self, o: &Range) -> Range {
        let w = self.w;
        if self.is_empty() || o.is_empty() {
            return Range::empty(w);
        }
        let (a, b) = (self.known(), o.known());
        let kb = Range::from_known(w, Known { zero: a.zero | b.zero, one: a.one & b.one });
        let lb = masked_and_lower_bound(self, o);
        kb.intersect(&Range::non_empty(w, lb, o.umax().min(self.umax()).wrapping_add(1)))
    }

    fn or(&self, o: &Range) -> Range {
        let w = self.w;
        if self.is_empty() || o.is_empty() {
            return Range::empty(w);
        }
        let (a, b) = (self.known(), o.known());
        let kb = Range::from_known(w, Known { zero: a.zero & b.zero, one: a.one | b.one });
        let ub = masked_and_lower_bound(&self.not(), &o.not()).wrapping_neg() & mask(w);
        kb.intersect(&Range::non_empty(w, self.umin().max(o.umin()), ub))
    }

    fn xor(&self, o: &Range) -> Range {
        let w = self.w;
        let m = mask(w);
        if self.is_empty() || o.is_empty() {
            return Range::empty(w);
        }
        if let (Some(a), Some(b)) = (self.single_element(), o.single_element()) {
            return Range::single(w, a ^ b);
        }
        if o.single_element() == Some(m) {
            return self.not();
        }
        if self.single_element() == Some(m) {
            return o.not();
        }
        let (l, r) = (self.known(), o.known());
        let k = Known { zero: (l.zero & r.zero) | (l.one & r.one), one: (l.zero & r.one) | (l.one & r.zero) };
        let mut cr = Range::from_known(w, k);
        if w == 1 {
            return cr;
        }
        if (!l.zero & m) & !r.one == 0 {
            cr = cr.intersect_with(&o.sub(self), Prefer::Unsigned);
        } else if (!r.zero & m) & !l.one == 0 {
            cr = cr.intersect_with(&self.sub(o), Prefer::Unsigned);
        }
        cr
    }

    fn shl(&self, o: &Range) -> Range {
        let w = self.w;
        let m = mask(w);
        if self.is_empty() || o.is_empty() {
            return Range::empty(w);
        }
        let (mut mn, mut mx) = (self.umin(), self.umax());
        if let Some(s) = o.single_element() {
            if s >= u128::from(w) {
                return Range::empty(w);
            }
            let s = s as u32;
            let eq = clz(mn ^ mx, w);
            if s <= eq {
                return Range::non_empty(w, (mn << s) & m, ((mx << s) & m).wrapping_add(1));
            }
            return Range::non_empty(w, 0, (m & !((1u128 << s) - 1)).wrapping_add(1));
        }
        let omax = o.umax();
        if self.all_negative() && omax <= u128::from(clo(mn, w)) {
            mx = (mx << o.umin() as u32) & m;
            mn = (mn << omax as u32) & m;
            return Range::non_empty(w, mn, mx.wrapping_add(1));
        }
        if omax > u128::from(clz(mx, w)) {
            return Range::full(w);
        }
        mn = (mn << o.umin() as u32) & m;
        mx = (mx << omax as u32) & m;
        Range::non_empty(w, mn, mx.wrapping_add(1))
    }

    fn shl_no_wrap(&self, o: &Range, nuw: bool, nsw: bool) -> Range {
        if self.is_empty() || o.is_empty() {
            return Range::empty(self.w);
        }
        match (nuw, nsw) {
            (false, false) => self.shl(o),
            (false, true) => shl_nsw(self, o),
            (true, false) => shl_nuw(self, o),
            (true, true) => shl_nsw(self, o).intersect(&shl_nuw(self, o)),
        }
    }

    fn lshr(&self, o: &Range) -> Range {
        if self.is_empty() || o.is_empty() {
            return Range::empty(self.w);
        }
        let sh = |v: u128, s: u128| if s >= 128 { 0 } else { v >> s };
        Range::non_empty(self.w, sh(self.umin(), o.umax()), sh(self.umax(), o.umin()).wrapping_add(1))
    }

    fn ashr(&self, o: &Range) -> Range {
        let w = self.w;
        if self.is_empty() || o.is_empty() {
            return Range::empty(w);
        }
        let sh = |v: u128, s: u128| tr(sx(v, w) >> s.min(127), w);
        let (a, b) = (self.smin(), self.smax());
        let pos_max = sh(b, o.umin()).wrapping_add(1);
        let pos_min = sh(a, o.umax());
        let neg_max = sh(b, o.umax()).wrapping_add(1);
        let neg_min = sh(a, o.umin());
        let (mn, mx) = if !self.is_neg(a) {
            (pos_min, pos_max)
        } else if self.is_neg(b) {
            (neg_min, neg_max)
        } else {
            (neg_min, pos_max)
        };
        Range::non_empty(w, mn, mx)
    }

    /// LLVM's `binaryOp` (`overflowingBinaryOp` with `nuw` / `nsw`).
    pub fn binary(&self, op: BinOp, o: &Range, nuw: bool, nsw: bool) -> Range {
        match op {
            BinOp::Add => self.add_no_wrap(o, nuw, nsw),
            BinOp::Sub => self.sub_no_wrap(o, nuw, nsw),
            BinOp::Mul => self.multiply(o, nuw, nsw),
            BinOp::Shl => self.shl_no_wrap(o, nuw, nsw),
            BinOp::UDiv => self.udiv(o),
            BinOp::SDiv => self.sdiv(o),
            BinOp::URem => self.urem(o),
            BinOp::SRem => self.srem(o),
            BinOp::LShr => self.lshr(o),
            BinOp::AShr => self.ashr(o),
            BinOp::And => self.and(o),
            BinOp::Or => self.or(o),
            BinOp::Xor => self.xor(o),
            _ => Range::full(self.w),
        }
    }

    pub fn zext(&self, to: u32) -> Range {
        if self.is_empty() {
            return Range::empty(to);
        }
        if to == self.w {
            return *self;
        }
        if self.is_full() || self.is_upper_wrapped() {
            let lo = if self.hi == 0 { self.lo } else { 0 };
            return Range::new(to, lo, 1u128 << self.w);
        }
        Range::new(to, self.lo, self.hi)
    }

    pub fn sext(&self, to: u32) -> Range {
        let w = self.w;
        if self.is_empty() {
            return Range::empty(to);
        }
        if to == w {
            return *self;
        }
        if self.hi == smin_v(w) {
            return Range::new(to, tr(sx(self.lo, w), to), self.hi);
        }
        if self.is_full() || self.is_sign_wrapped() {
            return Range::new(to, tr(sx(smin_v(w), w), to), smin_v(w));
        }
        Range::new(to, tr(sx(self.lo, w), to), tr(sx(self.hi, w), to))
    }

    /// LLVM's `truncate`, with the `trunc`'s `nuw` (`nsw` changes nothing here).
    pub fn truncate(&self, to: u32, nuw: bool, _nsw: bool) -> Range {
        let w = self.w;
        if to == w {
            return *self;
        }
        if self.is_empty() {
            return Range::empty(to);
        }
        if self.is_full() {
            return Range::full(to);
        }
        let (mut lo, mut hi) = (self.lo, self.hi);
        let mut union = Range::empty(to);
        if self.is_upper_wrapped() {
            if active_bits(self.hi) > to {
                return Range::full(to);
            }
            if nuw {
                union = Range::new(to, 0, self.hi);
                hi = 1u128 << to;
            } else {
                if self.hi.trailing_ones() == to {
                    return Range::full(to);
                }
                union = Range::new(to, mask(to), self.hi);
                hi = mask(w);
                if lo == hi {
                    return union;
                }
            }
        }
        if active_bits(lo) > to {
            if nuw {
                return union;
            }
            let adjust = lo & !mask(to);
            lo -= adjust;
            hi = hi.wrapping_sub(adjust) & mask(w);
        }
        let uw = active_bits(hi);
        if uw <= to {
            return Range::new(to, lo, hi).union(&union);
        }
        if lo != 0 && nuw {
            return Range::new(to, lo, 0).union(&union);
        }
        if uw == to + 1 {
            hi &= !(1u128 << to);
            if hi < lo {
                return Range::new(to, lo, hi).union(&union);
            }
        }
        Range::full(to)
    }
}

/// LLVM's `estimateBitMaskedAndLowerBound`.
fn masked_and_lower_bound(l: &Range, r: &Range) -> u128 {
    let w = l.w;
    let m = mask(w);
    if l.is_full() || r.is_full() || l.is_wrapped() || r.is_wrapped() {
        return 0;
    }
    let (llo, lhi, rlo, rhi) = (l.lo, l.sub_v(l.hi, 1), r.lo, r.sub_v(r.hi, 1));
    let mut msk = !((llo ^ lhi) | (rlo ^ rhi) | (llo ^ rlo)) & m;
    let lead = clo(msk, w);
    msk &= !low_bits(w - lead);
    let est = |alo: u128, blo: u128, bhi: u128| {
        let lead = clo((blo & bhi) | msk, w);
        alo & !low_bits(w - lead)
    };
    est(llo, rlo, rhi).max(est(rlo, llo, lhi))
}

/// The low `n` bits.
fn low_bits(n: u32) -> u128 {
    mask(n.min(128)) * u128::from(n != 0)
}

fn mul_nuw_region(w: u32, v: u128) -> Range {
    if v == 0 {
        return Range::full(w);
    }
    Range::non_empty(w, 0, mask(w) / v + 1)
}

fn mul_nsw_region(w: u32, v: u128) -> Range {
    if v == 0 {
        return Range::full(w);
    }
    let (mn, mx) = (sx(smin_v(w), w), smax_v(w) as i128);
    if v == mask(w) {
        return Range::new(w, tr(-mx, w), smin_v(w));
    }
    let c = sx(v, w);
    // rounding divisions
    let up = |a: i128, b: i128| {
        let q = a / b;
        if a % b != 0 && ((a < 0) == (b < 0)) { q + 1 } else { q }
    };
    let down = |a: i128, b: i128| {
        let q = a / b;
        if a % b != 0 && ((a < 0) != (b < 0)) { q - 1 } else { q }
    };
    let (lo, hi) = if c < 0 { (up(mx, c), down(mn, c)) } else { (up(mn, c), down(mx, c)) };
    Range::non_empty(w, tr(lo, w), tr(hi + 1, w))
}

fn shl_nuw(l: &Range, r: &Range) -> Range {
    let w = l.w;
    let m = mask(w);
    let lmin = l.umin();
    let mut rmin = r.umin().min(u128::from(w)) as u32;
    // LLVM's `ushl_ov`
    if rmin >= w || rmin > clz(lmin, w) {
        return Range::empty(w);
    }
    let min_shl = (lmin << rmin) & m;
    let lmax = l.umax();
    let mut rmax = r.umax().min(u128::from(w)) as u32;
    let mut max_shl = min_shl;
    let max_amt = clz(lmax, w);
    if rmin <= max_amt {
        let s = rmax.min(max_amt);
        max_shl = if s >= w { 0 } else { (lmax << s) & m };
    }
    rmin = rmin.max(max_amt + 1);
    rmax = rmax.min(clz(lmin, w));
    if rmin <= rmax {
        max_shl = max_shl.max(m & !low_bits(rmin));
    }
    Range::non_empty(w, min_shl, max_shl.wrapping_add(1))
}

/// `v << s` as signed, if it does not overflow (LLVM's `sshl_ov`).
fn sshl(v: u128, s: u32, w: u32) -> Option<u128> {
    if s >= w {
        return None;
    }
    let n = if sx(v, w) < 0 { clo(v, w) } else { clz(v, w) };
    (s < n).then(|| (v << s) & mask(w))
}

fn shl_nsw_nonneg(w: u32, lmin: u128, lmax: u128, mut rmin: u32, mut rmax: u32) -> Range {
    let m = mask(w);
    let Some(min_shl) = sshl(lmin, rmin, w) else { return Range::empty(w) };
    let mut max_shl = min_shl;
    let max_amt = clz(lmax, w) - 1;
    if rmin <= max_amt {
        max_shl = (lmax << rmax.min(max_amt)) & m;
    }
    rmin = rmin.max(max_amt + 1);
    rmax = rmax.min(clz(lmin, w).saturating_sub(1));
    if rmin <= rmax {
        max_shl = max_shl.max(low_bits(w - 1) & !low_bits(rmin));
    }
    Range::non_empty(w, min_shl, max_shl.wrapping_add(1))
}

fn shl_nsw_neg(w: u32, lmin: u128, lmax: u128, mut rmin: u32, mut rmax: u32) -> Range {
    let m = mask(w);
    let Some(max_shl) = sshl(lmax, rmin, w) else { return Range::empty(w) };
    let mut min_shl = max_shl;
    let max_amt = clo(lmin, w) - 1;
    if rmin <= max_amt {
        min_shl = (lmin << rmax.min(max_amt)) & m;
    }
    rmin = rmin.max(max_amt + 1);
    rmax = rmax.min(clo(lmax, w).saturating_sub(1));
    if rmin <= rmax {
        min_shl = smin_v(w);
    }
    Range::non_empty(w, min_shl, max_shl.wrapping_add(1))
}

fn shl_nsw(l: &Range, r: &Range) -> Range {
    let w = l.w;
    let rmin = r.umin().min(u128::from(w)) as u32;
    let rmax = r.umax().min(u128::from(w)) as u32;
    let (lmin, lmax) = (l.smin(), l.smax());
    if !l.is_neg(lmin) {
        return shl_nsw_nonneg(w, lmin, lmax, rmin, rmax);
    }
    if l.is_neg(lmax) {
        return shl_nsw_neg(w, lmin, lmax, rmin, rmax);
    }
    shl_nsw_nonneg(w, 0, lmax, rmin, rmax).union_with(&shl_nsw_neg(w, lmin, mask(w), rmin, rmax), Prefer::Signed)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn basics() {
        let r = Range::new(8, 10, 20);
        assert_eq!(r.umin(), 10);
        assert_eq!(r.umax(), 19);
        assert!(r.contains_value(15));
        assert!(!r.contains_value(20));
        let s = Range::new(8, 15, 30);
        assert_eq!(r.intersect(&s), Range::new(8, 15, 20));
        assert_eq!(r.union(&s), Range::new(8, 10, 30));
        assert_eq!(r.add(&s), Range::new(8, 25, 49));
        assert_eq!(Range::single(8, 3).multiply(&Range::single(8, 5), false, false), Range::single(8, 15));
        let wrapped = Range::new(8, 250, 5);
        assert!(wrapped.contains_value(0) && wrapped.contains_value(252));
        assert_eq!(wrapped.umax(), 255);
        assert!(Range::allowed_icmp(IPred::Slt, &Range::single(8, 0)).all_negative());
        assert_eq!(Range::no_wrap_region(BinOp::Add, &Range::single(8, 1), true), Range::new(8, 0, 255));
        assert_eq!(Range::new(8, 0, 10).zext(16), Range::new(16, 0, 10));
        assert_eq!(Range::new(8, 0xf0, 0x10).sext(16), Range::new(16, 0xfff0, 0x10));
        assert_eq!(Range::new(16, 0, 300).truncate(8, false, false), Range::full(8));
        assert_eq!(Range::new(16, 0, 200).truncate(8, false, false), Range::new(8, 0, 200));
        assert_eq!(Range::new(8, 0, 16).and(&Range::single(8, 7)), Range::new(8, 0, 8));
        assert_eq!(Range::new(8, 0, 100).udiv(&Range::single(8, 4)), Range::new(8, 0, 25));
        assert_eq!(Range::new(8, 0, 100).urem(&Range::single(8, 10)), Range::new(8, 0, 10));
    }
}
