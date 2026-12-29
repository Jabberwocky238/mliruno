use super::*;

/// `cvtsd2ss`（寄存器、寄存器）
#[mlir::op(
    "x86.cvtsd2ss_rr",
    asmfmt = "cvtsd2ss $dst:xmm1, $src2:xmm2",
    mcfmt = "F2 0F 5A /r({dst, src1}, src2)"
)]
#[derive(PartialEq)]
pub struct Cvtsd2ssRr {
    pub src1: ValueId,
    pub src2: ValueId,
    #[dtype]
    pub dst: Vreg,
}
