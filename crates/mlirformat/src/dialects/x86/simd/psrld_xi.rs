use super::*;

/// `psrld`（MMX 寄存器、立即数）
#[mlir::op(
    "x86.psrld_xi",
    asmfmt = "psrld $dst:mm1, $imm:imm8",
    mcfmt = "0F 72 /2({dst, src1}) ib(imm)"
)]
#[derive(PartialEq)]
pub struct PsrldXi {
    pub src1: ValueId,
    pub imm: i64,
    #[dtype]
    pub dst: Mmx,
}
