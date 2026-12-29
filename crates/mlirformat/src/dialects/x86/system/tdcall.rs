use super::*;

/// `tdcall`（无操作数）
#[mlir::op(
    "x86.tdcall",
    asmfmt = "tdcall",
    mcfmt = "66 0F 01 CC"
)]
#[derive(PartialEq)]
pub struct Tdcall {}
