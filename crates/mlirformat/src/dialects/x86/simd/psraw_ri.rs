use super::*;

/// `psraw`（寄存器、立即数）
#[mlir::op(
    "x86.psraw_ri",
    asmfmt = "psraw $dst:xmm1, $imm:imm8",
    mcfmt = "66 0F 71 /4({dst, src1}) ib(imm)"
)]
#[derive(PartialEq)]
pub struct PsrawRi {
    pub src1: ValueId,
    pub imm: i64,
    #[dtype]
    pub dst: Vreg,
}
