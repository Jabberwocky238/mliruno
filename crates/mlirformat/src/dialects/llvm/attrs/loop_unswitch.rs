use crate::mlir;

/// 条件外提
#[mlir::attr(
    "llvm.loop_unswitch",
    format = "`<` struct(params) `>`"
)]
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
#[allow(non_snake_case)]
pub struct LoopUnswitch {
    pub partialDisable: Option<bool>,
}
