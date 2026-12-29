use super::*;

/// `jmpabs`（立即数）
#[mlir::op(
    "x86.jmpabs_i",
    asmfmt = "jmpabs $imm:imm64",
    mcfmt = "REX2 A1 io(imm)"
)]
#[derive(PartialEq)]
pub struct JmpabsI {
    pub imm: i64,
}
