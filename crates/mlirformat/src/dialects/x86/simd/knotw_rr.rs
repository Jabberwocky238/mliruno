use super::*;

/// `knotw`（寄存器、寄存器）
#[mlir::op(
    "x86.knotw_rr",
    asmfmt = "knotw $dst:k1, $src1:k2",
    mcfmt = "VEX.128.0F.W0 44 /r(dst, src1)"
)]
#[derive(PartialEq)]
pub struct KnotwRr {
    pub src1: ValueId,
    #[dtype]
    pub dst: Kreg,
}
