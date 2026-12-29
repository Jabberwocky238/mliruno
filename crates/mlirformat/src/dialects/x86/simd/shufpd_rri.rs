use super::*;

/// `shufpd`（寄存器、寄存器、立即数）
#[mlir::op(
    "x86.shufpd_rri",
    asmfmt = "shufpd $dst:xmm1, $src2:xmm2, $imm:imm8",
    mcfmt = "66 0F C6 /r({dst, src1}, src2) ib(imm)"
)]
#[derive(PartialEq)]
pub struct ShufpdRri {
    pub src1: ValueId,
    pub src2: ValueId,
    pub imm: i64,
    #[dtype]
    pub dst: Vreg,
}
