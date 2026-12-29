use super::*;

/// `pfmax`（寄存器、寄存器）
#[mlir::op(
    "x86.pfmax_rr",
    asmfmt = "pfmax $dst:mm1, $src2:mm2",
    mcfmt = "0F 0F /r({dst, src1}, src2) A4"
)]
#[derive(PartialEq)]
pub struct PfmaxRr {
    pub src1: ValueId,
    pub src2: ValueId,
    #[dtype]
    pub dst: Mmx,
}
