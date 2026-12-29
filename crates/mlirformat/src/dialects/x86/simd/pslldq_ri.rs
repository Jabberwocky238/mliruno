use super::*;

/// `pslldq`（寄存器、立即数）
#[mlir::op(
    "x86.pslldq_ri",
    asmfmt = "pslldq $dst:xmm1, $imm:imm8",
    mcfmt = "66 0F 73 /7({dst, src1}) ib(imm)"
)]
#[derive(PartialEq)]
pub struct PslldqRi {
    pub src1: ValueId,
    pub imm: i64,
    #[dtype]
    pub dst: Vreg,
}
