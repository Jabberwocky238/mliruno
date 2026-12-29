use super::*;

/// `pmulhw`（寄存器、寄存器）
#[mlir::op(
    "x86.pmulhw_rr",
    asmfmt = "pmulhw $dst:xmm1, $src2:xmm2",
    mcfmt = "66 0F E5 /r({dst, src1}, src2)"
)]
#[derive(PartialEq)]
pub struct PmulhwRr {
    pub src1: ValueId,
    pub src2: ValueId,
    #[dtype]
    pub dst: Vreg,
}
