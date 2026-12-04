use crate::patterns::slice::ofr_fold_list;
use crate::patterns::slice::ofr_mixed;
use mlirformat::interfaces::types::Ofr;
use alloc::vec::Vec;
use mlirformat::tensor;

use mlirformat::{scf, Attribute, Type};

use crate::{Body, BlockId, Mapping, OpId, Rewriter, ValueId};

const BOUND_ATTRS: [&str; 3] = ["staticLowerBound", "staticUpperBound", "staticStep"];

struct Forall {
    bounds: [Vec<Ofr>; 3],
    outputs: Vec<ValueId>,
    block: BlockId,
}

impl Forall {
    fn rank(&self) -> usize {
        self.bounds[0].len()
    }

    fn args<'b>(&self, b: &'b Body<'_>) -> (&'b [ValueId], &'b [ValueId]) {
        b[self.block].args.split_at(self.rank())
    }

    fn combining(b: &Body<'_>, arg: ValueId) -> Vec<OpId> {
        b[arg].uses.iter().map(|u| u.op).filter(|o| b[*o].is::<tensor::ParallelInsertSliceOp>()).collect()
    }

    /// An `scf.forall` over `bounds` sharing `outputs`, of body `region`
    fn op<'a>(b: &Body<'a>, bounds: &[Vec<Ofr>; 3], outputs: &[ValueId], mapping: Option<Attribute<'a>>, region: crate::RegionId) -> scf::ForallOp<'a> {
        let [(lb, slb), (ub, sub), (st, sst)] = bounds.clone().map(|x| crate::patterns::slice::ofr_parts(&x));
        let types = b.types(outputs);
        scf::ForallOp { dynamic_lower_bound: lb, dynamic_upper_bound: ub, dynamic_step: st, outputs: outputs.to_vec(), static_lower_bound: slb, static_upper_bound: sub, static_step: sst, mapping, region, dynamic_lower_bound_ty: Type::Index, dynamic_upper_bound_ty: Type::Index, dynamic_step_ty: Type::Index, outputs_ty: types.clone(), results: types, ..Default::default() }
    }
}

impl Body<'_> {
    /// `scf.forall` `op`'s mixed bounds, shared outputs and body block
    fn forall(&self, op: OpId) -> Forall {
        use crate::view_like::statics;
        let f = self[op].typed::<scf::ForallOp>().expect("an scf.forall");
        let bounds = [
            ofr_mixed(&statics(&f.static_lower_bound), &f.dynamic_lower_bound),
            ofr_mixed(&statics(&f.static_upper_bound), &f.dynamic_upper_bound),
            ofr_mixed(&statics(&f.static_step), &f.dynamic_step),
        ];
        Forall { bounds, outputs: f.outputs.clone(), block: self[f.region].blocks[0] }
    }
}

pub struct ForallCanon;

#[crate::patterns]
impl ForallCanon {
    #[rewrite(tensor::DimOp)]
    fn dim_of_forall_op<'a>(rw: &mut Rewriter<'_, 'a>, op: OpId, _: tensor::DimOp<'a>) -> bool {
        let b = &*rw.body;
        let src = b[op].operands()[0];
        let Some(forall) = b.def_of::<scf::ForallOp>(src) else { return false };
        let crate::Def::Result(_, i) = b[src].def else { return false };
        let out = b.forall(forall).outputs[i as usize];
        rw.modify(op, |body| body.set_operand(op, 0, out));
        true
    }

    #[rewrite(scf::ForallOp)]
    fn fold_tensor_cast_of_output_into_forall_op<'a>(rw: &mut Rewriter<'_, 'a>, op: OpId, _: scf::ForallOp<'a>) -> bool {
        let b = &*rw.body;
        let f = b.forall(op);
        let mut outputs = f.outputs.clone();
        let mut casts: Vec<(usize, Type<'_>)> = Vec::new();
        for (i, o) in f.outputs.iter().enumerate() {
            let Some(cast) = b.def_of::<tensor::CastOp>(*o) else { continue };
            let (src, dst) = (b[cast].operands()[0], b[cast].results[0]);
            if !Body::preserves_static(&b[dst].ty, &b[src].ty) {
                continue;
            }
            casts.push((i, b[dst].ty.clone()));
            outputs[i] = src;
        }
        if casts.is_empty() {
            return false;
        }
        let loc = b[op].loc();
        let types = b.types(&outputs);
        let mapping = b[op].get("mapping");
        let rank = f.rank();
        rw.set_before(op);
        let region = rw.new_region();
        let forall = Forall::op(rw.body, &f.bounds, &outputs, mapping, region);
        let new = rw.emit_with(alloc::boxed::Box::new(forall), |body, n| {
            body[n].set_loc(loc.clone());
            let r = body.add_region(n);
            let blk = body.add_block(r, &[]);
            for _ in 0..rank {
                let a = body.add_arg(blk, Type::Index);
                body[a].loc = loc.clone();
            }
            for t in &types {
                let a = body.add_arg(blk, t.clone());
                body[a].loc = loc.clone();
            }
        });
        let nf = rw.body.forall(new);
        let new_args = rw.body[nf.block].args.clone();
        let mut repl = new_args.clone();
        rw.set_start(nf.block);
        for (i, ty) in &casts {
            let from = new_args[rank + i];
            let c = rw.emit(tensor::CastOp { source: from, source_ty: rw.body[from].ty.clone(), dest: ty.clone(), ..Default::default() });
            rw.body[c].set_loc(loc.clone());
            repl[rank + i] = rw.body[c].results[0];
        }
        rw.inline_block_before(f.block, nf.block, None, &repl);
        let iter_args = &new_args[rank..];
        let term = rw.body.last_op(nf.block).expect("a terminator");
        let inner = rw.body[rw.body[term].regions()[0]].blocks[0];
        for y in rw.body.block_ops(inner) {
            if !rw.body[y].is::<tensor::ParallelInsertSliceOp>() {
                continue;
            }
            let dest = rw.body[y].operands()[1];
            if let Some(c) = rw.body.def_of::<tensor::CastOp>(dest)
                && iter_args.contains(&rw.body[c].operands()[0])
            {
                let src = rw.body[c].operands()[0];
                rw.modify(y, |body| body.set_operand(y, 1, src));
            }
        }
        rw.set_after(new);
        let mut results = rw.body[new].results.to_vec();
        for (i, ty) in &casts {
            let from = results[*i];
            let c = rw.emit(tensor::CastOp { source: from, source_ty: rw.body[from].ty.clone(), dest: ty.clone(), ..Default::default() });
            rw.body[c].set_loc(loc.clone());
            results[*i] = rw.body[c].results[0];
        }
        rw.replace_op(op, &results);
        true
    }

    #[rewrite(scf::ForallOp)]
    fn forall_op_control_operands_folder<'a>(rw: &mut Rewriter<'_, 'a>, op: OpId, _: scf::ForallOp<'a>) -> bool {
        let b = &*rw.body;
        let mut f = b.forall(op);
        let folded = f.bounds.iter_mut().fold(false, |any, list| ofr_fold_list(b, list, false, false) | any);
        if !folded {
            return false;
        }
        let [(lb, slb), (ub, sub), (st, sst)] = f.bounds.map(|x| crate::patterns::slice::ofr_parts(&x));
        rw.update::<scf::ForallOp>(op, |o| {
            (o.dynamic_lower_bound, o.static_lower_bound) = (lb, slb);
            (o.dynamic_upper_bound, o.static_upper_bound) = (ub, sub);
            (o.dynamic_step, o.static_step) = (st, sst);
        });
        true
    }

    #[rewrite(scf::ForallOp)]
    fn forall_op_iter_args_folder<'a>(rw: &mut Rewriter<'_, 'a>, op: OpId, _: scf::ForallOp<'a>) -> bool {
        let b = &*rw.body;
        let f = b.forall(op);
        let (_, iter_args) = f.args(b);
        let iter_args = iter_args.to_vec();
        let results = b[op].results.to_vec();
        let mut dead = Vec::new();
        let mut kept = Vec::new();
        for (i, (r, arg)) in results.iter().zip(&iter_args).enumerate() {
            if b[*r].uses.is_empty() || Forall::combining(b, *arg).is_empty() {
                dead.push(i);
            } else {
                kept.push(f.outputs[i]);
            }
        }
        if dead.is_empty() {
            return false;
        }
        for i in &dead {
            for c in Forall::combining(rw.body, iter_args[*i]) {
                rw.erase_op(c);
            }
        }
        for i in &dead {
            rw.replace_all_uses(iter_args[*i], f.outputs[*i]);
            rw.replace_all_uses(results[*i], f.outputs[*i]);
        }
        let rank = f.rank();
        let block = f.block;
        rw.modify(op, |body| body.erase_args(block, &dead.iter().map(|i| rank + i).collect::<Vec<_>>()));
        let new = rw.erase_op_results(op, &dead);
        let kept_types = rw.body.types(&kept);
        rw.update::<scf::ForallOp>(new, |o| {
            o.outputs = kept;
            o.outputs_ty = kept_types;
        });
        true
    }

    #[rewrite(scf::ForallOp)]
    fn forall_op_single_or_zero_iteration_dims_folder<'a>(rw: &mut Rewriter<'_, 'a>, op: OpId, _: scf::ForallOp<'a>) -> bool {
        let b = &*rw.body;
        if matches!(b[op].get("mapping"), Some(Attribute::Array(m)) if !m.is_empty()) {
            return false;
        }
        let f = b.forall(op);
        let ivs = f.args(b).0.to_vec();
        rw.set_before(op);
        let mut map = Mapping::default();
        let mut kept: [Vec<Ofr>; 3] = Default::default();
        for (d, iv) in ivs.iter().enumerate() {
            let [lb, ub, step] = [0, 1, 2].map(|k| f.bounds[k][d]);
            match rw.body.const_trip_count(lb, ub, step, true) {
                Some(n) if n.is_zero() => {
                    rw.replace_op(op, &f.outputs);
                    return true;
                }
                Some(n) if n.signed() == 1 => {
                    let v = rw.value_of(lb);
                    map.map(*iv, v);
                    continue;
                }
                _ => {}
            }
            for (k, x) in [lb, ub, step].into_iter().enumerate() {
                kept[k].push(x);
            }
        }
        if kept[0].is_empty() {
            Self::promote(rw, op);
            return true;
        }
        if kept[0].len() == f.rank() {
            return false;
        }
        let b = &*rw.body;
        let attrs: Vec<_> = b[op].all_attrs().into_iter().filter(|a| !BOUND_ATTRS.contains(&&*a.name) && !matches!(&*a.name, "operandSegmentSizes" | "mapping")).collect();
        let mapping = b[op].get("mapping");
        let loc = b[op].loc();
        rw.set_before(op);
        let region = rw.new_region();
        let forall = Forall::op(rw.body, &kept, &f.outputs, mapping, region);
        let new = rw.emit_with(alloc::boxed::Box::new(forall), |body, n| {
            body[n].set_loc(loc);
            for a in attrs {
                body[n].set(&a.name, a.value.unwrap_or(Attribute::Unit));
            }
            body.add_region(n);
        });
        let (from, into) = (rw.body[op].regions()[0], rw.body[new].regions()[0]);
        rw.clone_region_before(from, into, None, &mut map);
        let res = rw.body[new].results.to_vec();
        rw.replace_op(op, &res);
        true
    }

    #[rewrite(scf::ForallOp)]
    fn forall_op_replace_constant_induction_var<'a>(rw: &mut Rewriter<'_, 'a>, op: OpId, _: scf::ForallOp<'a>) -> bool {
        let b = &*rw.body;
        let f = b.forall(op);
        let ivs = f.args(b).0.to_vec();
        rw.set_before(op);
        let mut changed = false;
        for (d, iv) in ivs.iter().enumerate() {
            if rw.body[*iv].uses.is_empty() {
                continue;
            }
            let [lb, ub, step] = [0, 1, 2].map(|k| f.bounds[k][d]);
            if rw.body.const_trip_count(lb, ub, step, true).is_none_or(|n| n.signed() != 1) {
                continue;
            }
            let v = rw.value_of(lb);
            rw.replace_all_uses(*iv, v);
            changed = true;
        }
        changed
    }
}

impl ForallCanon {
    pub fn canonicalization(set: &mut crate::PatternSet) {
        set.add(DimOfForallOp).add(FoldTensorCastOfOutputIntoForallOp).add(ForallOpControlOperandsFolder).add(ForallOpIterArgsFolder).add(ForallOpSingleOrZeroIterationDimsFolder).add(ForallOpReplaceConstantInductionVar);
    }

    fn promote(rw: &mut Rewriter<'_, '_>, op: OpId) {
        let f = rw.body.forall(op);
        rw.set_before(op);
        let mut args: Vec<ValueId> = f.bounds[0].iter().map(|lb| rw.value_of(*lb)).collect();
        args.extend_from_slice(&f.outputs);
        let term = rw.body.last_op(f.block).expect("a terminator");
        let parent = rw.body[op].parent.expect("placed");
        rw.inline_block_before(f.block, parent, Some(op), &args);
        rw.set_after(op);
        let loc = rw.body[op].loc();
        let inner = rw.body[rw.body[term].regions()[0]].blocks[0];
        let mut results = Vec::new();
        for y in rw.body.block_ops(inner) {
            if !rw.body[y].is::<tensor::ParallelInsertSliceOp>() {
                continue;
            }
            let p = rw.body[y].typed::<tensor::ParallelInsertSliceOp>().expect("a parallel_insert_slice").clone();
            let s = rw.emit(tensor::InsertSliceOp { source: p.source, dest: p.dest, offsets: p.offsets, sizes: p.sizes, strides: p.strides, static_offsets: p.static_offsets, static_sizes: p.static_sizes, static_strides: p.static_strides, source_ty: p.source_ty, offsets_ty: Type::Index, sizes_ty: Type::Index, strides_ty: Type::Index, result: p.dest_ty, ..Default::default() });
            rw.body[s].set_loc(loc.clone());
            results.push(rw.body[s].results[0]);
        }
        let old = rw.body[op].results.to_vec();
        for (r, n) in old.iter().zip(&results) {
            rw.replace_all_uses(*r, *n);
        }
        rw.erase_op(term);
        rw.erase_op(op);
    }
}
