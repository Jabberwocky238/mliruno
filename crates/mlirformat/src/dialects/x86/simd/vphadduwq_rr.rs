use super::*;

/// `vphadduwq`（寄存器、寄存器）
#[mlir::op(
    "x86.vphadduwq_rr",
    asmfmt = "vphadduwq $dst:xmm1, $src1:xmm2",
    mcfmt = "XOP.128.09.W0 D7 /r(dst, src1)"
)]
#[derive(PartialEq)]
pub struct VphadduwqRr {
    pub src1: ValueId,
    #[dtype]
    pub dst: Vreg,
}
