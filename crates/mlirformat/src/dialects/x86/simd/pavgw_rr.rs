use super::*;

/// `pavgw`（寄存器、寄存器）
#[mlir::op(
    "x86.pavgw_rr",
    asmfmt = "pavgw $dst:xmm1, $src2:xmm2",
    mcfmt = "66 0F E3 /r({dst, src1}, src2)"
)]
#[derive(PartialEq)]
pub struct PavgwRr {
    pub src1: ValueId,
    pub src2: ValueId,
    #[dtype]
    pub dst: Vreg,
}
