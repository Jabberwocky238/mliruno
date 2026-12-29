use super::*;

/// `vmload`（无操作数）
#[mlir::op(
    "x86.vmload",
    asmfmt = "vmload",
    mcfmt = "0F 01 DA N.E."
)]
#[derive(PartialEq)]
pub struct Vmload32 {
    pub eax: ValueId,
}
