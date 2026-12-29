use super::*;

/// `pmaxsb`（寄存器、寄存器）
#[mlir::op(
    "x86.pmaxsb_rr",
    asmfmt = "pmaxsb $dst:xmm1, $src2:xmm2",
    mcfmt = "66 0F 38 3C /r({dst, src1}, src2)"
)]
#[derive(PartialEq)]
pub struct PmaxsbRr {
    pub src1: ValueId,
    pub src2: ValueId,
    #[dtype]
    pub dst: Vreg,
}
