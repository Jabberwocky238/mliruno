//! LLVM's scalar PRE (`performPRE`, `performScalarPRE`), run once GVN's walks change nothing,
//! with their numbers: an instruction whose value (its number translated through the block's
//! `phi`s, `phiTranslate`) is available at the end of every predecessor but one is computed at
//! the end of that one (`<name>.pre`) when its operands are, and the values joined by a `phi`
//! (`<name>.pre-phi`) that replaces it; or only joined when every predecessor has it.
//!
//! A critical edge to the predecessor lacking it is split once the blocks are done
//! (`splitCriticalEdges`), and the walk run again. Not (yet): calls.

use alloc::collections::BTreeSet;
use alloc::format;
use alloc::string::String;
use alloc::vec;
use alloc::vec::Vec;

use super::super::earlycse::and_flags;
use super::super::effects::call_is;
use super::super::simplifycfg::safe_to_speculate;
use super::State;
use crate::ir::{BlockId, FastMath, Function, Inst, InstId, Module, Op, Type, Value};

impl State<'_> {
    /// LLVM's `performPRE`: each block but the entry and EH pads, depth first, each instruction.
    pub(super) fn pre(&mut self, f: &mut Function, module: &Module) -> bool {
        // nothing is done where every block has one predecessor at most and no phi (the CFG
        // is the walk's)
        let dt = self.dt;
        if self.pre_numbers.is_empty() && dt.rpo().iter().all(|&b| dt.preds(b).len() <= 1 && !f.block(b).insts.first().is_some_and(|&x| f.is_phi(x))) {
            return false;
        }
        let mut rank = vec![usize::MAX; f.blocks.len()];
        for (k, &b) in dt.rpo().iter().enumerate() {
            rank[b.0 as usize] = k;
        }
        let mut names: Option<BTreeSet<String>> = None;
        let mut changed = false;
        for b in depth_first(f, self.entry) {
            if b == self.entry || f.block(b).insts.first().is_some_and(|&i| f.inst(i).op.is_eh_pad()) {
                continue;
            }
            // a predecessor unreachable or by a back edge: nothing here is done (as LLVM finds
            // for each instruction)
            // as in the function: one predecessor at most and no phi
            if dt.preds(b).len() <= 1 && self.pre_numbers.is_empty() && !f.block(b).insts.first().is_some_and(|&x| f.is_phi(x)) {
                continue;
            }
            // each block's predecessors as LLVM lists them (its use list): the newest branch
            // first
            let ps: Vec<BlockId> = dt.preds(b).iter().rev().copied().collect();
            if ps.iter().any(|&p| !dt.is_reachable(p) || rank[p.0 as usize] >= rank[b.0 as usize]) {
                continue;
            }
            for i in f.block(b).insts.clone() {
                if !self.uses.is_dead(i) {
                    changed |= self.scalar_pre(f, module, &rank, &ps, &mut names, b, i);
                }
            }
        }
        // splitCriticalEdges: the last recorded first
        let mut split = false;
        while let Some((p, b)) = self.to_split.pop() {
            split |= self.split_edge(f, p, b).is_some();
        }
        changed | split
    }

    /// LLVM's `performScalarPRE` of `i`, in `b`.
    #[allow(clippy::too_many_arguments)]
    fn scalar_pre(&mut self, f: &mut Function, module: &Module, rank: &[usize], preds: &[BlockId], names: &mut Option<BTreeSet<String>>, b: BlockId, i: InstId) -> bool {
        // what is numbered as an expression, but compares and geps
        let inst = f.inst(i);
        let eligible = matches!(
            inst.op,
            Op::Bin(..) | Op::FNeg(_) | Op::Cast(..) | Op::Select(_) | Op::Freeze | Op::ExtractElement | Op::InsertElement | Op::ShuffleVector(_) | Op::InsertValue(_) | Op::ExtractValue(_)
        );
        if !eligible || inst.ty == Type::Void {
            return false;
        }
        let Some(num) = self.vn.get(&Value::Inst(i)) else { return false };
        // no phi: the number is itself in each predecessor, where a leader of it is not when
        // they all are in this block; nor, with one predecessor, when one there would have
        // replaced `i` in the walk (unless PRE has made one since)
        if !f.block(b).insts.first().is_some_and(|&x| f.is_phi(x))
            && (self.leaders.get(&num).is_none_or(|l| l.iter().all(|(_, at)| *at == b))
                || (preds.len() == 1 && !self.pre_numbers.contains(&num)))
        {
            return false;
        }
        let (mut with, mut without) = (0, 0);
        let mut pre_pred = None;
        let mut pred_map: Vec<(Option<Value>, BlockId)> = Vec::new();
        for &p in preds {
            if !self.dt.is_reachable(p) || rank[p.0 as usize] >= rank[b.0 as usize] {
                without = 2;
                break;
            }
            let t = self.translate_cached(f, p, b, num);
            match self.find_leader(p, t) {
                None => {
                    pred_map.push((None, p));
                    pre_pred = Some(p);
                    without += 1;
                }
                Some(v) if v == Value::Inst(i) => {
                    without = 2;
                    break;
                }
                Some(v) => {
                    pred_map.push((Some(v), p));
                    with += 1;
                }
            }
        }
        if without > 1 || with == 0 {
            return false;
        }
        let mut pre_inst = None;
        if let Some(p) = pre_pred {
            if !safe_to_speculate(f.inst(i)) && self.after_implicit_control_flow(f, module, b, i) {
                return false;
            }
            // not across an indirectbr; a critical edge: split once PRE is done, and tried again
            let Some(t) = f.terminator(p) else { return false };
            if matches!(f.inst(t).op, Op::IndirectBr(_)) {
                return false;
            }
            if f.inst(t).op.successors().len() > 1 {
                if !self.to_split.contains(&(p, b)) {
                    self.to_split.push((p, b));
                }
                return false;
            }
            let Some(n) = self.pre_insert(f, names, i, p, b) else { return false };
            pre_inst = Some(n);
        }
        let name = format!("{}.pre-phi", f.inst(i).name.clone().unwrap_or_default());
        let mut blocks = Vec::new();
        let mut args = Vec::new();
        for (v, p) in pred_map {
            match v {
                Some(v) => {
                    // LLVM's `patchReplacementInstruction`
                    if let Value::Inst(k) = v {
                        let from = f.inst(i).op.clone();
                        and_flags(&mut f.inst_mut(k).op, &from);
                    }
                    args.push(v);
                }
                None => args.push(Value::Inst(pre_inst.expect("made in the predecessor"))),
            }
            blocks.push(p);
        }
        let ty = f.inst(i).ty.clone();
        let fmf = FastMath::default();
        let phi_name = Some(unique(f, names, &name));
        let phi = f.new_inst(Inst { op: Op::Phi { blocks, fmf }, ty, args, name: phi_name });
        f.block_mut(b).insts.insert(0, phi);
        self.uses.insert(f, phi, b);
        self.vn.set(&Value::Inst(phi), num);
        self.vn.phis.insert(num, phi);
        // LLVM's `eraseTranslateCacheEntry`
        for &p in preds {
            self.translated.remove(&(num, p));
        }
        self.insert_leader(num, Value::Inst(phi), b);
        self.pre_numbers.insert(num);
        self.uses.replace(f, i, &Value::Inst(phi));
        self.erase_leader(num, &Value::Inst(i), b);
        if let Some(n) = f.inst_mut(i).name.take()
            && let Some(names) = names
        {
            names.remove(&n);
        }
        self.uses.erase(f, i);
        true
    }

    /// LLVM's `performScalarPREInsertion`: a copy of `i` at the end of `pred`, its operands
    /// translated and available there.
    fn pre_insert(&mut self, f: &mut Function, names: &mut Option<BTreeSet<String>>, i: InstId, pred: BlockId, b: BlockId) -> Option<InstId> {
        let mut inst = f.inst(i).clone();
        for a in inst.args.iter_mut() {
            if !matches!(a, Value::Inst(_)) {
                continue;
            }
            let n = self.vn.get(a)?;
            let t = self.translate_cached(f, pred, b, n);
            *a = self.find_leader(pred, t)?;
        }
        // a clone has no name (LLVM's `clone`)
        inst.name = Some(unique(f, names, ".pre"));
        let at = f.terminator(pred)?;
        let n = f.new_inst(inst);
        let insts = &mut f.block_mut(pred).insts;
        let k = insts.iter().position(|&x| x == at)?;
        insts.insert(k, n);
        self.uses.insert(f, n, pred);
        let num = self.number(f, &Value::Inst(n));
        self.insert_leader(num, Value::Inst(n), pred);
        self.pre_numbers.insert(num);
        Some(n)
    }

    /// LLVM's `phiTranslate`: [`Self::translate`] kept for each number and predecessor
    /// (`PhiTranslateTable`).
    fn translate_cached(&mut self, f: &Function, pred: BlockId, phi_block: BlockId, num: u32) -> u32 {
        if let Some(&t) = self.translated.get(&(num, pred)) {
            return t;
        }
        let t = self.translate(f, pred, phi_block, num);
        self.translated.insert((num, pred), t);
        t
    }

    /// LLVM's `phiTranslateImpl`: the number of what `num` is at the end of `pred`, by the
    /// `phi`s of `phi_block`.
    fn translate(&mut self, f: &Function, pred: BlockId, phi_block: BlockId, num: u32) -> u32 {
        if let Some(&p) = self.vn.phis.get(&num) {
            if self.uses.block(p) != Some(phi_block) {
                return num;
            }
            let Op::Phi { blocks, .. } = &f.inst(p).op else { return num };
            for (k, &from) in blocks.iter().enumerate() {
                if from == pred
                    && let Some(t) = self.vn.get(&f.inst(p).args[k])
                {
                    return t;
                }
            }
            return num;
        }
        // LLVM's `areAllValsInBB`
        if !self.leaders.get(&num).is_none_or(|l| l.iter().all(|(_, at)| *at == phi_block)) {
            return num;
        }
        let Some(mut e) = self.vn.expr_of_number(num) else { return num };
        for a in e.args.iter_mut() {
            *a = self.translate_cached(f, pred, phi_block, *a);
        }
        match &mut e.op {
            Op::Bin(op, _) if op.is_commutative() && e.args[0] > e.args[1] => e.args.swap(0, 1),
            Op::ICmp(p, _) if e.args[0] > e.args[1] => {
                e.args.swap(0, 1);
                *p = p.swapped();
            }
            Op::FCmp(p, _) if e.args[0] > e.args[1] => {
                e.args.swap(0, 1);
                *p = super::super::earlycse::fswapped(*p);
            }
            _ => {}
        }
        self.vn.find(&e).unwrap_or(num)
    }

    /// LLVM's `LeaderMap::erase`.
    fn erase_leader(&mut self, num: u32, v: &Value, b: BlockId) {
        if let Some(list) = self.leaders.get_mut(&num)
            && let Some(k) = list.iter().position(|(x, at)| x == v && *at == b)
        {
            list.remove(k);
        }
    }

    /// LLVM's `isDominatedByICFIFromSameBlock`: something before `i` in `b` that may not go on.
    pub(super) fn after_implicit_control_flow(&self, f: &Function, module: &Module, b: BlockId, i: InstId) -> bool {
        for &x in &f.block(b).insts {
            if x == i {
                return false;
            }
            if self.uses.is_dead(x) {
                continue;
            }
            let transfers = match &f.inst(x).op {
                Op::Ret | Op::Unreachable | Op::Resume => false,
                Op::Load { volatile, .. } | Op::Store { volatile, .. } => !volatile,
                Op::Call(_) | Op::Invoke { .. } => call_is(module, f, x, "nounwind") && call_is(module, f, x, "willreturn"),
                _ => true,
            };
            if !transfers {
                return true;
            }
        }
        false
    }
}

/// The blocks from `entry`, depth first, each before its successors (LLVM's `depth_first`).
fn depth_first(f: &Function, entry: BlockId) -> Vec<BlockId> {
    let mut seen = vec![false; f.blocks.len()];
    let mut out = Vec::new();
    let mut stack: Vec<(BlockId, Vec<BlockId>, usize)> = Vec::new();
    seen[entry.0 as usize] = true;
    out.push(entry);
    stack.push((entry, f.successors(entry), 0));
    while let Some((_, succs, k)) = stack.last_mut() {
        if *k == succs.len() {
            stack.pop();
            continue;
        }
        let s = succs[*k];
        *k += 1;
        if !seen[s.0 as usize] {
            seen[s.0 as usize] = true;
            out.push(s);
            stack.push((s, f.successors(s), 0));
        }
    }
    out
}

fn unique(f: &mut Function, names: &mut Option<BTreeSet<String>>, base: &str) -> String {
    let names = names.get_or_insert_with(|| f.names());
    let n = f.unique_name(base, names);
    names.insert(n.clone());
    n
}

#[cfg(test)]
mod tests {
    use super::super::super::check;

    #[test]
    fn critical_edge() {
        check("gvn", include_str!("../../../tests/opt/gvn/critedge.ll"), include_str!("../../../tests/opt/gvn/critedge.expected.ll"));
    }

    #[test]
    fn scalar_pre() {
        check("gvn", include_str!("../../../tests/opt/gvn/pre.ll"), include_str!("../../../tests/opt/gvn/pre.expected.ll"));
    }
}
