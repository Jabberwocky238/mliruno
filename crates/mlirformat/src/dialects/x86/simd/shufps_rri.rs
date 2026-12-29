use super::*;

/// `shufps`（寄存器、寄存器、立即数）
#[mlir::op(
    "x86.shufps_rri",
    asmfmt = "shufps $dst:xmm1, $src2:xmm2, $imm:imm8",
    mcfmt = "0F C6 /r({dst, src1}, src2) ib(imm)"
)]
#[derive(PartialEq)]
pub struct ShufpsRri {
    pub src1: ValueId,
    pub src2: ValueId,
    pub imm: i64,
    #[dtype]
    pub dst: Vreg,
}
