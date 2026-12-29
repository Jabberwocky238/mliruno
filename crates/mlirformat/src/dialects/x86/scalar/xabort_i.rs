use super::*;

/// `xabort`（立即数）
#[mlir::op(
    "x86.xabort_i",
    asmfmt = "xabort $imm:imm8",
    mcfmt = "C6 F8 ib(imm)"
)]
#[derive(PartialEq)]
pub struct XabortI {
    pub imm: i64,
}
