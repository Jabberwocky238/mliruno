use mlircontext::Attr;

use crate::mlir;

/// 循环交错
#[mlir::attr(
    "llvm.loop_interleave",
    format = "`<` struct(params) `>`"
)]
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
#[allow(non_snake_case)]
pub struct LoopInterleave {
    pub count: Attr,
}
