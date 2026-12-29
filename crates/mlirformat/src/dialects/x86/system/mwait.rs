use super::*;

/// `mwait`（无操作数）
#[mlir::op(
    "x86.mwait",
    asmfmt = "mwait",
    mcfmt = "0F 01 C9"
)]
#[derive(PartialEq)]
pub struct Mwait {
    pub ecx: ValueId,
    pub eax: ValueId,
}
