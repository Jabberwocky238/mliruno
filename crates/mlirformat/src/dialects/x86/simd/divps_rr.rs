use super::*;

/// `divps`（寄存器、寄存器）
#[mlir::op(
    "x86.divps_rr",
    asmfmt = "divps $dst:xmm1, $src2:xmm2",
    mcfmt = "0F 5E /r({dst, src1}, src2)"
)]
#[derive(PartialEq)]
pub struct DivpsRr {
    pub src1: ValueId,
    pub src2: ValueId,
    #[dtype]
    pub dst: Vreg,
}
