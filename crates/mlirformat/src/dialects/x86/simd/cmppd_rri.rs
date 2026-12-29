use super::*;

/// `cmppd`（寄存器、寄存器、立即数）
#[mlir::op(
    "x86.cmppd_rri",
    asmfmt = "cmppd $dst:xmm1, $src2:xmm2, $imm:imm8",
    mcfmt = "66 0F C2 /r({dst, src1}, src2) ib(imm)"
)]
#[derive(PartialEq)]
pub struct CmppdRri {
    pub src1: ValueId,
    pub src2: ValueId,
    pub imm: i64,
    #[dtype]
    pub dst: Vreg,
}
