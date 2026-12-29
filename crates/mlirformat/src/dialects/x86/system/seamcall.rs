use super::*;

/// `seamcall`（无操作数）
#[mlir::op(
    "x86.seamcall",
    asmfmt = "seamcall",
    mcfmt = "66 0F 01 CF"
)]
#[derive(PartialEq)]
pub struct Seamcall {}
