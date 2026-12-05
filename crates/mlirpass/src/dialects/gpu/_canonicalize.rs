//! What gpu's folds and canonicalization patterns share (upstream `GPUDialect.cpp`): launches,
//! reductions made uniform in a launch's entry block, memref casts folded into copies, the
//! dimension of a gpu.alloc

use alloc::vec::Vec;
use mlircontext::{Attribute, Contains, EffectKind, EffectOn, OpId, Registry, Type, ValueId, SSA};
use mlirformat::{arith, gpu, memref};

use crate::analysis::{effects, memref_cast_foldable};
use crate::rewrite::{FoldResult, Pattern, Rewriter};

/// What gpu's folds and patterns ask of a registry
pub(super) trait GpuRegistry<'a>:
    mlirformat::Registry<'a>
    + Contains<gpu::LaunchOp<'a>>
    + Contains<gpu::BarrierOp<'a>>
    + Contains<gpu::MemcpyOp<'a>>
    + Contains<gpu::MemsetOp<'a>>
    + Contains<gpu::WaitOp<'a>>
    + Contains<gpu::AllReduceOp<'a>>
    + Contains<gpu::SubgroupReduceOp<'a>>
    + Contains<gpu::SubgroupBroadcastOp<'a>>
    + Contains<gpu::AllocOp<'a>>
    + Contains<arith::Constant<'a>>
    + Contains<memref::DimOp<'a>>
    + Contains<memref::CastOp<'a>>
{
}

impl<'a, O> GpuRegistry<'a> for O where
    O: mlirformat::Registry<'a>
        + Contains<gpu::LaunchOp<'a>>
        + Contains<gpu::BarrierOp<'a>>
        + Contains<gpu::MemcpyOp<'a>>
        + Contains<gpu::MemsetOp<'a>>
        + Contains<gpu::WaitOp<'a>>
        + Contains<gpu::AllReduceOp<'a>>
        + Contains<gpu::SubgroupReduceOp<'a>>
        + Contains<gpu::SubgroupBroadcastOp<'a>>
        + Contains<gpu::AllocOp<'a>>
        + Contains<arith::Constant<'a>>
        + Contains<memref::DimOp<'a>>
        + Contains<memref::CastOp<'a>>
{
}

pub(super) fn def_of<O: Registry + Contains<T>, T>(ssa: &SSA<'_, O>, v: ValueId) -> Option<OpId> {
    ssa.defining_op(v).filter(|d| ssa.is::<T>(*d))
}

/// The integer value of `v`, if an `arith.constant` defines it
pub(super) fn int_constant<'a, O: GpuRegistry<'a>>(ssa: &SSA<'a, O>, v: ValueId) -> Option<i128> {
    ssa.get::<arith::Constant<'a>>(ssa.defining_op(v)?)?.value.int().ok()
}

/// Whether `op` is in the entry block of a `gpu.launch` body
pub(super) fn in_launch_entry<'a, O: GpuRegistry<'a>>(ssa: &SSA<'a, O>, op: OpId) -> bool {
    let Some(launch) = ssa.parent_op(op).filter(|p| ssa.is::<gpu::LaunchOp<'a>>(*p)) else { return false };
    ssa.parent_block(op) == ssa.blocks(ssa.region(launch, 0)).first().copied()
}

/// Marks a reduction in a launch's entry block uniform, once
pub(super) fn mark_uniform<'a>(in_entry: bool, uniform: &mut bool) -> FoldResult<'a> {
    if !in_entry || *uniform {
        return FoldResult::Failed;
    }
    *uniform = true;
    FoldResult::InPlace
}

/// The address spaces a barrier fences, if it names them
pub(super) fn spaces<'a>(a: &Option<Attribute<'a>>) -> Option<Vec<Attribute<'a>>> {
    match a {
        Some(Attribute::Array(a)) => Some(a.to_vec()),
        _ => None,
    }
}

/// Whether every effect of `o` (there is one at least) is of kind `kind`, on the op or on `v`
pub(super) fn single<'a, O: mlirformat::Registry<'a>>(ssa: &SSA<'a, O>, o: OpId, kind: EffectKind, v: ValueId) -> bool {
    let on = |e: &mlircontext::Effect| match e.on {
        EffectOn::Op => true,
        EffectOn::Operand(i) => ssa.operands(o).get(i as usize) == Some(&v),
        EffectOn::Result(i) => ssa.results(o).get(i as usize) == Some(&v),
    };
    effects(ssa, o).is_some_and(|es| !es.is_empty() && es.iter().all(|e| e.kind == kind && on(e)))
}

/// The operands of `op` that are foldable `memref.cast`s taken from before the cast, in place
/// (upstream `memref::foldMemRefCast`)
pub(super) fn fold_memref_cast<'a, O: GpuRegistry<'a>>(ssa: &mut SSA<'a, O>, op: OpId) -> FoldResult<'a> {
    let mut changes = Vec::new();
    for (i, v) in ssa.operands(op).iter().enumerate() {
        if let Some(c) = def_of::<O, memref::CastOp<'a>>(ssa, *v) {
            let src = ssa.operand(c, 0);
            if memref_cast_foldable(ssa.value_type(src), ssa.value_type(*v)) {
                changes.push((i, src));
            }
        }
    }
    if changes.is_empty() {
        return FoldResult::Failed;
    }
    for (i, v) in changes {
        ssa.set_operand(op, i, v);
    }
    FoldResult::InPlace
}

/// `SimplifyDimOfAllocOp`: a `memref.dim` of a dynamic dimension of a `gpu.alloc` is its size
/// operand (a pattern gpu adds to memref's op)
pub struct SimplifyDimOfAllocOp;

impl<'a, O: GpuRegistry<'a>> Pattern<'a, O> for SimplifyDimOfAllocOp {
    const NAME: &'static str = "SimplifyDimOfAllocOp";

    fn matches(op: &O) -> bool {
        Contains::<memref::DimOp<'a>>::as_op(op).is_some()
    }

    fn apply(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
        let b = rw.ssa();
        let (source, index) = (memref::DimOp::source(b, op), memref::DimOp::index(b, op));
        let Some(index) = int_constant(b, index) else { return false };
        let Type::Shaped(s) = b.value_type(source) else { return false };
        let Some(dims) = s.shape.as_ref() else { return false };
        if index < 0 || index as usize >= dims.len() || dims[index as usize] != mlircontext::Dim::Dynamic {
            return false;
        }
        let Some(alloc) = def_of::<O, gpu::AllocOp<'a>>(b, source) else { return false };
        let nth = dims[..index as usize].iter().filter(|d| **d == mlircontext::Dim::Dynamic).count();
        let Some(&v) = gpu::AllocOp::dynamic_sizes(b, alloc).get(nth) else { return false };
        rw.replace_op(op, &[v]);
        true
    }
}
