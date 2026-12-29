use super::*;

/// `psrlw`（寄存器、立即数）
#[mlir::op(
    "x86.psrlw_ri",
    asmfmt = "psrlw $dst:xmm1, $imm:imm8",
    mcfmt = "66 0F 71 /2({dst, src1}) ib(imm)"
)]
#[derive(PartialEq)]
pub struct PsrlwRi {
    pub src1: ValueId,
    pub imm: i64,
    #[dtype]
    pub dst: Vreg,
}
