use super::*;

/// `vphadddq`（寄存器、寄存器）
#[mlir::op(
    "x86.vphadddq_rr",
    asmfmt = "vphadddq $dst:xmm1, $src1:xmm2",
    mcfmt = "XOP.128.09.W0 CB /r(dst, src1)"
)]
#[derive(PartialEq)]
pub struct VphadddqRr {
    pub src1: ValueId,
    #[dtype]
    pub dst: Vreg,
}
