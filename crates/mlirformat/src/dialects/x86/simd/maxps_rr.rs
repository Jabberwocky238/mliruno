use super::*;

/// `maxps`（寄存器、寄存器）
#[mlir::op(
    "x86.maxps_rr",
    asmfmt = "maxps $dst:xmm1, $src2:xmm2",
    mcfmt = "0F 5F /r({dst, src1}, src2)"
)]
#[derive(PartialEq)]
pub struct MaxpsRr {
    pub src1: ValueId,
    pub src2: ValueId,
    #[dtype]
    pub dst: Vreg,
}
