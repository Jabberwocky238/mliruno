use super::*;

/// `knotb`（寄存器、寄存器）
#[mlir::op(
    "x86.knotb_rr",
    asmfmt = "knotb $dst:k1, $src1:k2",
    mcfmt = "VEX.128.66.0F.W0 44 /r(dst, src1)"
)]
#[derive(PartialEq)]
pub struct KnotbRr {
    pub src1: ValueId,
    #[dtype]
    pub dst: Kreg,
}
