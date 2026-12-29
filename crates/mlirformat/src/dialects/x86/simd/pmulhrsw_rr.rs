use super::*;

/// `pmulhrsw`（寄存器、寄存器）
#[mlir::op(
    "x86.pmulhrsw_rr",
    asmfmt = "pmulhrsw $dst:xmm1, $src2:xmm2",
    mcfmt = "66 0F 38 0B /r({dst, src1}, src2)"
)]
#[derive(PartialEq)]
pub struct PmulhrswRr {
    pub src1: ValueId,
    pub src2: ValueId,
    #[dtype]
    pub dst: Vreg,
}
