use super::*;

/// `rdmsrlist`（无操作数）
#[mlir::op(
    "x86.rdmsrlist",
    asmfmt = "rdmsrlist",
    mcfmt = "F2 0F 01 C6"
)]
#[derive(PartialEq)]
pub struct Rdmsrlist {
    pub rsi: ValueId,
    pub rdi: ValueId,
    pub rcx: ValueId,
}
