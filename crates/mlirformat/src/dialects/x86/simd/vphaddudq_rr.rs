use super::*;

/// `vphaddudq`（寄存器、寄存器）
#[mlir::op(
    "x86.vphaddudq_rr",
    asmfmt = "vphaddudq $dst:xmm1, $src1:xmm2",
    mcfmt = "XOP.128.09.W0 DB /r(dst, src1)"
)]
#[derive(PartialEq)]
pub struct VphaddudqRr {
    pub src1: ValueId,
    #[dtype]
    pub dst: Vreg,
}
