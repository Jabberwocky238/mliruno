use super::*;

/// `pfnacc`（寄存器、寄存器）
#[mlir::op(
    "x86.pfnacc_rr",
    asmfmt = "pfnacc $dst:mm1, $src2:mm2",
    mcfmt = "0F 0F /r({dst, src1}, src2) 8A"
)]
#[derive(PartialEq)]
pub struct PfnaccRr {
    pub src1: ValueId,
    pub src2: ValueId,
    #[dtype]
    pub dst: Mmx,
}
