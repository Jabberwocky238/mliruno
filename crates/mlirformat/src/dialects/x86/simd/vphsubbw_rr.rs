use super::*;

/// `vphsubbw`（寄存器、寄存器）
#[mlir::op(
    "x86.vphsubbw_rr",
    asmfmt = "vphsubbw $dst:xmm1, $src1:xmm2",
    mcfmt = "XOP.128.09.W0 E1 /r(dst, src1)"
)]
#[derive(PartialEq)]
pub struct VphsubbwRr {
    pub src1: ValueId,
    #[dtype]
    pub dst: Vreg,
}
