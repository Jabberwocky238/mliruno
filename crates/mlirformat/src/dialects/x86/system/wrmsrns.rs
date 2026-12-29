use super::*;

/// `wrmsrns`（无操作数）
#[mlir::op(
    "x86.wrmsrns",
    asmfmt = "wrmsrns",
    mcfmt = "0F 01 C6"
)]
#[derive(PartialEq)]
pub struct Wrmsrns {
    pub eax: ValueId,
    pub ecx: ValueId,
    pub edx: ValueId,
}
