use super::*;

/// `psrld`（寄存器、立即数）
#[mlir::op(
    "x86.psrld_ri",
    asmfmt = "psrld $dst:xmm1, $imm:imm8",
    mcfmt = "66 0F 72 /2({dst, src1}) ib(imm)"
)]
#[derive(PartialEq)]
pub struct PsrldRi {
    pub src1: ValueId,
    pub imm: i64,
    #[dtype]
    pub dst: Vreg,
}
