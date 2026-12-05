//! LLVM's `SimplifyDemandedBits` (`InstCombineSimplifyDemanded.cpp`), the part of it there is:
//! the operands of an instruction made simpler where only some of the bits of the result are
//! used — constants shrunk to the bits demanded, an instruction of a value known in those bits
//! as the constant, one adding / or-ing / xor-ing nothing there as its other operand, and the
//! flags that no longer hold dropped — for `and`, `or`, `xor`, `select`, `trunc`, `zext`,
//! `sext`, `add`, `sub`, `mul`, the shifts by a constant, `udiv` and `srem` by one; of an
//! instruction of more uses, the value it is for this one (`SimplifyMultipleUseDemandedBits`).
//!
//! Not (yet): the intrinsics, the funnel-shift guard of the shifts, the bool-math folds of
//! `add`, `(and X, C1) ^ C2` knocked out, the shift pairs (`simplifyShrShlDemandedBits`), packed
//! elements (a vector's are all demanded, its constants splats); what is known of a result is LLVM's `computeKnownBits` of it, not one
//! made of its operands'.

use alloc::vec;

use super::super::known::{Cx, Known, known_elems, sign_bits_elems};
use super::{Act, Combiner, int_width, konst_of, ones, splat_of};
use crate::ir::{BinOp, CastOp, Constant, Flags, InstId, IntFlags, Op, Type, Value, truncate};

/// How deep the operands are looked at (LLVM's `MaxAnalysisRecursionDepth`).
const MAX_DEPTH: u32 = 6;

/// The low `n` bits of a `w`-bit integer.
fn low_bits(w: u32, n: u32) -> u128 {
    if n >= 128 { truncate(u128::MAX, w) } else { truncate((1u128 << n) - 1, w) }
}

/// The leading zeros of `m`, a `w`-bit integer.
fn lz(m: u128, w: u32) -> u32 {
    m.leading_zeros() - (128 - w)
}

/// The trailing zeros of `m`, a `w`-bit integer.
fn tz(m: u128, w: u32) -> u32 {
    m.trailing_zeros().min(w)
}

/// The bits up to the highest one set (LLVM's `getActiveBits`).
fn active(m: u128) -> u32 {
    128 - m.leading_zeros()
}

fn subset(a: u128, b: u128) -> bool {
    a & !b == 0
}

/// `nsw` and `nuw` of `i` dropped where high bits of it are not demanded (LLVM's
/// `disableWrapFlagsBasedOnUnusedHighBits`).
fn unwrapped(flags: Flags, nlz: u32) -> Flags {
    if nlz == 0 {
        return flags;
    }
    Flags { int: IntFlags { nsw: false, nuw: false, ..flags.int }, ..flags }
}

/// What simplifying for demanded bits came to.
enum Simpler {
    /// Nothing changed.
    No,
    /// The instruction changed (its operands or flags).
    Changed,
    /// It is this value where those bits are demanded.
    Value(Value),
}

impl Combiner<'_> {
    /// What is known of `v` at `depth`, in the context of the instruction visited (LLVM's
    /// `computeKnownBits` of a query of it).
    fn known_d(&self, v: &Value, depth: u32) -> Known {
        match self.block.get(self.root.0 as usize).copied().flatten().filter(|_| !self.no_dom) {
            Some(block) => {
                let cx = Cx { dt: &self.dt, block, branches: &self.branches };
                known_elems(self.f, v, depth, Some(&cx))
            }
            None => known_elems(self.f, v, depth, None),
        }
    }

    /// LLVM's `SimplifyDemandedInstructionBits`: `i` simpler for all of its bits demanded.
    pub(super) fn demanded_inst(&mut self, i: InstId) -> Option<Act> {
        let w = int_width(&self.f.inst(i).ty)?;
        let at = self.at;
        self.root = i;
        let (r, _) = self.use_bits(i, ones(w), 0);
        self.at = at;
        match r {
            Simpler::No => None,
            Simpler::Changed => Some(Act::Same),
            Simpler::Value(v) => Some(self.replace(i, v)),
        }
    }

    /// LLVM's `SimplifyDemandedBits` of the operands of compare `i` of `w`-bit integers (as
    /// `foldICmpUsingKnownBits` does it, not by the dominating conditions): `mask` of the left,
    /// all of the right. Whether it changed.
    pub(super) fn demanded_cmp(&mut self, i: InstId, mask: u128, w: u32) -> bool {
        let at = self.at;
        self.root = i;
        self.no_dom = true;
        let changed = self.demanded_op(i, 0, mask, 0).0 || self.demanded_op(i, 1, ones(w), 0).0;
        self.no_dom = false;
        self.at = at;
        changed
    }

    /// LLVM's `SimplifyDemandedBits` of operand `k` of `i`: whether it changed, what is known of
    /// it.
    fn demanded_op(&mut self, i: InstId, k: usize, mask: u128, depth: u32) -> (bool, Known) {
        let v = self.arg(i, k);
        let Some(w) = int_width(&self.f.value_type(&v)) else {
            return (false, Known::unknown(1));
        };
        if v.as_const().is_some() {
            return (false, self.known_d(&v, depth));
        }
        if mask == 0 {
            let ty = self.f.value_type(&v);
            self.replace_operand(i, k, Value::Const(Constant::undef(ty)));
            return (true, Known::unknown(w));
        }
        let Some(d) = v.as_inst() else {
            return (false, self.known_d(&v, depth));
        };
        if depth == MAX_DEPTH {
            return (false, Known::unknown(w));
        }
        let (r, known) = if self.users[d.0 as usize].len() == 1 {
            self.use_bits(d, mask, depth)
        } else {
            self.multi_use_bits(d, mask, depth)
        };
        match r {
            Simpler::No => (false, known),
            // the use set to what it is (LLVM's `replaceUse`): it and its one user revisited
            Simpler::Changed => {
                self.use_decrement(&v);
                (true, known)
            }
            Simpler::Value(nv) => {
                self.replace_operand(i, k, nv);
                (true, known)
            }
        }
    }

    /// `c & mask` for operand `k` of `i` where it is a constant with bits beyond it (LLVM's
    /// `ShrinkDemandedConstant`).
    fn shrink_const(&mut self, i: InstId, k: usize, mask: u128) -> bool {
        let Some((_, c)) = splat_of(&self.arg(i, k)) else {
            return false;
        };
        if subset(c, mask) {
            return false;
        }
        let ty = self.f.value_type(&self.arg(i, k));
        self.set_arg(i, k, konst_of(&ty, c & mask));
        true
    }

    fn set_flags_of(&mut self, i: InstId, f: Flags) {
        if let Op::Bin(op, _) = self.f.inst(i).op {
            self.f.inst_mut(i).op = Op::Bin(op, f);
        } else if let Op::Cast(op, _) = self.f.inst(i).op {
            self.f.inst_mut(i).op = Op::Cast(op, f);
        }
    }

    fn flags_of(&self, i: InstId) -> Flags {
        match self.f.inst(i).op {
            Op::Bin(_, f) | Op::Cast(_, f) => f,
            _ => Flags::default(),
        }
    }

    /// LLVM's `dropPoisonGeneratingFlags`, of the integer flags.
    fn drop_int_flags(&mut self, i: InstId) {
        let f = self.flags_of(i);
        self.set_flags_of(i, Flags { int: IntFlags::default(), ..f });
    }

    /// A new instruction before `i` (LLVM's `InsertNewInstWith`), named `name`.
    fn new_before(&mut self, i: InstId, op: Op, ty: Type, args: vec::Vec<Value>, name: &str) -> Value {
        self.at = i;
        self.build(op, ty, args, name)
    }

    /// `i` taking the name of `i` (LLVM's `takeName` for an instruction made in its stead).
    fn new_named_as(&mut self, i: InstId, op: Op, ty: Type, args: vec::Vec<Value>) -> Value {
        let name = self.f.inst_mut(i).name.take();
        if let (Some(names), Some(n)) = (&mut self.names, &name) {
            names.remove(n);
        }
        self.new_before(i, op, ty, args, name.as_deref().unwrap_or(""))
    }

    /// LLVM's `SimplifyDemandedUseBits` of `i`, an instruction of one use (or the one visited).
    fn use_bits(&mut self, i: InstId, mask: u128, depth: u32) -> (Simpler, Known) {
        let ty = self.f.inst(i).ty.clone();
        let Some(w) = int_width(&ty) else {
            return (Simpler::No, self.known_d(&Value::Inst(i), depth));
        };
        let op = self.f.inst(i).op.clone();
        let d1 = depth + 1;
        let me = Value::Inst(i);
        let known = match op {
            Op::Bin(BinOp::And, _) => {
                let (c, r) = self.demanded_op(i, 1, mask, d1);
                if c {
                    return (Simpler::Changed, r);
                }
                let (c, l) = self.demanded_op(i, 0, mask & !r.zero, d1);
                if c {
                    return (Simpler::Changed, l);
                }
                let k = self.known_d(&me, depth);
                if subset(mask, k.zero | k.one) {
                    return (Simpler::Value(konst_of(&ty, k.one)), k);
                }
                if subset(mask, l.zero | r.one) {
                    return (Simpler::Value(self.arg(i, 0)), k);
                }
                if subset(mask, r.zero | l.one) {
                    return (Simpler::Value(self.arg(i, 1)), k);
                }
                if self.shrink_const(i, 1, mask & !l.zero) {
                    return (Simpler::Changed, k);
                }
                k
            }
            Op::Bin(BinOp::Or, f) => {
                let (c, r) = self.demanded_op(i, 1, mask, d1);
                let changed = c || {
                    let (c, _) = self.demanded_op(i, 0, mask & !r.one, d1);
                    c
                };
                if changed {
                    self.drop_int_flags(i);
                    return (Simpler::Changed, r);
                }
                let l = self.known_d(&self.arg(i, 0), d1);
                let k = self.known_d(&me, depth);
                if subset(mask, k.zero | k.one) {
                    return (Simpler::Value(konst_of(&ty, k.one)), k);
                }
                if subset(mask, l.one | r.zero) {
                    return (Simpler::Value(self.arg(i, 0)), k);
                }
                if subset(mask, r.one | l.zero) {
                    return (Simpler::Value(self.arg(i, 1)), k);
                }
                if self.shrink_const(i, 1, mask) {
                    return (Simpler::Changed, k);
                }
                if !f.int.disjoint && (l.zero | r.zero) == ones(w) {
                    let mut nf = f;
                    nf.int.disjoint = true;
                    self.set_flags_of(i, nf);
                    return (Simpler::Changed, k);
                }
                k
            }
            Op::Bin(BinOp::Xor, _) => {
                let (c, r) = self.demanded_op(i, 1, mask, d1);
                if c {
                    return (Simpler::Changed, r);
                }
                let (c, l) = self.demanded_op(i, 0, mask, d1);
                if c {
                    return (Simpler::Changed, l);
                }
                let k = self.known_d(&me, depth);
                if subset(mask, k.zero | k.one) {
                    return (Simpler::Value(konst_of(&ty, k.one)), k);
                }
                if subset(mask, r.zero) {
                    return (Simpler::Value(self.arg(i, 0)), k);
                }
                if subset(mask, l.zero) {
                    return (Simpler::Value(self.arg(i, 1)), k);
                }
                // no bit demanded set on both sides: or
                if subset(mask, r.zero | l.zero) {
                    let mut nf = Flags::default();
                    nf.int.disjoint = mask == ones(w);
                    let args = vec![self.arg(i, 0), self.arg(i, 1)];
                    let v = self.new_named_as(i, Op::Bin(BinOp::Or, nf), ty, args);
                    return (Simpler::Value(v), k);
                }
                // (X | C1) ^ C2 -> (X | C1) & ~C2 iff (C1 & C2) == C2
                if subset(mask, r.zero | r.one) && subset(r.one, l.one) {
                    let c = konst_of(&ty, !r.one & mask);
                    let x = self.arg(i, 0);
                    let v = self.new_before(i, Op::Bin(BinOp::And, Flags::default()), ty, vec![x, c], "");
                    return (Simpler::Value(v), k);
                }
                if let Some((_, c)) = splat_of(&self.arg(i, 1))
                    && c != ones(w)
                {
                    if (c | !mask) & ones(w) == ones(w) {
                        self.set_arg(i, 1, konst_of(&ty, ones(w)));
                        return (Simpler::Changed, k);
                    }
                    if self.shrink_const(i, 1, mask) {
                        return (Simpler::Changed, k);
                    }
                }
                k
            }
            Op::Select(_) => {
                let (c, r) = self.demanded_op(i, 2, mask, d1);
                if c {
                    return (Simpler::Changed, r);
                }
                let (c, l) = self.demanded_op(i, 1, mask, d1);
                if c {
                    return (Simpler::Changed, l);
                }
                if self.select_const(i, 1, mask) || self.select_const(i, 2, mask) {
                    return (Simpler::Changed, l);
                }
                self.known_d(&me, depth)
            }
            Op::Cast(cop @ (CastOp::Trunc | CastOp::ZExt), cf) => {
                let src = self.arg(i, 0);
                let Some(sw) = int_width(&self.f.value_type(&src)) else {
                    return (Simpler::No, self.known_d(&me, depth));
                };
                // trunc (lshr X, C) -> lshr (trunc X), C
                if cop == CastOp::Trunc
                    && let Some((BinOp::LShr, _, d)) = self.bin_of(&src)
                    && self.users[d.0 as usize].len() == 1
                    && let Some((_, c)) = splat_of(&self.arg(d, 1))
                    && c < u128::from(w)
                    && c <= u128::from(lz(mask, w))
                {
                    let x = self.arg(d, 0);
                    let t = self.new_before(i, Op::Cast(CastOp::Trunc, Flags::default()), ty.clone(), vec![x], "");
                    let s = konst_of(&ty, c);
                    let v = self.new_before(i, Op::Bin(BinOp::LShr, Flags::default()), ty, vec![t, s], "");
                    return (Simpler::Value(v), Known::unknown(w));
                }
                let m = truncate(mask, sw);
                let (c, _) = self.demanded_op(i, 0, m, d1);
                if c {
                    self.set_flags_of(i, Flags { int: IntFlags::default(), ..cf });
                    return (Simpler::Changed, Known::unknown(w));
                }
                self.known_d(&me, depth)
            }
            Op::Cast(CastOp::SExt, _) => {
                let src = self.arg(i, 0);
                let Some(sw) = int_width(&self.f.value_type(&src)) else {
                    return (Simpler::No, self.known_d(&me, depth));
                };
                let mut m = truncate(mask, sw);
                if active(mask) > sw {
                    m |= 1u128 << (sw - 1);
                }
                let (c, input) = self.demanded_op(i, 0, m, d1);
                if c {
                    return (Simpler::Changed, Known::unknown(w));
                }
                if input.sign_bit_zero() || active(mask) <= sw {
                    let v = self.new_named_as(i, Op::Cast(CastOp::ZExt, Flags::default()), ty, vec![src]);
                    return (Simpler::Value(v), Known::unknown(w));
                }
                self.known_d(&me, depth)
            }
            Op::Bin(bop @ (BinOp::Add | BinOp::Sub), f) => {
                let nlz = lz(mask, w);
                let from_ops = low_bits(w, w - nlz);
                if self.shrink_const(i, 1, from_ops) || self.demanded_op(i, 1, from_ops, d1).0 {
                    self.set_flags_of(i, unwrapped(f, nlz));
                    return (Simpler::Changed, Known::unknown(w));
                }
                let r = self.known_d(&self.arg(i, 1), d1);
                let ntz = (!mask & r.zero).trailing_ones().min(w);
                let from_lhs = from_ops & !low_bits(w, ntz);
                if self.shrink_const(i, 0, from_lhs) || self.demanded_op(i, 0, from_lhs, d1).0 {
                    self.set_flags_of(i, unwrapped(f, nlz));
                    return (Simpler::Changed, Known::unknown(w));
                }
                let l = self.known_d(&self.arg(i, 0), d1);
                if bop == BinOp::Add {
                    let ntz = (!mask & l.zero).trailing_ones().min(w);
                    if self.shrink_const(i, 1, from_ops & !low_bits(w, ntz)) {
                        self.set_flags_of(i, unwrapped(f, nlz));
                        return (Simpler::Changed, Known::unknown(w));
                    }
                    if subset(from_ops, r.zero) {
                        return (Simpler::Value(self.arg(i, 0)), Known::unknown(w));
                    }
                    if subset(from_ops, l.zero) {
                        return (Simpler::Value(self.arg(i, 1)), Known::unknown(w));
                    }
                    // add X, C -> xor X, C where C is the top bit demanded
                    if let Some((_, c)) = splat_of(&self.arg(i, 1))
                        && active(mask) > 0
                        && c == 1u128 << (active(mask) - 1)
                    {
                        let x = self.arg(i, 0);
                        let k = self.arg(i, 1);
                        let v = self.new_before(i, Op::Bin(BinOp::Xor, Flags::default()), ty, vec![x, k], "");
                        return (Simpler::Value(v), Known::unknown(w));
                    }
                } else {
                    if subset(from_ops, r.zero) {
                        return (Simpler::Value(self.arg(i, 0)), Known::unknown(w));
                    }
                    if from_ops == 1 && subset(from_ops, l.zero) {
                        return (Simpler::Value(self.arg(i, 1)), Known::unknown(w));
                    }
                    // sub mask, X -> ~X
                    if let Some((_, c)) = splat_of(&self.arg(i, 0))
                        && c != 0
                        && (c & (c + 1)) == 0
                        && subset(from_ops, c)
                    {
                        let x = self.arg(i, 1);
                        let v = self.new_before(i, Op::Bin(BinOp::Xor, Flags::default()), ty.clone(), vec![x, konst_of(&ty, ones(w))], "");
                        return (Simpler::Value(v), Known::unknown(w));
                    }
                }
                Known::add_sub_wrap(bop == BinOp::Add, f.int.nsw, f.int.nuw, &l, &r)
            }
            Op::Bin(BinOp::Mul, f) => {
                let nlz = lz(mask, w);
                let from_ops = low_bits(w, w - nlz);
                if self.shrink_const(i, 0, from_ops)
                    || self.demanded_op(i, 0, from_ops, d1).0
                    || self.shrink_const(i, 1, from_ops)
                    || self.demanded_op(i, 1, from_ops, d1).0
                {
                    self.set_flags_of(i, unwrapped(f, nlz));
                    return (Simpler::Changed, Known::unknown(w));
                }
                if mask.is_power_of_two() {
                    let ctz = mask.trailing_zeros();
                    if let Some((_, c)) = splat_of(&self.arg(i, 1))
                        && tz(c, w) == ctz
                    {
                        let x = self.arg(i, 0);
                        let s = konst_of(&ty, u128::from(ctz));
                        let v = self.new_before(i, Op::Bin(BinOp::Shl, Flags::default()), ty, vec![x, s], "");
                        return (Simpler::Value(v), Known::unknown(w));
                    }
                }
                if self.arg(i, 0) == self.arg(i, 1) && mask < 4 {
                    let x = self.arg(i, 0);
                    let v = self.new_before(i, Op::Bin(BinOp::And, Flags::default()), ty.clone(), vec![x, konst_of(&ty, 1)], "");
                    return (Simpler::Value(v), Known::unknown(w));
                }
                self.known_d(&me, depth)
            }
            Op::Bin(BinOp::Shl, f) => {
                if let Some((_, sa)) = splat_of(&self.arg(i, 1)) {
                    let amt = sa.min(u128::from(w - 1)) as u32;
                    if tz(mask, w) >= amt {
                        if f.int.nsw {
                            let hi = w - tz(mask, w);
                            let sb = sign_bits_elems(self.f, &self.arg(i, 0), d1);
                            if sb > amt && sb - amt >= hi {
                                return (Simpler::Value(self.arg(i, 0)), Known::unknown(w));
                            }
                        }
                        // (C >> X) << A -> (C << A) >> X
                        if let Some((BinOp::LShr, _, d)) = self.bin_of(&self.arg(i, 0))
                            && let Some((_, c)) = splat_of(&self.arg(d, 0))
                        {
                            let nc = truncate(c << amt, w);
                            if nc >> amt == c {
                                let x = self.arg(d, 1);
                                let v = self.new_before(i, Op::Bin(BinOp::LShr, Flags::default()), ty.clone(), vec![konst_of(&ty, nc), x], "");
                                return (Simpler::Value(v), Known::unknown(w));
                            }
                        }
                    }
                    let mut m = mask >> amt;
                    if f.int.nsw {
                        m |= !low_bits(w, w - (amt + 1).min(w)) & ones(w);
                    } else if f.int.nuw {
                        m |= !low_bits(w, w - amt) & ones(w);
                    }
                    if self.demanded_op(i, 0, m, d1).0 {
                        return (Simpler::Changed, Known::unknown(w));
                    }
                } else if lz(mask, w) > 0 {
                    let from = low_bits(w, w - lz(mask, w));
                    if self.demanded_op(i, 0, from, d1).0 {
                        self.drop_int_flags(i);
                        return (Simpler::Changed, Known::unknown(w));
                    }
                }
                self.known_d(&me, depth)
            }
            Op::Bin(BinOp::LShr, _) => {
                if let Some((_, sa)) = splat_of(&self.arg(i, 1)) {
                    let amt = sa.min(u128::from(w - 1)) as u32;
                    if lz(mask, w) >= amt {
                        let hi = w - tz(mask, w);
                        if sign_bits_elems(self.f, &self.arg(i, 0), d1) >= hi {
                            return (Simpler::Value(self.arg(i, 0)), Known::unknown(w));
                        }
                        // (C << X) >> A -> (C >> A) << X
                        if let Some((BinOp::Shl, _, d)) = self.bin_of(&self.arg(i, 0))
                            && let Some((_, c)) = splat_of(&self.arg(d, 0))
                        {
                            let nc = c >> amt;
                            if truncate(nc << amt, w) == c {
                                let x = self.arg(d, 1);
                                let v = self.new_before(i, Op::Bin(BinOp::Shl, Flags::default()), ty.clone(), vec![konst_of(&ty, nc), x], "");
                                return (Simpler::Value(v), Known::unknown(w));
                            }
                        }
                        // (X * C) >> A -> X * (C >> A) where C has A trailing zeros
                        if let Some((BinOp::Mul, _, d)) = self.bin_of(&self.arg(i, 0))
                            && self.users[d.0 as usize].len() == 1
                            && let Some((_, c)) = splat_of(&self.arg(d, 1))
                            && tz(c, w) >= amt
                        {
                            let x = self.arg(d, 0);
                            let v = self.new_before(i, Op::Bin(BinOp::Mul, Flags::default()), ty.clone(), vec![x, konst_of(&ty, c >> amt)], "");
                            return (Simpler::Value(v), Known::unknown(w));
                        }
                    }
                    if self.demanded_op(i, 0, truncate(mask << amt, w), d1).0 {
                        self.drop_int_flags(i);
                        return (Simpler::Changed, Known::unknown(w));
                    }
                }
                self.known_d(&me, depth)
            }
            Op::Bin(BinOp::AShr, f) => {
                let hi = w - tz(mask, w);
                if sign_bits_elems(self.f, &self.arg(i, 0), d1) >= hi {
                    return (Simpler::Value(self.arg(i, 0)), Known::unknown(w));
                }
                if mask == 1 {
                    let args = vec![self.arg(i, 0), self.arg(i, 1)];
                    let name = self.f.inst(i).name.clone().unwrap_or_default();
                    let v = self.new_before(i, Op::Bin(BinOp::LShr, Flags::default()), ty, args, &name);
                    return (Simpler::Value(v), Known::unknown(w));
                }
                if let Some((_, sa)) = splat_of(&self.arg(i, 1)) {
                    let amt = sa.min(u128::from(w - 1)) as u32;
                    let mut m = truncate(mask << amt, w);
                    let shifted_in = lz(mask, w) < amt;
                    if shifted_in {
                        m |= 1u128 << (w - 1);
                    }
                    let (c, input) = self.demanded_op(i, 0, m, d1);
                    if c {
                        self.drop_int_flags(i);
                        return (Simpler::Changed, Known::unknown(w));
                    }
                    if input.sign_bit_zero() || !shifted_in {
                        let mut nf = Flags::default();
                        nf.int.exact = f.int.exact;
                        let args = vec![self.arg(i, 0), self.arg(i, 1)];
                        let v = self.new_named_as(i, Op::Bin(BinOp::LShr, nf), ty, args);
                        return (Simpler::Value(v), Known::unknown(w));
                    }
                }
                self.known_d(&me, depth)
            }
            Op::Bin(BinOp::UDiv, _) => {
                if let Some((_, c)) = splat_of(&self.arg(i, 1)) {
                    let tzc = tz(c, w);
                    let m = ones(w) & !low_bits(w, tzc);
                    if self.demanded_op(i, 0, m, d1).0 {
                        self.drop_int_flags(i);
                        return (Simpler::Changed, Known::unknown(w));
                    }
                }
                self.known_d(&me, depth)
            }
            Op::Bin(BinOp::SRem, _) => {
                if let Some((_, c)) = splat_of(&self.arg(i, 1))
                    && c.is_power_of_two()
                {
                    if mask < c {
                        return (Simpler::Value(self.arg(i, 0)), Known::unknown(w));
                    }
                    let m = (c - 1) | (1u128 << (w - 1));
                    if self.demanded_op(i, 0, m, d1).0 {
                        return (Simpler::Changed, Known::unknown(w));
                    }
                }
                self.known_d(&me, depth)
            }
            _ => self.known_d(&me, depth),
        };
        if subset(mask, known.zero | known.one) {
            return (Simpler::Value(konst_of(&ty, known.one)), known);
        }
        (Simpler::No, known)
    }

    /// LLVM's `CanonicalizeSelectConstant` of the select's operand `k`.
    fn select_const(&mut self, i: InstId, k: usize, mask: u128) -> bool {
        let Some((w, sel)) = splat_of(&self.arg(i, k)) else {
            return false;
        };
        let cond = self.arg(i, 0);
        let cmp = cond.as_inst().and_then(|c| match self.f.inst(c).op {
            Op::ICmp(..) => {
                let (x, y) = (self.arg(c, 0), self.arg(c, 1));
                if x.as_const().is_some() {
                    return None;
                }
                splat_of(&y).filter(|&(cw, _)| cw == w).map(|(_, v)| v)
            }
            _ => None,
        });
        let Some(cc) = cmp else {
            return self.shrink_const(i, k, mask);
        };
        if cc == sel {
            return false;
        }
        if cc & mask == sel & mask {
            let ty = self.f.value_type(&self.arg(i, k));
            self.set_arg(i, k, konst_of(&ty, cc));
            return true;
        }
        self.shrink_const(i, k, mask)
    }

    /// LLVM's `SimplifyMultipleUseDemandedBits`: the value `i`, of more than one use, is for
    /// this one, and what is known of it.
    fn multi_use_bits(&mut self, i: InstId, mask: u128, depth: u32) -> (Simpler, Known) {
        let ty = self.f.inst(i).ty.clone();
        let Some(w) = int_width(&ty) else {
            return (Simpler::No, self.known_d(&Value::Inst(i), depth));
        };
        let d1 = depth + 1;
        let me = Value::Inst(i);
        let (a, b) = match &self.f.inst(i).args[..] {
            [a, b] => (a.clone(), b.clone()),
            _ => (me.clone(), me.clone()),
        };
        let konst = |v: u128| Simpler::Value(konst_of(&ty, v));
        match self.f.inst(i).op {
            Op::Bin(op @ (BinOp::And | BinOp::Or | BinOp::Xor), _) => {
                let r = self.known_d(&b, d1);
                let l = self.known_d(&a, d1);
                let k = self.known_d(&me, depth);
                if subset(mask, k.zero | k.one) {
                    return (konst(k.one), k);
                }
                let (first, second) = match op {
                    BinOp::And => (l.zero | r.one, r.zero | l.one),
                    BinOp::Or => (l.one | r.zero, r.one | l.zero),
                    _ => (r.zero, l.zero),
                };
                if subset(mask, first) {
                    return (Simpler::Value(a), k);
                }
                if subset(mask, second) {
                    return (Simpler::Value(b), k);
                }
                (Simpler::No, k)
            }
            Op::Bin(op @ (BinOp::Add | BinOp::Sub), _) => {
                let from_ops = low_bits(w, w - lz(mask, w));
                let r = self.known_d(&b, d1);
                if subset(from_ops, r.zero) {
                    return (Simpler::Value(a), r);
                }
                if op == BinOp::Add {
                    let l = self.known_d(&a, d1);
                    if subset(from_ops, l.zero) {
                        return (Simpler::Value(b), l);
                    }
                }
                (Simpler::No, self.known_d(&me, depth))
            }
            _ => (Simpler::No, self.known_d(&me, depth)),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::super::check;

    #[test]
    fn demanded_bits() {
        check("instcombine", include_str!("../../../tests/opt/instcombine/demanded.ll"), include_str!("../../../tests/opt/instcombine/demanded.expected.ll"));
    }
}
