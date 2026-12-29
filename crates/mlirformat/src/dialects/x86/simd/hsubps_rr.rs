use super::*;

/// `hsubps`（寄存器、寄存器）
#[mlir::op(
    "x86.hsubps_rr",
    asmfmt = "hsubps $dst:xmm1, $src2:xmm2",
    mcfmt = "F2 0F 7D /r({dst, src1}, src2)"
)]
#[derive(PartialEq)]
pub struct HsubpsRr {
    pub src1: ValueId,
    pub src2: ValueId,
    #[dtype]
    pub dst: Vreg,
}
