use super::*;

/// `pfrsqit1`（寄存器、寄存器）
#[mlir::op(
    "x86.pfrsqit1_rr",
    asmfmt = "pfrsqit1 $dst:mm1, $src2:mm2",
    mcfmt = "0F 0F /r({dst, src1}, src2) A7"
)]
#[derive(PartialEq)]
pub struct Pfrsqit1Rr {
    pub src1: ValueId,
    pub src2: ValueId,
    #[dtype]
    pub dst: Mmx,
}
