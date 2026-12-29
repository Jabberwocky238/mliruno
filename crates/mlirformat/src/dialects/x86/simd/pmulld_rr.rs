use super::*;

/// `pmulld`（寄存器、寄存器）
#[mlir::op(
    "x86.pmulld_rr",
    asmfmt = "pmulld $dst:xmm1, $src2:xmm2",
    mcfmt = "66 0F 38 40 /r({dst, src1}, src2)"
)]
#[derive(PartialEq)]
pub struct PmulldRr {
    pub src1: ValueId,
    pub src2: ValueId,
    #[dtype]
    pub dst: Vreg,
}
