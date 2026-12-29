//! `gpu-map-parallel-loops`（MLIR `ParallelLoopMapper.cpp`）：给最外层的 `scf.parallel` 各维标上映射到 block、
//! 内一层映射到 thread，再往里为 sequential；每层最多 3 维用硬件编号，其余 sequential。
//! 选项 `mapping-policy`：`outermost-first`（缺省，外维给 x）或 `innermost-first`（内维给 x）。

use alloc::boxed::Box;
use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

use functable::MultiThreadExecutor;
use mlircontext::{Attr, AttrData, TypeData, Sym, OpId};
use mlirformat::dialects::scf;
use StaticSingleAssignment;

use crate::{Pass, PassCx, PassError};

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
fn processor(level: usize, dim: usize) -> &'static str {
    match (level, dim) {
        (0, 0) => "block_x",
        (0, 1) => "block_y",
        (0, 2) => "block_z",
        (1, 0) => "thread_x",
        (1, 1) => "thread_y",
        (1, 2) => "thread_z",
        _ => "sequential",
    }
}

fn dim_map(p: &str) -> Attr {
    let body = format!("<processor = {p}, map = (d0) -> (d0), bound = (d0) -> (d0)>");
    AttrData::Extended { ext: Box::new(Extended { name: Str::from("gpu.loop_dim_map"), body: Some(Str::from(body)), params: Vec::new() }), ty: None }
}

fn has_mapping(ssa: &StaticSingleAssignment<'_>, o: OpId) -> bool {
    ssa.op(o).data().has_attr(ssa.cfg().interners(), "mapping")
}

/// MLIR `mapParallelOp`
fn map(ssa: &mut StaticSingleAssignment<'_>, o: OpId, level: usize, policy: MappingPolicy) {
    let Some(p) = ssa.op(o).get::<scf::ParallelOp>() else { return };
    let nested_in_parallel = ssa.op(o).ancestors().any(|a| ssa.op(a).is::<scf::ParallelOp>());
    if has_mapping(ssa, o) || (level == 0 && nested_in_parallel) {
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
            dim_map(processor(level, hw))
        })
        .collect();
    ssa.op_mut(o).edit_attrs(|op, itn| op.push_attr(itn, NamedAttr { name: Str::from(String::from("mapping")), value: Some(AttrData::Array(attrs)) }));
    let next = (level + 1).min(2);
    let body: Vec<OpId> = ssa.region(p.region).blocks().iter().flat_map(|&b| ssa.block(b).ops().collect::<Vec<_>>()).collect();
    for c in body {
        if ssa.op(c).is::<scf::ParallelOp>() {
            map(ssa, c, next, policy);
        }
    }
}

impl Pass for GpuMapParallelLoops {
    fn name(&self) -> &str {
        "gpu-map-parallel-loops"
    }

    fn run<'a>(&self, _: PassCx<'_>, ssa: &mut StaticSingleAssignment<'_>, op: OpId, _: &MultiThreadExecutor) -> Result<(), PassError> {
        let loops: Vec<OpId> = ssa.op(op).preorder().skip(1).filter(|&o| ssa.op(o).is::<scf::ParallelOp>()).collect();
        for o in loops {
            map(ssa, o, 0, self.policy);
        }
        Ok(())
    }
}
