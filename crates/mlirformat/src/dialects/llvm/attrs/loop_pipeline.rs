use mlircontext::Attr;

use crate::mlir;

/// 循环流水
#[mlir::attr(
    "llvm.loop_pipeline",
    format = "`<` struct(params) `>`"
)]
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
#[allow(non_snake_case)]
pub struct LoopPipeline {
    pub disable: Option<bool>,
    pub initiationinterval: Option<Attr>,
}
