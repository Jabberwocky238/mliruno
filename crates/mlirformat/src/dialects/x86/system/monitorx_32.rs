use super::*;

/// `monitorx`（无操作数）
#[mlir::op(
    "x86.monitorx",
    asmfmt = "monitorx",
    mcfmt = "0F 01 FA N.E."
)]
#[derive(PartialEq)]
pub struct Monitorx32 {
    pub eax: ValueId,
    pub ecx: ValueId,
    pub edx: ValueId,
}
