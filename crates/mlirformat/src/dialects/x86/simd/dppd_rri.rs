use super::*;

/// `dppd`（寄存器、寄存器、立即数）
#[mlir::op(
    "x86.dppd_rri",
    asmfmt = "dppd $dst:xmm1, $src2:xmm2, $imm:imm8",
    mcfmt = "66 0F 3A 41 /r({dst, src1}, src2) ib(imm)"
)]
#[derive(PartialEq)]
pub struct DppdRri {
    pub src1: ValueId,
    pub src2: ValueId,
    pub imm: i64,
    #[dtype]
    pub dst: Vreg,
}
