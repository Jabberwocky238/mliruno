use super::*;

/// `vmload`（无操作数）
#[mlir::op(
    "x86.vmload",
    asmfmt = "vmload",
    mcfmt = "0F 01 DA"
)]
#[derive(PartialEq)]
pub struct Vmload64 {
    pub rax: ValueId,
}
