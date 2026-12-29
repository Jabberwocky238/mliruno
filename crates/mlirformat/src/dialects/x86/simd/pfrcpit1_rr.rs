use super::*;

/// `pfrcpit1`（寄存器、寄存器）
#[mlir::op(
    "x86.pfrcpit1_rr",
    asmfmt = "pfrcpit1 $dst:mm1, $src2:mm2",
    mcfmt = "0F 0F /r({dst, src1}, src2) A6"
)]
#[derive(PartialEq)]
pub struct Pfrcpit1Rr {
    pub src1: ValueId,
    pub src2: ValueId,
    #[dtype]
    pub dst: Mmx,
}
