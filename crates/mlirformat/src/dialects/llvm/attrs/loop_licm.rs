use crate::mlir;

/// 循环不变量外提
#[mlir::attr(
    "llvm.loop_licm",
    format = "`<` struct(params) `>`"
)]
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
#[allow(non_snake_case)]
pub struct LoopLICM {
    pub disable: Option<bool>,
    pub versioningDisable: Option<bool>,
}
