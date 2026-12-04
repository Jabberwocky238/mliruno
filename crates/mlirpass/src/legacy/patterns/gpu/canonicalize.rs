use mlirformat::{arith, gpu, memref, Attribute, Dim, EffectKind, Type};

use crate::{Body, Fold, Folded, OpId};

impl Body<'_> {
    /// Whether `op` is in the entry block of a `gpu.launch` body
    fn in_launch_entry(&self, op: OpId) -> bool {
        let Some(launch) = self.parent_op(op).and_then(|p| self[p].typed::<mlirformat::gpu_hand::LaunchOp>()) else { return false };
        self[op].parent == self[launch.body].blocks.first().copied()
    }
}

pub struct GpuCanon;

#[crate::patterns]
impl GpuCanon {
    #[rewrite(mlirformat::gpu_hand::LaunchOp)]
    fn fold_launch_arguments<'a>(rw: &mut crate::Rewriter<'_, 'a>, _: crate::OpId, l: mlirformat::gpu_hand::LaunchOp<'a>) -> bool {
        let b = &*rw.body;
        let entry = b[l.body].blocks[0];
        let args = b[entry].args.clone();
        let sizes = [l.grid_size_x, l.grid_size_y, l.grid_size_z, l.block_size_x, l.block_size_y, l.block_size_z];
        let pairs: alloc::vec::Vec<_> = args.iter().copied().zip(sizes).collect();
        let mut zero = None;
        for (id, size) in pairs {
            let one = rw.body.int_constant(size) == Some(1);
            if !one || rw.body[id].uses.is_empty() {
                continue;
            }
            let z = *zero.get_or_insert_with(|| {
                rw.set_start(entry);
                let c = rw.emit(arith::Constant { value: Attribute::index(0), result: Type::Index, ..Default::default() });
                rw.body[c].results[0]
            });
            rw.replace_all_uses(id, z);
        }
        zero.is_some()
    }

    #[rewrite(gpu::BarrierOp)]
    fn erase_redundant_barrier<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, this: gpu::BarrierOp<'a>) -> bool {
        let b = &*rw.body;
        let Some(next) = b.next_op(op) else { return false };
        let Some(other) = b[next].typed::<gpu::BarrierOp>() else { return false };
        if this.scope != other.scope || this.named_barrier != other.named_barrier {
            return false;
        }
        if let Some(mut mine) = spaces(&this.address_spaces) {
            let merged = match spaces(&other.address_spaces) {
                None => Some(None),
                Some(theirs) if theirs != mine => {
                    for a in theirs {
                        if !mine.contains(&a) {
                            mine.push(a);
                        }
                    }
                    Some(Some(Attribute::Array(mine)))
                }
                Some(_) => None,
            };
            if let Some(spaces) = merged {
                rw.update::<gpu::BarrierOp>(op, |bar| {
                        bar.address_spaces = spaces;
                });
            }
        }
        rw.erase_op(next);
        true
    }

    #[rewrite(gpu::MemcpyOp)]
    fn erase_trivial_copy_op<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, m: gpu::MemcpyOp<'a>) -> bool {
        let b = &*rw.body;
        let (deps, dst) = (m.async_dependencies, m.dst);
        let Some(def) = b.def_op(dst) else { return false };
        let single = |o: OpId, kind: EffectKind| b.effects_of(o).is_some_and(|es| !es.is_empty() && es.iter().all(|e| e.kind == kind && e.value.is_none_or(|v| v == dst)));
        if !single(def, EffectKind::Allocate) || b[dst].uses.iter().any(|u| u.op != op && !single(u.op, EffectKind::Free)) {
            return false;
        }
        let token = !b[op].results.is_empty();
        if deps.len() > 1 || deps.is_empty() == token {
            return false;
        }
        rw.replace_op(op, &deps);
        true
    }

    #[rewrite(gpu::WaitOp)]
    fn erase_redundant_gpu_wait_op_pairs<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, w: gpu::WaitOp<'a>) -> bool {
        let b = &*rw.body;
        let lone = |v: &crate::ValueId| b.def_as::<gpu::WaitOp>(*v).is_some_and(|(_, w)| w.async_dependencies.is_empty());
        if !w.async_dependencies.iter().any(lone) {
            return false;
        }
        let kept: alloc::vec::Vec<_> = w.async_dependencies.iter().copied().filter(|v| !lone(v)).collect();
        rw.modify(op, |b| b.set_operands(op, kept.into_iter().collect::<crate::Ids<_>>()));
        true
    }

    #[rewrite(gpu::WaitOp)]
    fn simplify_gpu_wait_op<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, w: gpu::WaitOp<'a>) -> bool {
        let b = &*rw.body;
        let token = b[op].results.first().copied();
        match (w.async_dependencies.len(), token) {
            (0, None) => rw.erase_op(op),
            (1, Some(_)) => rw.replace_op(op, &w.async_dependencies),
            (_, Some(t)) if b[t].uses.is_empty() => rw.erase_op(op),
            _ => return false,
        }
        true
    }

    #[rewrite(memref::DimOp)]
    fn simplify_dim_of_alloc_op<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, d: memref::DimOp<'a>) -> bool {
        let b = &*rw.body;
        let Some(index) = b.int_constant(d.index) else { return false };
        let Some(dims) = d.source_ty.shape() else { return false };
        if index < 0 || index as usize >= dims.len() || dims[index as usize] != Dim::Dynamic {
            return false;
        }
        let Some((_, alloc)) = b.def_as::<gpu::AllocOp>(d.source) else { return false };
        let nth = dims[..index as usize].iter().filter(|d| **d == Dim::Dynamic).count();
        let Some(&v) = alloc.dynamic_sizes.get(nth) else { return false };
        rw.replace_op(op, &[v]);
        true
    }
}

impl GpuCanon {
    fn fold<'a>(b: &mut Body<'a>, op: OpId, _: &[Option<Attribute<'a>>], _: ()) -> Fold<'a> {
        let in_entry = b.in_launch_entry(op);
        if let Some(r) = b[op].typed_mut::<gpu::AllReduceOp>() {
            return mark_uniform(in_entry, &mut r.uniform);
        }
        if let Some(r) = b[op].typed_mut::<gpu::SubgroupReduceOp>() {
            if r.cluster_size.as_ref().and_then(|a| mlirformat::Const::try_from(a).ok()?.as_int()).is_some_and(|i| i.signed() == 1) {
                return Fold::Results(alloc::vec![Folded::Value(r.value)]);
            }
            return mark_uniform(in_entry, &mut r.uniform);
        }
        if let Some(r) = b[op].typed::<gpu::SubgroupBroadcastOp>() {
            return match b.def_as::<gpu::SubgroupBroadcastOp>(r.src) {
                Some((prev, _)) => Fold::Results(alloc::vec![Folded::Value(b[prev].results[0])]),
                None => Fold::Failed,
            };
        }
        let copies = b[op].typed::<gpu::MemcpyOp>().is_some() || b[op].typed::<gpu::MemsetOp>().is_some();
        if copies && b.fold_memref_cast(op, None) {
            return Fold::InPlace;
        }
        Fold::Failed
    }

    pub fn canonicalization(set: &mut crate::PatternSet) {
        set.add(FoldLaunchArguments);
        set.add(EraseRedundantBarrier);
        set.add(EraseTrivialCopyOp);
        set.add(EraseRedundantGpuWaitOpPairs);
        set.add(SimplifyGpuWaitOp);
        set.add(SimplifyDimOfAllocOp);
    }
}

crate::patterns::canonicalize::op_folds!(implement_folds, GpuCanon::fold;
    gpu::AllReduceOp => (),
    gpu::SubgroupReduceOp => (),
    gpu::SubgroupBroadcastOp => (),
    gpu::MemcpyOp => (),
    gpu::MemsetOp => (),
);

/// Marks a reduction in a launch's entry block uniform, once
fn mark_uniform<'a>(in_entry: bool, uniform: &mut bool) -> Fold<'a> {
    if !in_entry || *uniform {
        return Fold::Failed;
    }
    *uniform = true;
    Fold::InPlace
}

/// The address spaces a barrier fences, if it names them
fn spaces<'a>(a: &Option<Attribute<'a>>) -> Option<alloc::vec::Vec<Attribute<'a>>> {
    match a {
        Some(Attribute::Array(a)) => Some(a.to_vec()),
        _ => None,
    }
}
