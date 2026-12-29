use super::*;

/// `pslld`（寄存器、立即数）
#[mlir::op(
    "x86.pslld_ri",
    asmfmt = "pslld $dst:xmm1, $imm:imm8",
    mcfmt = "66 0F 72 /6({dst, src1}) ib(imm)"
)]
#[derive(PartialEq)]
pub struct PslldRi {
    pub src1: ValueId,
    pub imm: i64,
    #[dtype]
    pub dst: Vreg,
}
