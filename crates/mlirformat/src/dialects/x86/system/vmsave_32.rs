use super::*;

/// `vmsave`（无操作数）
#[mlir::op(
    "x86.vmsave",
    asmfmt = "vmsave",
    mcfmt = "0F 01 DB N.E."
)]
#[derive(PartialEq)]
pub struct Vmsave32 {
    pub eax: ValueId,
}
