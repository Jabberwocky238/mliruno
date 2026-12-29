use super::*;

/// `pshufb`（寄存器、寄存器）
#[mlir::op(
    "x86.pshufb_rr",
    asmfmt = "pshufb $dst:xmm1, $src2:xmm2",
    mcfmt = "66 0F 38 00 /r({dst, src1}, src2)"
)]
#[derive(PartialEq)]
pub struct PshufbRr {
    pub src1: ValueId,
    pub src2: ValueId,
    #[dtype]
    pub dst: Vreg,
}
