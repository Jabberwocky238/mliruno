use super::*;

/// `psrad`（寄存器、立即数）
#[mlir::op(
    "x86.psrad_ri",
    asmfmt = "psrad $dst:xmm1, $imm:imm8",
    mcfmt = "66 0F 72 /4({dst, src1}) ib(imm)"
)]
#[derive(PartialEq)]
pub struct PsradRi {
    pub src1: ValueId,
    pub imm: i64,
    #[dtype]
    pub dst: Vreg,
}
