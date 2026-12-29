use super::*;

/// `vphaddbw`（寄存器、寄存器）
#[mlir::op(
    "x86.vphaddbw_rr",
    asmfmt = "vphaddbw $dst:xmm1, $src1:xmm2",
    mcfmt = "XOP.128.09.W0 C1 /r(dst, src1)"
)]
#[derive(PartialEq)]
pub struct VphaddbwRr {
    pub src1: ValueId,
    #[dtype]
    pub dst: Vreg,
}
