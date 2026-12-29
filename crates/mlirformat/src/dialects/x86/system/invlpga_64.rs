use super::*;

/// `invlpga`（无操作数）
#[mlir::op(
    "x86.invlpga",
    asmfmt = "invlpga",
    mcfmt = "0F 01 DF"
)]
#[derive(PartialEq)]
pub struct Invlpga64 {
    pub rax: ValueId,
    pub ecx: ValueId,
}
