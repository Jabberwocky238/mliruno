//! xegpu 方言的 pass（MLIR `mlir/lib/Dialect/XeGPU/Transforms`）

mod array_length;
mod blocking;
mod common;
mod linearize;
mod peephole;
mod wg_to_sg;

use alloc::string::String;

use mlircontext::{AttrData, AttrTrait, OpId};
use mlircontext::StaticSingleAssignment;
use mlirformat::dialects::{gpu, xevm::XeVMTarget};

pub use blocking::XeGPUBlocking;
pub use linearize::XeGPUVectorLinearize;
pub use peephole::XeGPUPeepholeOptimizer;
pub use wg_to_sg::XeGPUWgToSgDistribute;

/// 外层 `gpu.module` 的 `#xevm.target` 的芯片名（MLIR `xegpu::getChipStr`；没写 `chip` 时为默认 `bmg`）
pub(crate) fn chip(ssa: &StaticSingleAssignment<'_>, op: OpId) -> Option<String> {
    let ctx = ssa.ctx();
    let m = ssa.op(op).ancestors().find(|&p| ssa.op(p).is::<gpu::GPUModuleOp>())?;
    let g = ssa.op(m).get::<gpu::GPUModuleOp>()?;
    let Some(AttrData::Array(targets)) = g.targets.map(|x| ctx.attr_data(x)) else { return None };
    targets.iter().find_map(|&t| XeVMTarget::of(t, ctx)).map(|t| t.chip)
}

/// 芯片有 2D 块读写（`pvc` / `bmg` / `cri`）
pub(crate) fn block_io(chip: Option<&str>) -> bool {
    matches!(chip, Some("pvc" | "bmg" | "cri"))
}
