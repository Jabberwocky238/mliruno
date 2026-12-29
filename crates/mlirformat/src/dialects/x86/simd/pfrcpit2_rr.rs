use super::*;

/// `pfrcpit2`（寄存器、寄存器）
#[mlir::op(
    "x86.pfrcpit2_rr",
    asmfmt = "pfrcpit2 $dst:mm1, $src2:mm2",
    mcfmt = "0F 0F /r({dst, src1}, src2) B6"
)]
#[derive(PartialEq)]
pub struct Pfrcpit2Rr {
    pub src1: ValueId,
    pub src2: ValueId,
    #[dtype]
    pub dst: Mmx,
}
