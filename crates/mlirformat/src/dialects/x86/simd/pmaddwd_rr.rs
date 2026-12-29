use super::*;

/// `pmaddwd`（寄存器、寄存器）
#[mlir::op(
    "x86.pmaddwd_rr",
    asmfmt = "pmaddwd $dst:xmm1, $src2:xmm2",
    mcfmt = "66 0F F5 /r({dst, src1}, src2)"
)]
#[derive(PartialEq)]
pub struct PmaddwdRr {
    pub src1: ValueId,
    pub src2: ValueId,
    #[dtype]
    pub dst: Vreg,
}
