use super::*;

/// `kandd`（寄存器、寄存器、寄存器）
#[mlir::op(
    "x86.kandd_rrr",
    asmfmt = "kandd $dst:k1, $src1:k2, $src2:k3",
    mcfmt = "VEX.256.66.0F.W1(src1) 41 /r(dst, src2)"
)]
#[derive(PartialEq)]
pub struct KanddRrr {
    pub src1: ValueId,
    pub src2: ValueId,
    #[dtype]
    pub dst: Kreg,
}
