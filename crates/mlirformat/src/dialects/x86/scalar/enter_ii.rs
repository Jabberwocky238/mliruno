use super::*;

/// `enter`（立即数、立即数）
#[mlir::op(
    "x86.enter_ii",
    asmfmt = "enter $imm:imm16, $imm2:imm8",
    mcfmt = "C8 iw(imm) ib(imm2)"
)]
#[derive(PartialEq)]
pub struct EnterIi {
    pub imm: i64,
    pub imm2: i64,
}
