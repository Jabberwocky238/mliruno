use super::*;

/// `vphaddwq`（寄存器、寄存器）
#[mlir::op(
    "x86.vphaddwq_rr",
    asmfmt = "vphaddwq $dst:xmm1, $src1:xmm2",
    mcfmt = "XOP.128.09.W0 C7 /r(dst, src1)"
)]
#[derive(PartialEq)]
pub struct VphaddwqRr {
    pub src1: ValueId,
    #[dtype]
    pub dst: Vreg,
}
