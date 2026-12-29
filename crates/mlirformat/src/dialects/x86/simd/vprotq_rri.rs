use super::*;

/// `vprotq`（寄存器、寄存器、立即数）
#[mlir::op(
    "x86.vprotq_rri",
    asmfmt = "vprotq $dst:xmm1, $src1:xmm2, $imm:imm8",
    mcfmt = "XOP.128.08.W0 C3 /r(dst, src1) ib(imm)"
)]
#[derive(PartialEq)]
pub struct VprotqRri {
    pub src1: ValueId,
    pub imm: i64,
    #[dtype]
    pub dst: Vreg,
}
