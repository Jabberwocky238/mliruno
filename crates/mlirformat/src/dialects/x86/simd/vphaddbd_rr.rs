use super::*;

/// `vphaddbd`（寄存器、寄存器）
#[mlir::op(
    "x86.vphaddbd_rr",
    asmfmt = "vphaddbd $dst:xmm1, $src1:xmm2",
    mcfmt = "XOP.128.09.W0 C2 /r(dst, src1)"
)]
#[derive(PartialEq)]
pub struct VphaddbdRr {
    pub src1: ValueId,
    #[dtype]
    pub dst: Vreg,
}
