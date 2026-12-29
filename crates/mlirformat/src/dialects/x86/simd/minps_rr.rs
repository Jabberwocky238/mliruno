use super::*;

/// `minps`（寄存器、寄存器）
#[mlir::op(
    "x86.minps_rr",
    asmfmt = "minps $dst:xmm1, $src2:xmm2",
    mcfmt = "0F 5D /r({dst, src1}, src2)"
)]
#[derive(PartialEq)]
pub struct MinpsRr {
    pub src1: ValueId,
    pub src2: ValueId,
    #[dtype]
    pub dst: Vreg,
}
