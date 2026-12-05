//! `freeze` in `instcombine` (LLVM's `visitFreeze`), the part of it there is: simplified
//! (`simplifyFreezeInst`); of a phi of a recurrence, moved to its start value, the flags that
//! make poison dropped along the way back to the phi (`foldFreezeIntoRecurrence`).
//!
//! Not (yet): `foldOpIntoPhi`, `pushFreezeToPreventPoisonFromPropagating`, `freeze undef` as a
//! constant, `freezeOtherUses`.

use alloc::format;
use alloc::vec;
use alloc::vec::Vec;

use super::super::poison::{Facts, can_create_poison_unflagged, without_poison_flags};
use super::{Act, Combiner};
use crate::ir::{InstId, Op, Type, Value};

/// How many values the walk back to the phi looks at.
const LIMIT: usize = 32;

impl Combiner<'_> {
    pub(super) fn freeze(&mut self, i: InstId) -> Act {
        let Value::Inst(pn) = self.arg(i, 0) else { return Act::Nothing };
        if !matches!(self.f.inst(pn).op, Op::Phi { .. }) {
            return Act::Nothing;
        }
        self.freeze_recurrence(i, pn).unwrap_or(Act::Nothing)
    }

    /// LLVM's `foldFreezeIntoRecurrence` of `freeze` `i` of phi `pn`.
    fn freeze_recurrence(&mut self, i: InstId, pn: InstId) -> Option<Act> {
        let pb = self.block[pn.0 as usize]?;
        let Op::Phi { blocks, .. } = self.f.inst(pn).op.clone() else { return None };
        let args = self.f.inst(pn).args.clone();
        let mut start: Option<usize> = None;
        let mut work: Vec<Value> = Vec::new();
        for (k, (a, &b)) in args.iter().zip(&blocks).enumerate() {
            if self.dt.dominates(pb, b) {
                work.push(a.clone());
                continue;
            }
            if start.is_some() {
                return None;
            }
            start = Some(k);
        }
        let k = start?;
        if work.is_empty() {
            return None;
        }
        let (sv, sb) = (args[k].clone(), blocks[k]);
        let facts = Facts::new(self.f, &self.dt);
        let start_needs_freeze = !facts.not_undef_or_poison(&sv, None);
        if start_needs_freeze && self.f.terminator(sb).is_some_and(|t| sv == Value::Inst(t)) {
            return None;
        }
        let mut visited: Vec<Value> = Vec::new();
        let mut drop: Vec<InstId> = Vec::new();
        while let Some(v) = work.pop() {
            if visited.contains(&v) {
                continue;
            }
            visited.push(v.clone());
            if visited.len() > LIMIT {
                return None;
            }
            if v == Value::Inst(pn) || facts.not_undef_or_poison(&v, None) {
                continue;
            }
            let Value::Inst(d) = v else { return None };
            let inst = self.f.inst(d);
            if can_create_poison_unflagged(&inst.op, &inst.args) {
                return None;
            }
            drop.push(d);
            work.extend(inst.args.iter().cloned());
        }
        for d in drop {
            let op = without_poison_flags(&self.f.inst(d).op);
            if op != self.f.inst(d).op {
                self.f.inst_mut(d).op = op;
                self.push(d);
            }
        }
        if start_needs_freeze {
            let t = self.f.terminator(sb)?;
            let name = format!("{}.fr", super::super::simplifycfg::value_name(self.f, &sv));
            let ty: Type = self.f.value_type(&sv);
            let at = self.at;
            self.at = t;
            let fr = self.build(Op::Freeze, ty, vec![sv], &name);
            self.at = at;
            self.replace_operand(pn, k, fr);
        }
        Some(self.replace(i, Value::Inst(pn)))
    }
}

#[cfg(test)]
mod tests {
    use super::super::super::check;

    #[test]
    fn freeze_of_a_recurrence() {
        check("instcombine", include_str!("../../../tests/opt/instcombine/freeze.ll"), include_str!("../../../tests/opt/instcombine/freeze.expected.ll"));
    }
}
