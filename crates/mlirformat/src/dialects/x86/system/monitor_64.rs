use super::*;

/// `monitor`（无操作数）
#[mlir::op(
    "x86.monitor",
    asmfmt = "monitor",
    mcfmt = "0F 01 C8"
)]
#[derive(PartialEq)]
pub struct Monitor64 {
    pub rax: ValueId,
    pub ecx: ValueId,
    pub edx: ValueId,
}
