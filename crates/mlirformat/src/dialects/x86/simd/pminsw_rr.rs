use super::*;

/// `pminsw`（寄存器、寄存器）
#[mlir::op(
    "x86.pminsw_rr",
    asmfmt = "pminsw $dst:xmm1, $src2:xmm2",
    mcfmt = "66 0F EA /r({dst, src1}, src2)"
)]
#[derive(PartialEq)]
pub struct PminswRr {
    pub src1: ValueId,
    pub src2: ValueId,
    #[dtype]
    pub dst: Vreg,
}
