use super::*;

/// `pfacc`（寄存器、寄存器）
#[mlir::op(
    "x86.pfacc_rr",
    asmfmt = "pfacc $dst:mm1, $src2:mm2",
    mcfmt = "0F 0F /r({dst, src1}, src2) AE"
)]
#[derive(PartialEq)]
pub struct PfaccRr {
    pub src1: ValueId,
    pub src2: ValueId,
    #[dtype]
    pub dst: Mmx,
}
