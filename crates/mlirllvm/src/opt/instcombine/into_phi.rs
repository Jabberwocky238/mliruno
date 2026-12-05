//! LLVM's `foldOpIntoPhi` for a binary operator (from `foldBinOpIntoSelectOrPhi`): `op (phi
//! [a, A], [b, B]), C` as `phi [op a C, A], [op b C, B]` where each is simpler (`simplifyBinOp`
//! of the operands in the block it comes from), or all but one, which is then made at the end
//! of its block (one that only branches to the phi's, not by a back edge).
//!
//! `FoldOpIntoSelect` of a binary operator too: `op (select C, T, F), K` as `select C, (op T K),
//! (op F K)` where one at least simplifies (the select of one use, not of booleans).
//!
//! Not (yet): the folds of the other instructions into a phi or a select, the conditions implied
//! on an edge or by the select's condition.

use alloc::vec;
use alloc::vec::Vec;

use super::super::simplify::{Query, RECURSION};
use super::{Act, Combiner};
use crate::ir::{BlockId, ConstKind, Constant, Inst, InstId, Op, Value};

impl Combiner<'_> {
    /// LLVM's `foldBinOpIntoSelectOrPhi`, of its phis: operand 0, then operand 1.
    pub(super) fn bin_into_phi(&mut self, i: InstId) -> Option<Act> {
        // FoldOpIntoSelect: op (select C, T, F), K
        if self.arg(i, 1).as_const().is_some()
            && let Some(s) = self.arg(i, 0).as_inst()
            && matches!(self.f.inst(s).op, Op::Select(_))
        {
            return self.op_into_select(i, s);
        }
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

    /// LLVM's `FoldOpIntoSelect` of binary `i` (its operand 1 a constant) and its operand 0 `s`,
    /// a select of one use: `select C, (op T K), (op F K)` where one of them at least simplifies;
    /// the other made before `i` (unnamed).
    fn op_into_select(&mut self, i: InstId, s: InstId) -> Option<Act> {
        let Op::Bin(op, flags) = self.f.inst(i).op else { return None };
        let sel = self.f.inst(s).clone();
        if self.users[s.0 as usize].len() != 1 || sel.ty.scalar() == &crate::ir::Type::I1 {
            return None;
        }
        let k = self.arg(i, 1);
        let simplified = |me: &Self, arm: &Value| me.query(i).bin(op, arm.clone(), k.clone(), flags, RECURSION);
        let (t, e) = (simplified(self, &sel.args[1]), simplified(self, &sel.args[2]));
        if t.is_none() && e.is_none() {
            return None;
        }
        self.at = i;
        let ty = self.f.inst(i).ty.clone();
        let arm = |me: &mut Self, v: Option<Value>, a: &Value| v.unwrap_or_else(|| me.build(Op::Bin(op, flags), ty.clone(), vec![a.clone(), k.clone()], ""));
        let t = arm(self, t, &sel.args[1]);
        let e = arm(self, e, &sel.args[2]);
        Some(Act::New(alloc::boxed::Box::new(Inst { op: sel.op.clone(), ty, args: vec![sel.args[0].clone(), t, e], name: None })))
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
    fn op_into_select() {
        check("instcombine", include_str!("../../../tests/opt/instcombine/opselect.ll"), include_str!("../../../tests/opt/instcombine/opselect.expected.ll"));
    }

    #[test]
    fn op_into_phi() {
        check("instcombine", include_str!("../../../tests/opt/instcombine/intophi.ll"), include_str!("../../../tests/opt/instcombine/intophi.expected.ll"));
    }
}
