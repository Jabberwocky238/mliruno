use super::*;

/// `pfcmpeq`（寄存器、寄存器）
#[mlir::op(
    "x86.pfcmpeq_rr",
    asmfmt = "pfcmpeq $dst:mm1, $src2:mm2",
    mcfmt = "0F 0F /r({dst, src1}, src2) B0"
)]
#[derive(PartialEq)]
pub struct PfcmpeqRr {
    pub src1: ValueId,
    pub src2: ValueId,
    #[dtype]
    pub dst: Mmx,
}
