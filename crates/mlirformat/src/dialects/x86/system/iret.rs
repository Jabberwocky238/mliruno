use super::*;

/// `iret`（无操作数）
#[mlir::op(
    "x86.iret",
    asmfmt = "iret",
    mcfmt = "66 CF o16",
    traits(IsTerminator)
)]
#[derive(PartialEq)]
pub struct Iret {}
