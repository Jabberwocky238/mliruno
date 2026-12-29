use super::*;

/// `wrmsr`（无操作数）
#[mlir::op(
    "x86.wrmsr",
    asmfmt = "wrmsr",
    mcfmt = "0F 30"
)]
#[derive(PartialEq)]
pub struct Wrmsr {
    pub eax: ValueId,
    pub ecx: ValueId,
    pub edx: ValueId,
}
