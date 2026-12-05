//! LLVM's `visitInsertValueInst`: an `insertvalue` a later one of the chain overwrites gone; an
//! aggregate taken apart and put back together the aggregate itself
//! (`foldAggregateConstructionIntoAggregateReuse`), or, of values from several blocks, a `phi`
//! of the aggregates there (`.merged`), those of the blocks without one put together at their
//! end.
//!
//! And of LLVM's `visitPHINode`, `foldPHIArgOpIntoPHI` of `extractvalue`s:
//! `phi [extractvalue a, n], [extractvalue b, n]` as `extractvalue (phi [a], [b]), n`.

use alloc::vec;
use alloc::vec::Vec;

use super::super::simplify::insert_const;
use super::{Act, Combiner};
use crate::ir::{BlockId, Constant, Inst, InstId, Op, Type, Value};

/// What a search for the aggregate an element comes from found (LLVM's
/// `AggregateDescription`).
#[derive(Clone, PartialEq)]
enum Source {
    NotFound,
    Found(Value),
    Mismatch,
}

impl Combiner<'_> {
    /// LLVM's `visitInsertValueInst` after `simplifyInsertValueInst`.
    pub(super) fn insert_value(&mut self, i: InstId) -> Act {
        let Op::InsertValue(first) = self.f.inst(i).op.clone() else { return Act::Nothing };
        // a chain of single uses overwriting the same element
        let mut v = i;
        for _ in 0..10 {
            let [u] = self.users[v.0 as usize][..] else { break };
            let Op::InsertValue(idx) = &self.f.inst(u).op else { break };
            if self.f.inst(u).args[0] != Value::Inst(v) {
                break;
            }
            if *idx == first {
                let agg = self.arg(i, 0);
                return self.replace(i, agg);
            }
            v = u;
        }
        self.aggregate_reuse(i).unwrap_or(Act::Nothing)
    }

    /// `b`'s predecessors in LLVM's order: its first phi's, or the use list's.
    fn llvm_preds(&self, b: BlockId) -> Vec<BlockId> {
        if let Some(&first) = self.f.block(b).insts.first()
            && let Op::Phi { blocks, .. } = &self.f.inst(first).op
        {
            return blocks.clone();
        }
        self.dt.preds(b).iter().rev().copied().collect()
    }

    /// LLVM's `visitPHINode` after `simplifyInstruction`, the part of it there is: operands all
    /// `extractvalue`s (the first of one user) pulled through the phi; the incoming blocks put in
    /// the block's order (`PredOrder`); a phi identical to another of the block replaced by it.
    pub(super) fn phi(&mut self, pn: InstId) -> Option<Act> {
        let args = &self.f.inst(pn).args;
        if let (Some(a), Some(b)) = (args.first().and_then(Value::as_inst), args.get(1).and_then(Value::as_inst))
            && core::mem::discriminant(&self.f.inst(a).op) == core::mem::discriminant(&self.f.inst(b).op)
            && self.one_user(a)
            && matches!(self.f.inst(a).op, Op::ExtractValue(_))
            && let Some(act) = self.phi_of_extracts(pn)
        {
            return Some(act);
        }
        let b = self.block[pn.0 as usize]?;
        let Op::Phi { blocks, .. } = &self.f.inst(pn).op else { return None };
        let blocks = blocks.clone();
        // the incoming blocks in the order of the block's first phi visited
        match self.pred_order.get(&b) {
            Some(order) if order.len() == blocks.len() => {
                let order = order.clone();
                let mut cur = blocks;
                for k in 0..cur.len() {
                    if cur[k] == order[k] {
                        continue;
                    }
                    let Some(j) = cur.iter().position(|&x| x == order[k]) else { continue };
                    cur.swap(k, j);
                    let inst = self.f.inst_mut(pn);
                    inst.args.swap(k, j);
                    if let Op::Phi { blocks, .. } = &mut inst.op {
                        blocks.swap(k, j);
                    }
                    self.changed = true;
                }
            }
            Some(_) => {}
            None => {
                self.pred_order.insert(b, blocks);
            }
        }
        // an identical phi in the block (`isIdenticalToWhenDefined`)
        let me = self.f.inst(pn).clone();
        let other = self.f.block(b).insts.iter().copied().take_while(|&x| matches!(self.f.inst(x).op, Op::Phi { .. })).find(|&x| {
            let o = self.f.inst(x);
            x != pn && !self.dead[x.0 as usize] && o.op == me.op && o.ty == me.ty && o.args == me.args
        });
        other.map(|x| self.replace(pn, Value::Inst(x)))
    }

    /// `hasOneUser`: used, all its uses by one instruction.
    fn one_user(&self, i: InstId) -> bool {
        let us = &self.users[i.0 as usize];
        !us.is_empty() && us.iter().all(|&u| u == us[0])
    }

    /// LLVM's `foldPHIArgExtractValueInstructionIntoPHI`.
    fn phi_of_extracts(&mut self, pn: InstId) -> Option<Act> {
        let phi = self.f.inst(pn).clone();
        let Op::Phi { blocks, .. } = &phi.op else { return None };
        let first = phi.args[0].as_inst()?;
        let Op::ExtractValue(idx) = self.f.inst(first).op.clone() else { return None };
        let agg_ty = self.f.value_type(&self.f.inst(first).args[0]);
        let mut aggs: Vec<Value> = Vec::with_capacity(phi.args.len());
        for (k, v) in phi.args.iter().enumerate() {
            let e = v.as_inst()?;
            let inst = self.f.inst(e);
            let Op::ExtractValue(other) = &inst.op else { return None };
            if k > 0 && (!self.one_user(e) || *other != idx || self.f.value_type(&inst.args[0]) != agg_ty) {
                return None;
            }
            aggs.push(inst.args[0].clone());
        }
        let b = self.block[pn.0 as usize]?;
        // a value of the aggregates, named after the first's
        let base = alloc::format!("{}.pn", self.f.value_name(&aggs[0]));
        let name = Some(self.unique(&base));
        let new_phi = self.insert(Inst { op: Op::Phi { blocks: blocks.clone(), fmf: Default::default() }, ty: agg_ty, args: aggs, name }, pn);
        self.add(new_phi);
        // the extract after the phis, named as the phi was
        let at = self.f.block(b).insts.iter().copied().find(|&x| !matches!(self.f.inst(x).op, Op::Phi { .. }) && !self.f.inst(x).op.is_eh_pad())?;
        let name = self.f.inst_mut(pn).name.take();
        let ev = self.insert(Inst { op: Op::ExtractValue(idx), ty: phi.ty.clone(), args: vec![Value::Inst(new_phi)], name }, at);
        self.add(ev);
        Some(self.replace(pn, Value::Inst(ev)))
    }

    /// `DoPHITranslation`: `e`, or of a phi of `b`, its value from `p`.
    fn phi_translate(&self, e: InstId, b: BlockId, p: BlockId) -> Value {
        if self.block[e.0 as usize] == Some(b)
            && let Op::Phi { blocks, .. } = &self.f.inst(e).op
            && let Some(k) = blocks.iter().position(|&x| x == p)
        {
            return self.f.inst(e).args[k].clone();
        }
        Value::Inst(e)
    }

    /// `FindSourceAggregate`: the aggregate element `k`, `e`, is extracted from.
    fn source_of(&self, e: Option<InstId>, k: usize, ty: &Type) -> Source {
        let Some(e) = e else { return Source::NotFound };
        let Op::ExtractValue(idx) = &self.f.inst(e).op else { return Source::NotFound };
        let agg = self.f.inst(e).args[0].clone();
        if self.f.value_type(&agg) != *ty || idx[..] != [k as u32] {
            return Source::Mismatch;
        }
        Source::Found(agg)
    }

    /// `FindCommonSourceAggregate`: the one aggregate all elements are extracted from (each
    /// translated from `b` to `p`).
    fn common_source(&self, elts: &[InstId], ty: &Type, edge: Option<(BlockId, BlockId)>, in_use_block: &mut bool) -> Source {
        let mut common: Option<Value> = None;
        for (k, &e) in elts.iter().enumerate() {
            let e = match edge {
                Some((b, p)) => {
                    let t = self.phi_translate(e, b, p).as_inst();
                    if t.is_some_and(|t| self.block[t.0 as usize] == Some(b)) {
                        *in_use_block = true;
                    }
                    t
                }
                None => Some(e),
            };
            let Source::Found(agg) = self.source_of(e, k, ty) else { return self.source_of(e, k, ty) };
            match &common {
                None => common = Some(agg),
                Some(c) if *c == agg => {}
                Some(_) => return Source::Mismatch,
            }
        }
        common.map_or(Source::NotFound, Source::Found)
    }

    /// LLVM's `foldAggregateConstructionIntoAggregateReuse`.
    fn aggregate_reuse(&mut self, orig: InstId) -> Option<Act> {
        let ty = self.f.inst(orig).ty.clone();
        let n = match &ty {
            Type::Struct { fields, .. } => fields.len(),
            Type::Array(n, _) => usize::try_from(*n).ok()?,
            _ => return None,
        };
        if n == 0 || n > 2 {
            return None;
        }
        // the element each index last had inserted
        let mut elts: Vec<Option<InstId>> = vec![None; n];
        let mut cur = Some(orig);
        let mut depth = 0;
        while depth < 2 * n
            && let Some(c) = cur
            && elts.iter().any(Option::is_none)
        {
            let Op::InsertValue(idx) = &self.f.inst(c).op else { break };
            let inserted = self.f.inst(c).args[1].as_inst()?;
            let [k] = idx[..] else { return None };
            let slot = elts.get_mut(k as usize)?;
            if slot.is_none() {
                *slot = Some(inserted);
            }
            cur = self.f.inst(c).args[0].as_inst().filter(|&a| matches!(self.f.inst(a).op, Op::InsertValue(_)));
            depth += 1;
        }
        let elts: Vec<InstId> = elts.into_iter().collect::<Option<_>>()?;
        let mut in_use_block = false;
        match self.common_source(&elts, &ty, None, &mut in_use_block) {
            Source::Found(agg) => return Some(self.replace(orig, agg)),
            Source::Mismatch => return None,
            Source::NotFound => {}
        }
        // all elements of one block, of its predecessors' aggregates
        let use_block = self.block[elts[0].0 as usize]?;
        if elts.iter().any(|&e| self.block[e.0 as usize] != Some(use_block)) {
            return None;
        }
        let preds = self.llvm_preds(use_block);
        if preds.is_empty() || preds.len() > 64 {
            return None;
        }
        let mut sources: Vec<(BlockId, Option<Value>)> = Vec::new();
        let mut found = false;
        for &p in &preds {
            if sources.iter().any(|(b, _)| *b == p) {
                continue;
            }
            match self.common_source(&elts, &ty, Some((use_block, p)), &mut in_use_block) {
                Source::Found(agg) => {
                    found = true;
                    sources.push((p, Some(agg)));
                }
                _ => {
                    let t = self.f.terminator(p)?;
                    if !matches!(self.f.inst(t).op, Op::Br(_)) {
                        return None;
                    }
                    sources.push((p, None));
                }
            }
        }
        if !found {
            return None;
        }
        let orig_block = self.block[orig.0 as usize]?;
        for (p, s) in &sources {
            if s.is_some() {
                continue;
            }
            if in_use_block || use_block != orig_block {
                return None;
            }
            if elts.iter().all(|&e| self.phi_translate(e, use_block, *p).as_const().is_some()) {
                return None;
            }
        }
        // the aggregates put together at the end of the blocks without one
        for (p, source) in sources.iter_mut() {
            if source.is_some() {
                continue;
            }
            let p = *p;
            let at = self.f.terminator(p)?;
            let mut v = Value::Const(Constant::poison(ty.clone()));
            for (j, &e) in elts.iter().enumerate() {
                let elt = self.phi_translate(e, use_block, p);
                if let (Value::Const(a), Value::Const(c)) = (&v, &elt)
                    && let Some(folded) = insert_const(a, c, &[j as u32])
                {
                    v = Value::Const(folded);
                    continue;
                }
                let n = self.insert(Inst { op: Op::InsertValue(vec![j as u32]), ty: ty.clone(), args: vec![v, elt], name: None }, at);
                self.add(n);
                v = Value::Inst(n);
            }
            *source = Some(v);
        }
        let first = self.f.block(use_block).insts.iter().copied().find(|&x| !matches!(self.f.inst(x).op, Op::Phi { .. }))?;
        let base = alloc::format!("{}.merged", self.f.inst(orig).name.as_deref().unwrap_or(""));
        let name = Some(self.unique(&base));
        let args: Vec<Value> = preds.iter().map(|p| sources.iter().find(|(b, _)| b == p).and_then(|(_, v)| v.clone()).expect("each predecessor's aggregate")).collect();
        let phi = self.insert(Inst { op: Op::Phi { blocks: preds, fmf: Default::default() }, ty, args, name }, first);
        self.add(phi);
        Some(self.replace(orig, Value::Inst(phi)))
    }
}

#[cfg(test)]
mod tests {
    use super::super::super::check;

    #[test]
    fn aggregates_and_phis() {
        check("instcombine", include_str!("../../../tests/opt/instcombine/aggregate.ll"), include_str!("../../../tests/opt/instcombine/aggregate.expected.ll"));
    }
}
