//! Stores in `instcombine` (LLVM's `visitStoreInst`), the part of it there is: a store into an
//! `alloca` nothing else uses or into constant memory goes; the store just before to the same
//! place goes (`X = load P; store X, P` goes itself); `store undef` goes; and a store ending a
//! block that branches on is merged with the other way's store into the block both go to
//! (`mergeStoreIntoSuccessor`, a `phi` named `storemerge` of the two values).
//!
//! Not (yet): `combineStoreToValueType`, `unpackStoreToAggregate`, `replaceGEPIdxWithZero`,
//! stores through null or undef, merging values of different types.

use alloc::string::String;
use alloc::vec;

use super::{Act, Combiner, is_undef};
use crate::ir::{BlockId, Inst, InstId, Op, Value};

/// LLVM's scan limit for the dead store just before.
const SCAN_INSTS: usize = 6;

impl Combiner<'_> {
    /// LLVM's `visitStoreInst`.
    pub(super) fn store(&mut self, i: InstId) -> Act {
        let Op::Store { volatile, atomic, .. } = &self.f.inst(i).op else { return Act::Nothing };
        // not volatile, unordered at most
        if *volatile || atomic.as_ref().is_some_and(|a| a.ordering != crate::ir::Ordering::Unordered) {
            return Act::Nothing;
        }
        let is_atomic = atomic.is_some();
        let (val, ptr) = (self.arg(i, 0), self.arg(i, 1));
        // into an alloca (or a gep of one) nothing else uses
        if let Value::Inst(p) = ptr
            && self.users[p.0 as usize].len() == 1
        {
            let alloca = |c: &Self, v: &Value| matches!(v, Value::Inst(a) if matches!(c.f.inst(*a).op, Op::Alloca { .. }));
            let gep_of_alloca = matches!(self.f.inst(p).op, Op::Gep { .. })
                && alloca(self, &self.f.inst(p).args[0])
                && matches!(&self.f.inst(p).args[0], Value::Inst(a) if self.users[a.0 as usize].len() == 1);
            if alloca(self, &ptr) || gep_of_alloca {
                self.erase(i);
                return Act::Nothing;
            }
        }
        if self.constant_memory(&ptr) {
            self.erase(i);
            return Act::Nothing;
        }
        // the store just before to the same place
        let b = self.block[i.0 as usize].expect("in a block");
        let insts = self.f.block(b).insts.clone();
        let pos = insts.iter().position(|&x| x == i).expect("in its block");
        for &p in insts[..pos].iter().rev().take(SCAN_INSTS) {
            let prev = self.f.inst(p);
            match &prev.op {
                Op::Store { volatile, atomic, .. } => {
                    let unordered = !*volatile && atomic.as_ref().is_none_or(|a| a.ordering == crate::ir::Ordering::Unordered);
                    if unordered && prev.args[1] == ptr && self.f.value_type(&prev.args[0]) == self.f.value_type(&val) {
                        self.push(i);
                        self.erase(p);
                        return Act::Nothing;
                    }
                    break;
                }
                Op::Load { .. } => {
                    if val == Value::Inst(p) && prev.args[0] == ptr {
                        self.erase(i);
                        return Act::Nothing;
                    }
                    break;
                }
                _ if self.touches_memory(p) => break,
                _ => {}
            }
        }
        if is_undef(&val) {
            self.erase(i);
            return Act::Nothing;
        }
        if is_atomic {
            return Act::Nothing;
        }
        // second to last before an unconditional branch
        if let Some(&next) = insts.get(pos + 1)
            && let Op::Br(dest) = self.f.inst(next).op
        {
            self.merge_into_successor(i, b, dest);
        }
        Act::Nothing
    }

    /// Whether `i` may read or write memory or throw (calls all taken to).
    fn touches_memory(&self, i: InstId) -> bool {
        matches!(
            self.f.inst(i).op,
            Op::Load { .. } | Op::Store { .. } | Op::Call(_) | Op::Invoke { .. } | Op::AtomicRmw { .. } | Op::CmpXchg { .. } | Op::Fence(_) | Op::VaArg
        )
    }

    /// LLVM's `mergeStoreIntoSuccessor`: store `si` of block `sb`, which branches to `dest`.
    fn merge_into_successor(&mut self, si: InstId, sb: BlockId, dest: BlockId) -> bool {
        // exactly two edges into dest
        let mut preds = vec![];
        for &b in &self.f.layout {
            for s in self.f.successors(b) {
                if s == dest {
                    preds.push(b);
                }
            }
        }
        if preds.len() != 2 {
            return false;
        }
        let Some(&other) = preds.iter().find(|&&p| p != sb) else { return false };
        if sb == dest || other == dest {
            return false;
        }
        let Some(br) = self.f.terminator(other) else { return false };
        let other_insts = self.f.block(other).insts.clone();
        if other_insts.len() < 2 {
            return false;
        }
        let me = self.f.inst(si).clone();
        let mergeable = |c: &Self, o: InstId| {
            let oi = c.f.inst(o);
            matches!(oi.op, Op::Store { .. }) && oi.args[1] == me.args[1] && oi.op == me.op && c.f.value_type(&oi.args[0]) == c.f.value_type(&me.args[0])
        };
        let other_store = match self.f.inst(br).op {
            Op::Br(_) => {
                let o = other_insts[other_insts.len() - 2];
                if !mergeable(self, o) {
                    return false;
                }
                o
            }
            Op::CondBr(t, e) => {
                if t != sb && e != sb {
                    return false;
                }
                let mut found = None;
                for &o in other_insts.iter().rev() {
                    if mergeable(self, o) {
                        found = Some(o);
                        break;
                    }
                    if self.touches_memory(o) || o == other_insts[0] {
                        return false;
                    }
                }
                let Some(o) = found else { return false };
                // nothing before the store in its block reads or writes what it stores
                for &x in &self.f.block(sb).insts {
                    if x == si {
                        break;
                    }
                    if self.touches_memory(x) {
                        return false;
                    }
                }
                o
            }
            _ => return false,
        };
        let mut merged = self.arg(other_store, 0);
        if merged != me.args[0] {
            let name = self.unique("storemerge");
            let phi = Inst {
                op: Op::Phi { blocks: vec![sb, other], fmf: Default::default() },
                ty: self.f.value_type(&me.args[0]),
                args: vec![me.args[0].clone(), merged],
                name: Some(name),
            };
            let first = self.f.block(dest).insts[0];
            let p = self.insert(phi, first);
            self.push(p);
            merged = Value::Inst(p);
        }
        let at = self.f.block(dest).insts.iter().copied().find(|&x| !self.f.is_phi(x)).expect("a terminator");
        let store = Inst { op: me.op.clone(), ty: me.ty.clone(), args: vec![merged, me.args[1].clone()], name: None::<String> };
        let n = self.insert(store, at);
        self.push(n);
        self.erase(si);
        self.erase(other_store);
        true
    }
}

#[cfg(test)]
mod tests {
    use super::super::super::check;

    #[test]
    fn stores() {
        check("instcombine", include_str!("../../../tests/opt/instcombine/store.ll"), include_str!("../../../tests/opt/instcombine/store.expected.ll"));
    }
}
