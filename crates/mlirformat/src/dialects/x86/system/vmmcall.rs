use super::*;

/// `vmmcall`（无操作数）
#[mlir::op(
    "x86.vmmcall",
    asmfmt = "vmmcall",
    mcfmt = "0F 01 D9"
)]
#[derive(PartialEq)]
pub struct Vmmcall {}
