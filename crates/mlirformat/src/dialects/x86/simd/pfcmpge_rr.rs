use super::*;

/// `pfcmpge`（寄存器、寄存器）
#[mlir::op(
    "x86.pfcmpge_rr",
    asmfmt = "pfcmpge $dst:mm1, $src2:mm2",
    mcfmt = "0F 0F /r({dst, src1}, src2) 90"
)]
#[derive(PartialEq)]
pub struct PfcmpgeRr {
    pub src1: ValueId,
    pub src2: ValueId,
    #[dtype]
    pub dst: Mmx,
}
