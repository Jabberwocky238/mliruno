use super::*;

/// `subpd`（寄存器、寄存器）
#[mlir::op(
    "x86.subpd_rr",
    asmfmt = "subpd $dst:xmm1, $src2:xmm2",
    mcfmt = "66 0F 5C /r({dst, src1}, src2)"
)]
#[derive(PartialEq)]
pub struct SubpdRr {
    pub src1: ValueId,
    pub src2: ValueId,
    #[dtype]
    pub dst: Vreg,
}
