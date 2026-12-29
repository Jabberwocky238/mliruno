use super::*;

/// `psrldq`（寄存器、立即数）
#[mlir::op(
    "x86.psrldq_ri",
    asmfmt = "psrldq $dst:xmm1, $imm:imm8",
    mcfmt = "66 0F 73 /3({dst, src1}) ib(imm)"
)]
#[derive(PartialEq)]
pub struct PsrldqRi {
    pub src1: ValueId,
    pub imm: i64,
    #[dtype]
    pub dst: Vreg,
}
