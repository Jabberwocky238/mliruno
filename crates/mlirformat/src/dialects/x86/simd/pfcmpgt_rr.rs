use super::*;

/// `pfcmpgt`（寄存器、寄存器）
#[mlir::op(
    "x86.pfcmpgt_rr",
    asmfmt = "pfcmpgt $dst:mm1, $src2:mm2",
    mcfmt = "0F 0F /r({dst, src1}, src2) A0"
)]
#[derive(PartialEq)]
pub struct PfcmpgtRr {
    pub src1: ValueId,
    pub src2: ValueId,
    #[dtype]
    pub dst: Mmx,
}
