use super::*;

/// `pmulhuw`（寄存器、寄存器）
#[mlir::op(
    "x86.pmulhuw_rr",
    asmfmt = "pmulhuw $dst:xmm1, $src2:xmm2",
    mcfmt = "66 0F E4 /r({dst, src1}, src2)"
)]
#[derive(PartialEq)]
pub struct PmulhuwRr {
    pub src1: ValueId,
    pub src2: ValueId,
    #[dtype]
    pub dst: Vreg,
}
