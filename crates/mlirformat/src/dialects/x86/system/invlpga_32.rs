use super::*;

/// `invlpga`（无操作数）
#[mlir::op(
    "x86.invlpga",
    asmfmt = "invlpga",
    mcfmt = "0F 01 DF N.E."
)]
#[derive(PartialEq)]
pub struct Invlpga32 {
    pub eax: ValueId,
    pub ecx: ValueId,
}
