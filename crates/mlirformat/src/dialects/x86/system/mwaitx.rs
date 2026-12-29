use super::*;

/// `mwaitx`（无操作数）
#[mlir::op(
    "x86.mwaitx",
    asmfmt = "mwaitx",
    mcfmt = "0F 01 FB"
)]
#[derive(PartialEq)]
pub struct Mwaitx {
    pub ecx: ValueId,
    pub eax: ValueId,
    pub ebx: ValueId,
}
