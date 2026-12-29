use super::*;

/// `vprotd`（寄存器、寄存器、立即数）
#[mlir::op(
    "x86.vprotd_rri",
    asmfmt = "vprotd $dst:xmm1, $src1:xmm2, $imm:imm8",
    mcfmt = "XOP.128.08.W0 C2 /r(dst, src1) ib(imm)"
)]
#[derive(PartialEq)]
pub struct VprotdRri {
    pub src1: ValueId,
    pub imm: i64,
    #[dtype]
    pub dst: Vreg,
}
