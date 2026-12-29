use super::*;

/// `pfpnacc`（寄存器、寄存器）
#[mlir::op(
    "x86.pfpnacc_rr",
    asmfmt = "pfpnacc $dst:mm1, $src2:mm2",
    mcfmt = "0F 0F /r({dst, src1}, src2) 8E"
)]
#[derive(PartialEq)]
pub struct PfpnaccRr {
    pub src1: ValueId,
    pub src2: ValueId,
    #[dtype]
    pub dst: Mmx,
}
