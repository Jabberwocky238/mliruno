//! LLVM's `Negator` (`InstCombineNegator.cpp`): `0 - V` sunk into `V`, the instructions `V` is
//! made of negated in their stead where that costs nothing more; each new instruction put before
//! the one it negates, named after it with `.neg`. A negation that fails takes back what it
//! made.
//!
//! Not: vectors (`shufflevector`, `extractelement`, `insertelement`), the folds of the target
//! folder beyond those of constants.

use alloc::format;
use alloc::string::String;
use alloc::vec;
use alloc::vec::Vec;

use super::super::simplifycfg::value_name;
use super::{Combiner, int_of, is_undef, ones};
use crate::ir::{BinOp, CastOp, ConstKind, Constant, Flags, InstId, IntFlags, Op, Type, Value, truncate};

/// One negation: whether it is of `0 - V` (not of `X - V`), what it found, what it made.
struct Negator {
    truly: bool,
    cache: Vec<(Value, Option<Value>)>,
    made: Vec<InstId>,
}

/// `-c` of an integer constant of `w` bits.
fn neg_const(w: u32, c: u128) -> Value {
    Value::Const(Constant::int(w, truncate(c.wrapping_neg(), w)))
}

fn flags(nuw: bool, nsw: bool) -> Flags {
    Flags {
        int: IntFlags { nuw, nsw, ..IntFlags::default() },
        ..Flags::default()
    }
}

impl Combiner<'_> {
    /// LLVM's `Negator::Negate`: `-root` made of what `root` is made of, if it costs nothing
    /// more; `truly` if the negation is of `0 - root`, `nsw` if that has `nsw`.
    pub(super) fn negate(&mut self, truly: bool, nsw: bool, root: &Value) -> Option<Value> {
        let at = self.at;
        let mut n = Negator { truly, cache: Vec::new(), made: Vec::new() };
        let r = self.neg(&mut n, root, nsw);
        self.at = at;
        if r.is_none() {
            for &i in n.made.iter().rev() {
                self.unmake(i);
            }
        }
        r
    }

    /// `i`, made by a negation that failed, gone (LLVM's `eraseFromParent`, nothing revisited).
    fn unmake(&mut self, i: InstId) {
        if let (Some(names), Some(name)) = (&mut self.names, &self.f.inst(i).name) {
            names.remove(name);
        }
        let args = self.f.inst(i).args.clone();
        self.unlist(i);
        if let Some(b) = self.block[i.0 as usize] {
            self.f.remove(b, i);
        }
        self.dead[i.0 as usize] = true;
        for a in &args {
            self.unuse(a, i);
        }
    }

    /// A new instruction before `at`, one of the negation's.
    fn make(&mut self, n: &mut Negator, at: InstId, op: Op, ty: Type, args: Vec<Value>, name: &str) -> Value {
        self.at = at;
        let v = self.build(op, ty, args, name);
        if let Value::Inst(m) = v {
            n.made.push(m);
        }
        v
    }

    /// The operands of binary `i`, a constant second where it commutes (LLVM's
    /// `getSortedOperandsOfBinOp`).
    fn sorted(&self, i: InstId, op: BinOp) -> (Value, Value) {
        let (a, b) = (self.arg(i, 0), self.arg(i, 1));
        let commutes = matches!(op, BinOp::Add | BinOp::Mul | BinOp::And | BinOp::Or | BinOp::Xor);
        if commutes && self.complexity(&a) < self.complexity(&b) { (b, a) } else { (a, b) }
    }

    /// The name of `-v`.
    fn neg_name(&self, v: &Value) -> String {
        format!("{}.neg", value_name(self.f, v))
    }

    /// `Y` of `0 - Y`.
    pub(super) fn neg_of(&self, v: &Value) -> Option<Value> {
        let (op, _, d) = self.bin_of(v)?;
        (op == BinOp::Sub && int_of(&self.arg(d, 0)).is_some_and(|(_, z)| z == 0)).then(|| self.arg(d, 1))
    }

    /// LLVM's `Negator::negate`: of the cache, or found.
    fn neg(&mut self, n: &mut Negator, v: &Value, nsw: bool) -> Option<Value> {
        if let Some((_, r)) = n.cache.iter().find(|(k, _)| k == v) {
            return r.clone();
        }
        let r = self.neg_visit(n, v, nsw);
        n.cache.push((v.clone(), r.clone()));
        r
    }

    /// LLVM's `Negator::visitImpl`.
    fn neg_visit(&mut self, n: &mut Negator, v: &Value, nsw: bool) -> Option<Value> {
        if is_undef(v) {
            return Some(v.clone());
        }
        let Type::Int(w) = self.f.value_type(v) else {
            return None;
        };
        if w == 1 {
            return Some(v.clone());
        }
        if let Some(x) = self.neg_of(v) {
            return Some(x);
        }
        if let Some((_, c)) = int_of(v) {
            return Some(neg_const(w, c));
        }
        let i = v.as_inst()?;
        let one_use = self.users[i.0 as usize].len() == 1;
        if !one_use && !n.truly {
            return None;
        }
        let inst = self.f.inst(i).clone();
        let ty = inst.ty.clone();
        let konst = |c: u128| Value::Const(Constant::int(w, truncate(c, w)));
        // without going deeper
        match &inst.op {
            Op::Bin(BinOp::Add, _) => {
                let (a, b) = self.sorted(i, BinOp::Add);
                if int_of(&b).is_some_and(|(_, c)| c == 1) {
                    return Some(self.make(n, i, Op::Bin(BinOp::Xor, Flags::default()), ty, vec![a, konst(ones(w))], &self.neg_name(v)));
                }
            }
            Op::Bin(BinOp::Xor, _) if int_of(&inst.args[1]).is_some_and(|(_, c)| c == ones(w)) => {
                let x = inst.args[0].clone();
                return Some(self.make(n, i, Op::Bin(BinOp::Add, Flags::default()), ty, vec![x, konst(1)], &self.neg_name(v)));
            }
            Op::Bin(op @ (BinOp::AShr | BinOp::LShr), f) if int_of(&inst.args[1]).is_some_and(|(_, c)| c == u128::from(w - 1)) => {
                let flip = if *op == BinOp::AShr { BinOp::LShr } else { BinOp::AShr };
                let mut nf = Flags::default();
                nf.int.exact = f.int.exact;
                return Some(self.make(n, i, Op::Bin(flip, nf), ty, inst.args.clone(), &self.neg_name(v)));
            }
            Op::Cast(op @ (CastOp::SExt | CastOp::ZExt), _) if self.f.value_type(&inst.args[0]) == Type::I1 => {
                let flip = if *op == CastOp::SExt { CastOp::ZExt } else { CastOp::SExt };
                return Some(self.make(n, i, Op::Cast(flip, Flags::default()), ty, inst.args.clone(), &self.neg_name(v)));
            }
            Op::Select(fmf) => {
                if let (Some((_, t)), Some((_, e))) = (int_of(&inst.args[1]), int_of(&inst.args[2])) {
                    let args = vec![inst.args[0].clone(), neg_const(w, t), neg_const(w, e)];
                    return Some(self.make(n, i, Op::Select(*fmf), ty, args, &self.neg_name(v)));
                }
            }
            Op::Call(c) if one_use && matches!(&inst.args[0], Value::Const(Constant { kind: ConstKind::Global(s), .. }) if s.starts_with("llvm.scmp.") || s.starts_with("llvm.ucmp.")) => {
                let args = vec![inst.args[0].clone(), inst.args[2].clone(), inst.args[1].clone()];
                let call = crate::ir::Call { fty: c.fty.clone(), ..crate::ir::Call::default() };
                return Some(self.make(n, i, Op::Call(call), ty, args, ""));
            }
            _ => {}
        }
        if let Op::Bin(BinOp::Sub, f) = inst.op
            && (one_use || int_of(&inst.args[0]).is_some())
        {
            let args = vec![inst.args[1].clone(), inst.args[0].clone()];
            return Some(self.make(n, i, Op::Bin(BinOp::Sub, flags(false, nsw && f.int.nsw)), ty, args, &self.neg_name(v)));
        }
        if !one_use {
            return None;
        }
        match &inst.op {
            // 0 - (zext (X u>> (w-1))) -> sext (X s>> (w-1))
            Op::Cast(CastOp::ZExt, _) if n.truly => {
                let src = inst.args[0].clone();
                if let Some((BinOp::LShr, _, d)) = self.bin_of(&src)
                    && let Type::Int(sw) = self.f.value_type(&src)
                    && int_of(&self.arg(d, 1)).is_some_and(|(_, c)| c == u128::from(sw - 1))
                {
                    let s = Value::Const(Constant::int(sw, u128::from(sw - 1)));
                    let x = self.arg(d, 0);
                    let a = self.make(n, i, Op::Bin(BinOp::AShr, Flags::default()), Type::Int(sw), vec![x, s], "");
                    return Some(self.make(n, i, Op::Cast(CastOp::SExt, Flags::default()), ty, vec![a], ""));
                }
            }
            // y - ((x >> C) & 1) -> ((x << (w-1-C)) s>> (w-1)) + y
            Op::Bin(BinOp::And, _) if int_of(&inst.args[1]).is_some_and(|(_, c)| c == 1) => {
                let mut s = inst.args[0].clone();
                let through = self.f.inst(s.as_inst()?).clone();
                if let Op::Cast(CastOp::Trunc, _) = through.op {
                    if self.users[s.as_inst()?.0 as usize].len() != 1 {
                        return None;
                    }
                    s = through.args[0].clone();
                }
                if let Some((BinOp::LShr, _, d)) = self.bin_of(&s)
                    && (s == inst.args[0] || self.users[d.0 as usize].len() == 1)
                    && let Some((xw, c)) = int_of(&self.arg(d, 1))
                    && c < u128::from(xw)
                {
                    let x = self.arg(d, 0);
                    let top = u128::from(xw - 1);
                    let up = Value::Const(Constant::int(xw, top - c));
                    let r = self.make(n, i, Op::Bin(BinOp::Shl, Flags::default()), Type::Int(xw), vec![x, up], "");
                    let r = self.make(n, i, Op::Bin(BinOp::AShr, Flags::default()), Type::Int(xw), vec![r, Value::Const(Constant::int(xw, top))], "");
                    if xw == w {
                        return Some(r);
                    }
                    return Some(self.make(n, i, Op::Cast(CastOp::Trunc, Flags::default()), ty, vec![r], ""));
                }
            }
            Op::Bin(BinOp::SDiv, f) => {
                if let Some((_, c)) = int_of(&inst.args[1])
                    && c != 1u128 << (w - 1)
                    && c != 1
                {
                    let mut nf = Flags::default();
                    nf.int.exact = f.int.exact;
                    let args = vec![inst.args[0].clone(), neg_const(w, c)];
                    return Some(self.make(n, i, Op::Bin(BinOp::SDiv, nf), ty, args, &self.neg_name(v)));
                }
            }
            _ => {}
        }
        // going deeper
        match &inst.op {
            Op::Freeze => {
                let x = self.neg(n, &inst.args[0], nsw)?;
                Some(self.make(n, i, Op::Freeze, ty, vec![x], &self.neg_name(v)))
            }
            Op::Phi { blocks, fmf } => {
                let b = self.block[i.0 as usize]?;
                let mut args = Vec::with_capacity(inst.args.len());
                for (a, &from) in inst.args.iter().zip(blocks) {
                    // not of an induction variable
                    if self.dt.dominates(b, from) {
                        return None;
                    }
                    args.push(self.neg(n, a, nsw)?);
                }
                let phi = Op::Phi { blocks: blocks.clone(), fmf: *fmf };
                Some(self.make(n, i, phi, ty, args, &self.neg_name(v)))
            }
            Op::Select(fmf) => {
                let (t, e) = (inst.args[1].clone(), inst.args[2].clone());
                if self.neg_of(&t).as_ref() == Some(&e) || self.neg_of(&e).as_ref() == Some(&t) || self.sub_swapped(&t, &e) {
                    let drop = |s: &mut Self, x: &Value| {
                        if let Some(d) = x.as_inst() {
                            s.drop_poison_flags(d);
                        }
                    };
                    if self.neg_of(&e).as_ref() == Some(&t) {
                        drop(self, &e);
                    } else if self.neg_of(&t).as_ref() == Some(&e) {
                        drop(self, &t);
                    } else {
                        drop(self, &e);
                        drop(self, &t);
                    }
                    let args = vec![inst.args[0].clone(), e, t];
                    return Some(self.make(n, i, Op::Select(*fmf), ty, args, &self.neg_name(v)));
                }
                let t = self.neg(n, &t, nsw)?;
                let e = self.neg(n, &e, nsw)?;
                Some(self.make(n, i, Op::Select(*fmf), ty, vec![inst.args[0].clone(), t, e], &self.neg_name(v)))
            }
            Op::Cast(CastOp::Trunc, _) => {
                let x = self.neg(n, &inst.args[0], false)?;
                Some(self.make(n, i, Op::Cast(CastOp::Trunc, Flags::default()), ty, vec![x], &self.neg_name(v)))
            }
            Op::Bin(BinOp::Shl, f) => {
                let nsw = nsw && f.int.nsw;
                if let Some(x) = self.neg(n, &inst.args[0], nsw) {
                    return Some(self.make(n, i, Op::Bin(BinOp::Shl, flags(false, nsw)), ty, vec![x, inst.args[1].clone()], &self.neg_name(v)));
                }
                // shl X, C as mul X, 1 << C
                let (_, c) = int_of(&inst.args[1])?;
                if !n.truly || c >= u128::from(w) {
                    return None;
                }
                let m = konst(ones(w) << c);
                Some(self.make(n, i, Op::Bin(BinOp::Mul, flags(false, nsw)), ty, vec![inst.args[0].clone(), m], &self.neg_name(v)))
            }
            Op::Bin(op @ (BinOp::Or | BinOp::Add), f) => {
                if *op == BinOp::Or {
                    if !f.int.disjoint {
                        return None;
                    }
                    let (a, b) = self.sorted(i, BinOp::Or);
                    if int_of(&b).is_some_and(|(_, c)| c == 1) {
                        return Some(self.make(n, i, Op::Bin(BinOp::Xor, Flags::default()), ty, vec![a, konst(ones(w))], &self.neg_name(v)));
                    }
                }
                let mut negated = Vec::new();
                let mut kept = Vec::new();
                for a in &inst.args {
                    if let Some(x) = self.neg(n, a, false) {
                        negated.push(x);
                        continue;
                    }
                    if !n.truly {
                        return None;
                    }
                    kept.push(a.clone());
                }
                match (negated.len(), kept.len()) {
                    (2, _) => Some(self.make(n, i, Op::Bin(BinOp::Add, Flags::default()), ty, negated, &self.neg_name(v))),
                    (1, 1) => {
                        let args = vec![negated[0].clone(), kept[0].clone()];
                        Some(self.make(n, i, Op::Bin(BinOp::Sub, Flags::default()), ty, args, &self.neg_name(v)))
                    }
                    _ => None,
                }
            }
            Op::Bin(BinOp::Xor, _) => {
                let (a, b) = self.sorted(i, BinOp::Xor);
                let (_, c) = int_of(&b)?;
                if !n.truly {
                    return None;
                }
                let x = self.make(n, i, Op::Bin(BinOp::Xor, Flags::default()), ty.clone(), vec![a, konst(!c)], "");
                Some(self.make(n, i, Op::Bin(BinOp::Add, Flags::default()), ty, vec![x, konst(1)], &self.neg_name(v)))
            }
            Op::Bin(BinOp::Mul, f) => {
                let (a, b) = self.sorted(i, BinOp::Mul);
                let (negated, other) = if let Some(x) = self.neg(n, &b, false) {
                    (x, a)
                } else {
                    (self.neg(n, &a, false)?, b)
                };
                Some(self.make(n, i, Op::Bin(BinOp::Mul, flags(false, nsw && f.int.nsw)), ty, vec![negated, other], &self.neg_name(v)))
            }
            _ => None,
        }
    }

    /// Whether `a` is `X - Y` and `b` is `Y - X`.
    fn sub_swapped(&self, a: &Value, b: &Value) -> bool {
        match (self.bin_of(a), self.bin_of(b)) {
            (Some((BinOp::Sub, _, x)), Some((BinOp::Sub, _, y))) => {
                self.arg(x, 0) == self.arg(y, 1) && self.arg(x, 1) == self.arg(y, 0)
            }
            _ => false,
        }
    }

    /// LLVM's `dropPoisonGeneratingFlags` of `i`, of those of a binary operator.
    fn drop_poison_flags(&mut self, i: InstId) {
        if let Op::Bin(op, f) = self.f.inst(i).op {
            let fl = Flags { int: IntFlags::default(), ..f };
            if fl != f {
                self.f.inst_mut(i).op = Op::Bin(op, fl);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::super::check;

    #[test]
    fn negator() {
        check("instcombine", include_str!("../../../tests/opt/instcombine/negator.ll"), include_str!("../../../tests/opt/instcombine/negator.expected.ll"));
    }
}

