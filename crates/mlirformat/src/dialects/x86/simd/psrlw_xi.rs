use super::*;

/// `psrlw`（MMX 寄存器、立即数）
#[mlir::op(
    "x86.psrlw_xi",
    asmfmt = "psrlw $dst:mm1, $imm:imm8",
    mcfmt = "0F 71 /2({dst, src1}) ib(imm)"
)]
#[derive(PartialEq)]
pub struct PsrlwXi {
    pub src1: ValueId,
    pub imm: i64,
    #[dtype]
    pub dst: Mmx,
}
