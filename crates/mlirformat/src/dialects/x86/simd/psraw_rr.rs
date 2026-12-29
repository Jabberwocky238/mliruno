use super::*;

/// `psraw`（寄存器、寄存器）
#[mlir::op(
    "x86.psraw_rr",
    asmfmt = "psraw $dst:xmm1, $src2:xmm2",
    mcfmt = "66 0F E1 /r({dst, src1}, src2)"
)]
#[derive(PartialEq)]
pub struct PsrawRr {
    pub src1: ValueId,
    pub src2: ValueId,
    #[dtype]
    pub dst: Vreg,
}
