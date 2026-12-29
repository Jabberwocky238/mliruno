use super::*;

/// `knotd`（寄存器、寄存器）
#[mlir::op(
    "x86.knotd_rr",
    asmfmt = "knotd $dst:k1, $src1:k2",
    mcfmt = "VEX.128.66.0F.W1 44 /r(dst, src1)"
)]
#[derive(PartialEq)]
pub struct KnotdRr {
    pub src1: ValueId,
    #[dtype]
    pub dst: Kreg,
}
