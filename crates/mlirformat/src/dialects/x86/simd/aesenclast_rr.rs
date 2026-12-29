use super::*;

/// `aesenclast`（寄存器、寄存器）
#[mlir::op(
    "x86.aesenclast_rr",
    asmfmt = "aesenclast $dst:xmm1, $src2:xmm2",
    mcfmt = "66 0F 38 DD /r({dst, src1}, src2)"
)]
#[derive(PartialEq)]
pub struct AesenclastRr {
    pub src1: ValueId,
    pub src2: ValueId,
    #[dtype]
    pub dst: Vreg,
}
