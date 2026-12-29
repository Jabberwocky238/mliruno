use super::*;

/// `int`（立即数）
#[mlir::op(
    "x86.int_i",
    asmfmt = "int $imm:imm8",
    mcfmt = "CD ib(imm)"
)]
#[derive(PartialEq)]
pub struct IntI {
    pub imm: i64,
}
