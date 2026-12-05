//! `scf.forall`: its canonicalization patterns, and `DimOfForallOp` on `tensor.dim` (upstream `SCF.cpp`)

use alloc::vec::Vec;
use mlircontext::{At, Attribute, Contains, Mapping, OpId, Type, ValueId};
use mlirformat::{scf, tensor, Ofr};

use super::_canonicalize::*;
use crate::rewrite::{Canonicalize, Pattern, Rewriter};

impl<'a, O: ScfRegistry<'a>> Canonicalize<'a, O> for scf::ForallOp<'a> {
    type Patterns = (FoldTensorCastOfOutputIntoForallOp, (ForallOpControlOperandsFolder, (ForallOpIterArgsFolder, (ForallOpSingleOrZeroIterationDimsFolder, (ForallOpReplaceConstantInductionVar, ())))));
}

/// `DimOfForallOp` (upstream's canonicalization pattern of the name)
/// (on `tensor.dim`, listed among scf's canonicalizations)
pub struct DimOfForallOp;

impl<'a, O: ScfRegistry<'a>> Pattern<'a, O> for DimOfForallOp {
    const NAME: &'static str = "DimOfForallOp";

    fn matches(op: &O) -> bool {
        Contains::<tensor::DimOp<'a>>::as_op(op).is_some()
    }

    fn apply(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
        let b = rw.ssa();
        let src = b.operand(op, 0);
        let Some(forall) = def_of::<O, scf::ForallOp<'a>>(b, src) else { return false };
        let mlircontext::Def::Result(_, i) = b.def(src) else { return false };
        let out = scf::ForallOp::outputs(b, forall)[i as usize];
        rw.set_operand(op, 0, out);
        true
    }
}

/// `FoldTensorCastOfOutputIntoForallOp` (upstream's canonicalization pattern of the name)
pub struct FoldTensorCastOfOutputIntoForallOp;

impl<'a, O: ScfRegistry<'a>> Pattern<'a, O> for FoldTensorCastOfOutputIntoForallOp {
    const NAME: &'static str = "FoldTensorCastOfOutputIntoForallOp";

    fn matches(op: &O) -> bool {
        Contains::<scf::ForallOp<'a>>::as_op(op).is_some()
    }

    fn apply(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
        let b = rw.ssa();
        let Some(f) = Forall::of(b, op) else { return false };
        let mut outputs = f.outputs.clone();
        let mut casts: Vec<(usize, Type<'a>)> = Vec::new();
        for (i, o) in f.outputs.iter().enumerate() {
            let Some(cast) = def_of::<O, tensor::CastOp<'a>>(b, *o) else { continue };
            let (src, dst) = (b.operand(cast, 0), b.result(cast, 0));
            if !preserves_static(b.value_type(dst), b.value_type(src)) {
                continue;
            }
            casts.push((i, b.value_type(dst).clone()));
            outputs[i] = src;
        }
        if casts.is_empty() {
            return false;
        }
        let loc = b.loc(op).cloned();
        let tys = types(b, &outputs);
        let rank = f.rank();
        rw.set_before(op);
        let new = new_forall(rw, op, &f.bounds, &outputs);
        let r = rw.ssa().region(new, 0);
        let mut arg_tys = alloc::vec![Type::Index; rank];
        arg_tys.extend(tys);
        let nb = rw.create_block(r, &arg_tys);
        let new_args = rw.ssa().args(nb).to_vec();
        let mut repl = new_args.clone();
        rw.set_start(nb);
        for (i, ty) in &casts {
            let from = new_args[rank + i];
            let parts = tensor::CastOpParts { source: from, source_ty: rw.ssa().value_type(from).clone(), dest: ty.clone() };
            let c = rw.create(tensor::CastOp::default(), tensor::CastOp::state(parts, Vec::new(), loc.clone()));
            repl[rank + i] = rw.ssa().result(c, 0);
        }
        rw.inline_block(f.block, At::End(nb), &repl);
        let iter_args = &new_args[rank..];
        let Some(term) = rw.ssa().last_op(nb) else { return false };
        let inner = rw.ssa().blocks(rw.ssa().region(term, 0))[0];
        for y in rw.ssa().block_ops(inner).collect::<Vec<_>>() {
            if !rw.ssa().is::<tensor::ParallelInsertSliceOp<'a>>(y) {
                continue;
            }
            let dest = rw.ssa().operand(y, 1);
            if let Some(c) = def_of::<O, tensor::CastOp<'a>>(rw.ssa(), dest)
                && iter_args.contains(&rw.ssa().operand(c, 0))
            {
                let src = rw.ssa().operand(c, 0);
                rw.set_operand(y, 1, src);
            }
        }
        rw.set_after(new);
        let mut results = rw.ssa().results(new).to_vec();
        for (i, ty) in &casts {
            let from = results[*i];
            let parts = tensor::CastOpParts { source: from, source_ty: rw.ssa().value_type(from).clone(), dest: ty.clone() };
            let c = rw.create(tensor::CastOp::default(), tensor::CastOp::state(parts, Vec::new(), loc.clone()));
            results[*i] = rw.ssa().result(c, 0);
        }
        rw.replace_op(op, &results);
        true
    }
}

/// `ForallOpControlOperandsFolder` (upstream's canonicalization pattern of the name)
pub struct ForallOpControlOperandsFolder;

impl<'a, O: ScfRegistry<'a>> Pattern<'a, O> for ForallOpControlOperandsFolder {
    const NAME: &'static str = "ForallOpControlOperandsFolder";

    fn matches(op: &O) -> bool {
        Contains::<scf::ForallOp<'a>>::as_op(op).is_some()
    }

    fn apply(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
        let b = rw.ssa();
        let Some(mut f) = Forall::of(b, op) else { return false };
        let folded = f.bounds.iter_mut().fold(false, |any, list| ofr_fold_list(b, list, false, false) | any);
        if !folded {
            return false;
        }
        let [(lb, slb), (ub, sub), (st, sst)] = f.bounds.map(|x| ofr_parts(&x));
        rw.modify(op, |s| {
            s.set_operand_group(op, 0, &lb);
            s.set_operand_group(op, 1, &ub);
            s.set_operand_group(op, 2, &st);
        });
        rw.update::<scf::ForallOp<'a>>(op, |o| {
            o.static_lower_bound = slb;
            o.static_upper_bound = sub;
            o.static_step = sst;
        });
        true
    }
}

/// `ForallOpIterArgsFolder` (upstream's canonicalization pattern of the name)
pub struct ForallOpIterArgsFolder;

impl<'a, O: ScfRegistry<'a>> Pattern<'a, O> for ForallOpIterArgsFolder {
    const NAME: &'static str = "ForallOpIterArgsFolder";

    fn matches(op: &O) -> bool {
        Contains::<scf::ForallOp<'a>>::as_op(op).is_some()
    }

    fn apply(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
        let b = rw.ssa();
        let Some(f) = Forall::of(b, op) else { return false };
        let iter_args = f.args(b).1.to_vec();
        let results = b.results(op).to_vec();
        let mut dead = Vec::new();
        let mut kept = Vec::new();
        for (i, (r, arg)) in results.iter().zip(&iter_args).enumerate() {
            if !b.has_uses(*r) || Forall::combining(b, *arg).is_empty() {
                dead.push(i);
            } else {
                kept.push(i);
            }
        }
        if dead.is_empty() {
            return false;
        }
        for i in &dead {
            for c in Forall::combining(rw.ssa(), iter_args[*i]) {
                rw.erase_op(c);
            }
        }
        for i in &dead {
            rw.replace_all_uses(iter_args[*i], f.outputs[*i]);
            rw.replace_all_uses(results[*i], f.outputs[*i]);
        }
        // a forall of the outputs kept, the old body moved into it
        let outputs: Vec<ValueId> = kept.iter().map(|i| f.outputs[*i]).collect();
        let rank = f.rank();
        rw.set_before(op);
        let new = new_forall(rw, op, &f.bounds, &outputs);
        let (from, into) = (rw.ssa().region(op, 0), rw.ssa().region(new, 0));
        rw.inline_region(from, into, 0);
        rw.modify(new, |s| dead.iter().rev().for_each(|i| s.erase_arg(f.block, rank + i)));
        let new_results = rw.ssa().results(new).to_vec();
        let mut repl: Vec<ValueId> = f.outputs.clone();
        for (k, i) in kept.iter().enumerate() {
            repl[*i] = new_results[k];
        }
        rw.replace_op(op, &repl);
        true
    }
}

/// `ForallOpSingleOrZeroIterationDimsFolder` (upstream's canonicalization pattern of the name)
pub struct ForallOpSingleOrZeroIterationDimsFolder;

impl<'a, O: ScfRegistry<'a>> Pattern<'a, O> for ForallOpSingleOrZeroIterationDimsFolder {
    const NAME: &'static str = "ForallOpSingleOrZeroIterationDimsFolder";

    fn matches(op: &O) -> bool {
        Contains::<scf::ForallOp<'a>>::as_op(op).is_some()
    }

    fn apply(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
        let b = rw.ssa();
        if matches!(b.get::<scf::ForallOp<'a>>(op).and_then(|f| f.mapping.clone()), Some(Attribute::Array(m)) if !m.is_empty()) {
            return false;
        }
        let Some(f) = Forall::of(b, op) else { return false };
        let ivs = f.args(b).0.to_vec();
        let mut one = Vec::new();
        let mut kept: [Vec<Ofr>; 3] = Default::default();
        for d in 0..ivs.len() {
            let [lb, ub, step] = [0, 1, 2].map(|k| f.bounds[k][d]);
            match trip_count(b, lb, ub, step) {
                Some(0) => {
                    rw.replace_op(op, &f.outputs);
                    return true;
                }
                Some(1) => {
                    one.push(d);
                    continue;
                }
                _ => {}
            }
            for (k, x) in [lb, ub, step].into_iter().enumerate() {
                kept[k].push(x);
            }
        }
        if kept[0].is_empty() {
            promote(rw, op);
            return true;
        }
        if kept[0].len() == f.rank() {
            return false;
        }
        rw.set_before(op);
        let mut map = Mapping::new();
        for d in &one {
            let v = value_of(rw, f.bounds[0][*d]);
            map.map_value(ivs[*d], v);
        }
        let new = new_forall(rw, op, &kept, &f.outputs);
        let r = rw.ssa().region(new, 0);
        let mut arg_tys = alloc::vec![Type::Index; kept[0].len()];
        arg_tys.extend(types(rw.ssa(), f.args(rw.ssa()).1));
        let nb = rw.create_block(r, &arg_tys);
        let nargs = rw.ssa().args(nb).to_vec();
        let old_args = rw.ssa().args(f.block).to_vec();
        let mut k = 0;
        for (i, a) in old_args.iter().enumerate() {
            if i < ivs.len() && one.contains(&i) {
                continue;
            }
            map.map_value(*a, nargs[k]);
            k += 1;
        }
        rw.set_end(nb);
        for o in rw.ssa().block_ops(f.block).collect::<Vec<_>>() {
            rw.clone_op(o, &mut map);
        }
        let res = rw.ssa().results(new).to_vec();
        rw.replace_op(op, &res);
        true
    }
}

/// `ForallOpReplaceConstantInductionVar` (upstream's canonicalization pattern of the name)
pub struct ForallOpReplaceConstantInductionVar;

impl<'a, O: ScfRegistry<'a>> Pattern<'a, O> for ForallOpReplaceConstantInductionVar {
    const NAME: &'static str = "ForallOpReplaceConstantInductionVar";

    fn matches(op: &O) -> bool {
        Contains::<scf::ForallOp<'a>>::as_op(op).is_some()
    }

    fn apply(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
        let b = rw.ssa();
        let Some(f) = Forall::of(b, op) else { return false };
        let ivs = f.args(b).0.to_vec();
        rw.set_before(op);
        let mut changed = false;
        for (d, iv) in ivs.iter().enumerate() {
            if !rw.ssa().has_uses(*iv) {
                continue;
            }
            let [lb, ub, step] = [0, 1, 2].map(|k| f.bounds[k][d]);
            if trip_count(rw.ssa(), lb, ub, step) != Some(1) {
                continue;
            }
            let v = value_of(rw, lb);
            rw.replace_all_uses(*iv, v);
            changed = true;
        }
        changed
    }
}
