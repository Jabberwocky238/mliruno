use super::*;

/// `monitor`（无操作数）
#[mlir::op(
    "x86.monitor",
    asmfmt = "monitor",
    mcfmt = "0F 01 C8 N.E."
)]
#[derive(PartialEq)]
pub struct Monitor32 {
    pub eax: ValueId,
    pub ecx: ValueId,
    pub edx: ValueId,
}
