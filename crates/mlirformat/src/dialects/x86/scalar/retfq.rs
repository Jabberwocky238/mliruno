use super::*;

/// `retfq`（无操作数）
#[mlir::op(
    "x86.retfq",
    asmfmt = "retfq",
    mcfmt = "REX.W CB",
    traits(IsTerminator)
)]
#[derive(PartialEq)]
pub struct Retfq {}
