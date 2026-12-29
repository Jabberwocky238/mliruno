use super::*;

/// `pfadd`（寄存器、寄存器）
#[mlir::op(
    "x86.pfadd_rr",
    asmfmt = "pfadd $dst:mm1, $src2:mm2",
    mcfmt = "0F 0F /r({dst, src1}, src2) 9E"
)]
#[derive(PartialEq)]
pub struct PfaddRr {
    pub src1: ValueId,
    pub src2: ValueId,
    #[dtype]
    pub dst: Mmx,
}
