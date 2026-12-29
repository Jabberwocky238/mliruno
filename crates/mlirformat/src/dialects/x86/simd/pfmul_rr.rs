use super::*;

/// `pfmul`（寄存器、寄存器）
#[mlir::op(
    "x86.pfmul_rr",
    asmfmt = "pfmul $dst:mm1, $src2:mm2",
    mcfmt = "0F 0F /r({dst, src1}, src2) B4"
)]
#[derive(PartialEq)]
pub struct PfmulRr {
    pub src1: ValueId,
    pub src2: ValueId,
    #[dtype]
    pub dst: Mmx,
}
