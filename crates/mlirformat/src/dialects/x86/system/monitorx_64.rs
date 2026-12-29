use super::*;

/// `monitorx`（无操作数）
#[mlir::op(
    "x86.monitorx",
    asmfmt = "monitorx",
    mcfmt = "0F 01 FA"
)]
#[derive(PartialEq)]
pub struct Monitorx64 {
    pub rax: ValueId,
    pub ecx: ValueId,
    pub edx: ValueId,
}
