use super::*;

/// `vmsave`（无操作数）
#[mlir::op(
    "x86.vmsave",
    asmfmt = "vmsave",
    mcfmt = "0F 01 DB"
)]
#[derive(PartialEq)]
pub struct Vmsave64 {
    pub rax: ValueId,
}
