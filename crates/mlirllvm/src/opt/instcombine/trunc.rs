//! `trunc` in `instcombine` (LLVM's `visitTrunc`), the part of it there is: the expression it
//! truncates computed in the narrower type, when every value of it can be
//! (`canEvaluateTruncated`, `EvaluateInDifferentType`), or, failing that, in twice that width.
//!
//! Not (yet): `SimplifyDemandedInstructionBits`, the folds of `trunc` to `i1`, of shifts, of
//! `abs` and the min / max intrinsics, the cast-of-cast and select / phi folds of
//! `commonCastTransforms`.

use alloc::collections::BTreeMap;
use alloc::vec::Vec;

use super::super::known::sign_bits;
use super::{Act, Combiner, int_of};
use crate::ir::{
    BinOp, CastOp, Constant, Flags, Inst, InstId, Op, Type, Value, max_exponent, truncate,
};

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
    fn should_change(&self, from: u32, to: u32) -> bool {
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
            let v = self.evaluate(&src, dw, &mut BTreeMap::new());
            return self.replace(i, v);
        }
        // twice the width: the truncation stays, but narrower
        let nw = dw * 2;
        if nw < sw && self.should_change(sw, nw) && self.can_truncate(&src, nw) {
            let v = self.evaluate(&src, nw, &mut BTreeMap::new());
            return Act::New(alloc::boxed::Box::new(Inst {
                op: Op::Cast(CastOp::Trunc, Flags::default()),
                ty: Type::Int(dw),
                args: alloc::vec![v],
                name: None,
            }));
        }
        Act::Nothing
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

    /// LLVM's `EvaluateInDifferentType` (to a narrower integer type).
    fn evaluate(&mut self, v: &Value, w: u32, done: &mut BTreeMap<InstId, Value>) -> Value {
        let i = match v {
            Value::Const(c) => {
                let (_, x) = int_of(&Value::Const(c.clone())).expect("an integer");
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
                let l = self.evaluate(&inst.args[0], w, done);
                let r = self.evaluate(&inst.args[1], w, done);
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
                let t = self.evaluate(&inst.args[1], w, done);
                let e = self.evaluate(&inst.args[2], w, done);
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
                    .map(|a| self.evaluate(a, w, done))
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
