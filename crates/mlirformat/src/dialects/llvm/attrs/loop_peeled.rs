use mlircontext::Attr;

use crate::mlir;

/// 循环剥离
#[mlir::attr(
    "llvm.loop_peeled",
    format = "`<` struct(params) `>`"
)]
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
#[allow(non_snake_case)]
pub struct LoopPeeled {
    pub count: Option<Attr>,
}
