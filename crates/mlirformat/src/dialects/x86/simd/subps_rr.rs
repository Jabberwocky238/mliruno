use super::*;

/// `subps`（寄存器、寄存器）
#[mlir::op(
    "x86.subps_rr",
    asmfmt = "subps $dst:xmm1, $src2:xmm2",
    mcfmt = "0F 5C /r({dst, src1}, src2)"
)]
#[derive(PartialEq)]
pub struct SubpsRr {
    pub src1: ValueId,
    pub src2: ValueId,
    #[dtype]
    pub dst: Vreg,
}
