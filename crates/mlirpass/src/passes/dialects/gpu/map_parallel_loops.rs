//! `gpu-map-parallel-loops`（MLIR `ParallelLoopMapper.cpp`）：给最外层的 `scf.parallel` 各维标上映射到 block、
//! 内一层映射到 thread，再往里为 sequential；每层最多 3 维用硬件编号，其余 sequential。
//! 选项 `mapping-policy`：`outermost-first`（缺省，外维给 x）或 `innermost-first`（内维给 x）。

use mlircontext::AttrTrait;
use mlirformat::AffineMap;
use mlirformat::dialects::gpu;
use alloc::vec::Vec;

use functable::Executor;
use mlircontext::{Attr, AttrData, OpId, Context};
use mlirformat::dialects::scf;
use mlircontext::StaticSingleAssignment;

use crate::{Pass, PassError, PassRewriter};

const HW_IDS: usize = 3;

/// 映射顺序
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum MappingPolicy {
    OutermostFirst,
    InnermostFirst,
}

impl MappingPolicy {
    pub fn parse(s: &str) -> Option<Self> {
        match s.trim().to_ascii_lowercase().as_str() {
            "outermost-first" => Some(Self::OutermostFirst),
            "innermost-first" => Some(Self::InnermostFirst),
            _ => None,
        }
    }
}

/// gpu-map-parallel-loops
pub struct GpuMapParallelLoops {
    policy: MappingPolicy,
}

impl GpuMapParallelLoops {
    pub fn new(policy: MappingPolicy) -> Self {
        Self { policy }
    }
}

/// 第 `level` 层（0 grid、1 block、2 起 sequential）第 `dim` 个硬件编号的处理器名
fn processor(level: usize, dim: usize) -> gpu::Processor {
    use gpu::Processor as P;
    match (level, dim) {
        (0, 0) => P::block_x,
        (0, 1) => P::block_y,
        (0, 2) => P::block_z,
        (1, 0) => P::thread_x,
        (1, 1) => P::thread_y,
        (1, 2) => P::thread_z,
        _ => P::sequential,
    }
}

fn dim_map(ctx: &Context, processor: gpu::Processor) -> Attr {
    gpu::ParallelLoopDimMapping { processor, map: AffineMap::identity(1), bound: AffineMap::identity(1) }.attr(ctx)
}

fn has_mapping(ssa: &StaticSingleAssignment<'_>, o: OpId) -> bool {
    ssa.op(o).data().has_attr(ssa.ctx(), "mapping")
}

/// MLIR `mapParallelOp`
fn map(rw: &mut PassRewriter<'_, '_>, o: OpId, level: usize, policy: MappingPolicy) {
    let ctx = rw.ctx();
    let Some(p) = rw.ssa().op(o).get::<scf::ParallelOp>() else { return };
    let nested_in_parallel = rw.ssa().op(o).ancestors().any(|a| rw.ssa().op(a).is::<scf::ParallelOp>());
    if has_mapping(rw.ssa(), o) || (level == 0 && nested_in_parallel) {
        return;
    }
    let n = p.lower_bound.len();
    let to_map = n.min(HW_IDS);
    let attrs: Vec<Attr> = (0..n)
        .map(|i| {
            let hw = if i < to_map {
                match policy {
                    MappingPolicy::OutermostFirst => i,
                    MappingPolicy::InnermostFirst => to_map - 1 - i,
                }
            } else {
                HW_IDS
            };
            dim_map(ctx, processor(level, hw))
        })
        .collect();
    rw.edit_op(o, |op, ctx| op.push_attr(ctx.sym("mapping"), ctx.attr(AttrData::Array(attrs.into()))));
    let next = (level + 1).min(2);
    let body: Vec<OpId> = rw.ssa().region(p.region).blocks().iter().flat_map(|&b| rw.ssa().block(b).ops().collect::<Vec<_>>()).collect();
    for c in body {
        if rw.ssa().op(c).is::<scf::ParallelOp>() {
            map(rw, c, next, policy);
        }
    }
}

impl<E: Executor + Sync> Pass<E> for GpuMapParallelLoops {
    fn name(&self) -> &str {
        "gpu-map-parallel-loops"
    }

    fn run(&self, _: &E, rw: &mut PassRewriter<'_, '_>, op: OpId) -> Result<(), PassError> {
        let loops: Vec<OpId> = rw.ssa().op(op).preorder().skip(1).filter(|&o| rw.ssa().op(o).is::<scf::ParallelOp>()).collect();
        for o in loops {
            map(rw, o, 0, self.policy);
        }
        Ok(())
    }
}
