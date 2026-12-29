use super::*;

/// `into`（无操作数）
#[mlir::op(
    "x86.into",
    asmfmt = "into",
    mcfmt = "CE N.E."
)]
#[derive(PartialEq)]
pub struct Into {
    pub flags: ValueId,
}
