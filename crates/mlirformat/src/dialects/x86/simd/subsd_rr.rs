use super::*;

/// `subsd`（寄存器、寄存器）
#[mlir::op(
    "x86.subsd_rr",
    asmfmt = "subsd $dst:xmm1, $src2:xmm2",
    mcfmt = "F2 0F 5C /r({dst, src1}, src2)"
)]
#[derive(PartialEq)]
pub struct SubsdRr {
    pub src1: ValueId,
    pub src2: ValueId,
    #[dtype]
    pub dst: Vreg,
}
