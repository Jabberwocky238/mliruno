use alloc::vec::Vec;

use crate::{Location, mlir};
use crate::dialects::llvm::{AccessGroup, LoopDistribute, LoopInterleave, LoopLICM, LoopPeeled, LoopPipeline, LoopUnroll, LoopUnrollAndJam, LoopUnswitch, LoopVectorize};

/// 循环标注（`llvm.loop` 元数据）
#[mlir::attr(
    "llvm.loop_annotation",
    format = "`<` struct(params) `>`"
)]
#[derive(Debug, Clone, Default, PartialEq, Eq)]
#[allow(non_snake_case)]
pub struct LoopAnnotation {
    pub disableNonforced: Option<bool>,
    pub vectorize: Option<LoopVectorize>,
    pub interleave: Option<LoopInterleave>,
    pub unroll: Option<LoopUnroll>,
    pub unrollAndJam: Option<LoopUnrollAndJam>,
    pub licm: Option<LoopLICM>,
    pub distribute: Option<LoopDistribute>,
    pub pipeline: Option<LoopPipeline>,
    pub peeled: Option<LoopPeeled>,
    pub unswitch: Option<LoopUnswitch>,
    pub mustProgress: Option<bool>,
    pub isVectorized: Option<bool>,
    pub startLoc: Option<Location>,
    pub endLoc: Option<Location>,
    #[param(default)]
    pub parallelAccesses: Vec<AccessGroup>,
}
