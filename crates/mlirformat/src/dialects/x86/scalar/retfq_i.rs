use super::*;

/// `retfq`（立即数）
#[mlir::op(
    "x86.retfq_i",
    asmfmt = "retfq $imm:imm16",
    mcfmt = "REX.W CA iw(imm)",
    traits(IsTerminator)
)]
#[derive(PartialEq)]
pub struct RetfqI {
    pub imm: i64,
}
