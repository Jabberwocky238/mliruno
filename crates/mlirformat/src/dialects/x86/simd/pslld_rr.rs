use super::*;

/// `pslld`（寄存器、寄存器）
#[mlir::op(
    "x86.pslld_rr",
    asmfmt = "pslld $dst:xmm1, $src2:xmm2",
    mcfmt = "66 0F F2 /r({dst, src1}, src2)"
)]
#[derive(PartialEq)]
pub struct PslldRr {
    pub src1: ValueId,
    pub src2: ValueId,
    #[dtype]
    pub dst: Vreg,
}
