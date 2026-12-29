use super::*;

/// `wbinvd`（无操作数）
#[mlir::op(
    "x86.wbinvd",
    asmfmt = "wbinvd",
    mcfmt = "0F 09"
)]
#[derive(PartialEq)]
pub struct Wbinvd {}
