use crate::{AffineMap, mlir};
use crate::dialects::gpu::Processor;

/// 循环的一维怎么映射到处理器
#[mlir::attr(
    "gpu.loop_dim_map",
    format = "`<` struct(params) `>`"
)]
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ParallelLoopDimMapping {
    pub processor: Processor,
    pub map: AffineMap,
    pub bound: AffineMap,
}
