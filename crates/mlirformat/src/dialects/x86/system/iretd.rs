use super::*;

/// `iretd`（无操作数）
#[mlir::op(
    "x86.iretd",
    asmfmt = "iretd",
    mcfmt = "CF o32",
    traits(IsTerminator)
)]
#[derive(PartialEq)]
pub struct Iretd {}
