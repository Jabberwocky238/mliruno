use super::*;

/// `vphaddubd`（寄存器、寄存器）
#[mlir::op(
    "x86.vphaddubd_rr",
    asmfmt = "vphaddubd $dst:xmm1, $src1:xmm2",
    mcfmt = "XOP.128.09.W0 D2 /r(dst, src1)"
)]
#[derive(PartialEq)]
pub struct VphaddubdRr {
    pub src1: ValueId,
    #[dtype]
    pub dst: Vreg,
}
