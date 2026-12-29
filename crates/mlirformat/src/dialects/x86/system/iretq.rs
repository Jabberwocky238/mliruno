use super::*;

/// `iretq`（无操作数）
#[mlir::op(
    "x86.iretq",
    asmfmt = "iretq",
    mcfmt = "REX.W CF",
    traits(IsTerminator)
)]
#[derive(PartialEq)]
pub struct Iretq {}
