//! xegpu 方言的 pass（MLIR `mlir/lib/Dialect/XeGPU/Transforms`）

mod array_length;
mod blocking;
mod common;
mod layout;
mod linearize;
mod peephole;
mod recover;
mod wg_to_sg;

use alloc::string::String;

use mlircontext::{Attribute, OpId};
use mlirformat::SsaCfg;
use mlirformat::dialects::gpu;

pub use blocking::XeGPUBlocking;
pub use linearize::XeGPUVectorLinearize;
pub use peephole::XeGPUPeepholeOptimizer;
pub use wg_to_sg::XeGPUWgToSgDistribute;

/// 外层 `gpu.module` 的 `#xevm.target` 的芯片名（MLIR `xegpu::getChipStr`；没写 `chip` 时为默认 `bmg`）
pub(crate) fn chip(ssa: &SsaCfg<'_>, op: OpId) -> Option<String> {
    let m = ssa.op(op).ancestors().find(|&p| ssa.op(p).get::<gpu::GPUModuleOp>().is_some())?;
    let g = ssa.op(m).get::<gpu::GPUModuleOp>()?;
    let Some(Attribute::Array(targets)) = &g.targets else { return None };
    targets.iter().find_map(|t| match t {
        Attribute::Extended { ext, .. } if &*ext.name == "xevm.target" => {
            let body = ext.body.as_deref().unwrap_or("");
            Some(match body.find("chip = \"") {
                Some(i) => body[i + 8..].split('"').next().unwrap_or("").into(),
                None => String::from("bmg"),
            })
        }
        _ => None,
    })
}

/// 芯片有 2D 块读写（`pvc` / `bmg` / `cri`）
pub(crate) fn block_io(chip: Option<&str>) -> bool {
    matches!(chip, Some("pvc" | "bmg" | "cri"))
}
