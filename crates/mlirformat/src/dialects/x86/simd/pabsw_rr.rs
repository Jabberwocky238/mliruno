use super::*;

/// `pabsw`（寄存器、寄存器）
#[mlir::op(
    "x86.pabsw_rr",
    asmfmt = "pabsw $dst:xmm1, $src1:xmm2",
    mcfmt = "66 0F 38 1D /r(dst, src1)"
)]
#[derive(PartialEq)]
pub struct PabswRr {
    pub src1: ValueId,
    #[dtype]
    pub dst: Vreg,
}
