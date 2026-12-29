use super::*;

/// `wrmsrlist`（无操作数）
#[mlir::op(
    "x86.wrmsrlist",
    asmfmt = "wrmsrlist",
    mcfmt = "F3 0F 01 C6"
)]
#[derive(PartialEq)]
pub struct Wrmsrlist {
    pub rsi: ValueId,
    pub rdi: ValueId,
    pub rcx: ValueId,
}
