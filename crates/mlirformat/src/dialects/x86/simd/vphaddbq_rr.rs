use super::*;

/// `vphaddbq`（寄存器、寄存器）
#[mlir::op(
    "x86.vphaddbq_rr",
    asmfmt = "vphaddbq $dst:xmm1, $src1:xmm2",
    mcfmt = "XOP.128.09.W0 C3 /r(dst, src1)"
)]
#[derive(PartialEq)]
pub struct VphaddbqRr {
    pub src1: ValueId,
    #[dtype]
    pub dst: Vreg,
}
