use super::*;

/// `pshufhw`（寄存器、寄存器、立即数）
#[mlir::op(
    "x86.pshufhw_rri",
    asmfmt = "pshufhw $dst:xmm1, $src1:xmm2, $imm:imm8",
    mcfmt = "F3 0F 70 /r(dst, src1) ib(imm)"
)]
#[derive(PartialEq)]
pub struct PshufhwRri {
    pub src1: ValueId,
    pub imm: i64,
    #[dtype]
    pub dst: Vreg,
}
