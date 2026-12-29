use super::*;

/// `vphaddubq`（寄存器、寄存器）
#[mlir::op(
    "x86.vphaddubq_rr",
    asmfmt = "vphaddubq $dst:xmm1, $src1:xmm2",
    mcfmt = "XOP.128.09.W0 D3 /r(dst, src1)"
)]
#[derive(PartialEq)]
pub struct VphaddubqRr {
    pub src1: ValueId,
    #[dtype]
    pub dst: Vreg,
}
