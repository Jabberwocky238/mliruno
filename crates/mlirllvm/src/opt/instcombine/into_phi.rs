//! LLVM's `foldOpIntoPhi` for a binary operator (from `foldBinOpIntoSelectOrPhi`): `op (phi
//! [a, A], [b, B]), C` as `phi [op a C, A], [op b C, B]` where each is simpler (`simplifyBinOp`
//! of the operands in the block it comes from), or all but one, which is then made at the end
//! of its block (one that only branches to the phi's, not by a back edge).
//!
//! Not (yet): `FoldOpIntoSelect`, the folds of the other instructions into a phi, the conditions
//! implied on an edge.

use alloc::vec;
use alloc::vec::Vec;

use super::super::simplify::{Query, RECURSION};
use super::{Act, Combiner};
use crate::ir::{BlockId, ConstKind, Constant, Inst, InstId, Op, Value};

impl Combiner<'_> {
    /// LLVM's `foldBinOpIntoSelectOrPhi`, of its phis: operand 0, then operand 1.
    pub(super) fn bin_into_phi(&mut self, i: InstId) -> Option<Act> {
        for k in 0..2 {
            if let Some(p) = self.arg(i, k).as_inst()
                && matches!(self.f.inst(p).op, Op::Phi { .. })
                && let Some(a) = self.op_into_phi(i, p)
            {
                return Some(a);
            }
        }
        None
    }

    /// LLVM's `foldOpIntoPhi` of binary `i` and its operand `pn`, a phi.
    fn op_into_phi(&mut self, i: InstId, pn: InstId) -> Option<Act> {
        let Op::Bin(op, flags) = self.f.inst(i).op else {
            return None;
        };
        let phi = self.f.inst(pn).clone();
        let Op::Phi { blocks, .. } = &phi.op else {
            return None;
        };
        if blocks.is_empty() {
            return None;
        }
        let pb = self.block[pn.0 as usize]?;
        let me = self.f.inst(i).clone();
        let one_use = self.users[pn.0 as usize].len() == 1;
        let identical = !one_use && {
            // LLVM's `isIdenticalTo`: the operation, its type, its operands (not the name)
            let same = |o: &Inst| o.op == me.op && o.ty == me.ty && o.args == me.args;
            if self.users_of(pn).iter().any(|&u| u != i && !same(self.f.inst(u))) {
                return None;
            }
            true
        };
        // the other operands phi-translatable
        for a in &me.args {
            if *a == Value::Inst(pn) {
                continue;
            }
            let Some(d) = a.as_inst() else { continue };
            let db = self.block[d.0 as usize]?;
            if matches!(self.f.inst(d).op, Op::Phi { .. }) && db == pb {
                continue;
            }
            if db != pb && self.dt.dominates(db, pb) {
                continue;
            }
            return None;
        }
        let translate = |s: &Self, a: &Value, k: usize, b: BlockId| -> Value {
            if *a == Value::Inst(pn) {
                return phi.args[k].clone();
            }
            if let Some(d) = a.as_inst()
                && let Op::Phi { blocks: bs, .. } = &s.f.inst(d).op
                && s.block[d.0 as usize] == Some(pb)
                && let Some(j) = bs.iter().position(|&x| x == b)
            {
                return s.f.inst(d).args[j].clone();
            }
            a.clone()
        };
        let mut values: Vec<Option<Value>> = Vec::new();
        let mut moved: Vec<usize> = Vec::new();
        let mut unsimplified = false;
        for (k, &b) in blocks.iter().enumerate() {
            let (x, y) = (translate(self, &me.args[0], k, b), translate(self, &me.args[1], k, b));
            let at = self.f.terminator(b)?;
            let q = Query { f: self.f, dt: &self.dt, at };
            if let Some(v) = q.bin(op, x, y, flags, RECURSION)
                && v != Value::Inst(pn)
                && !matches!(v, Value::Const(Constant { kind: ConstKind::Expr(_), .. }))
            {
                values.push(Some(v));
                continue;
            }
            if (!one_use && !identical) || unsimplified {
                return None;
            }
            unsimplified = true;
            // only into a block branching to the phi's, not by a back edge
            // not across a back edge: one to a block the reverse post-order has before (LLVM's
            // `isBackEdge`)
            let back = {
                let rpo = self.dt.rpo();
                let pos = |x: BlockId| rpo.iter().position(|&y| y == x);
                matches!((pos(pb), pos(b)), (Some(p), Some(q)) if p <= q)
            };
            if !matches!(self.f.inst(at).op, Op::Br(_)) || !self.dt.is_reachable(b) || back {
                return None;
            }
            values.push(None);
            moved.push(k);
        }
        for k in moved {
            let b = blocks[k];
            let args = vec![translate(self, &me.args[0], k, b), translate(self, &me.args[1], k, b)];
            let at = self.f.terminator(b)?;
            let clone = self.insert(Inst { op: me.op.clone(), ty: me.ty.clone(), args, name: None }, at);
            self.add(clone);
            values[k] = Some(Value::Inst(clone));
        }
        let args: Vec<Value> = values.into_iter().map(|v| v.expect("each incoming value")).collect();
        let name = self.f.inst_mut(pn).name.take();
        let new = self.insert(Inst { op: Op::Phi { blocks: blocks.clone(), fmf: Default::default() }, ty: me.ty.clone(), args, name }, pn);
        self.add(new);
        if identical {
            for u in self.users_of(pn) {
                if u != i && !self.dead[u.0 as usize] {
                    self.replace(u, Value::Inst(new));
                    self.erase(u);
                }
            }
        }
        Some(self.replace(i, Value::Inst(new)))
    }
}

#[cfg(test)]
mod tests {
    use super::super::super::check;

    #[test]
    fn not_across_a_back_edge() {
        check("instcombine", include_str!("../../../tests/opt/instcombine/philoop.ll"), include_str!("../../../tests/opt/instcombine/philoop.expected.ll"));
    }

    #[test]
    fn op_into_phi() {
        check("instcombine", include_str!("../../../tests/opt/instcombine/intophi.ll"), include_str!("../../../tests/opt/instcombine/intophi.expected.ll"));
    }
}
