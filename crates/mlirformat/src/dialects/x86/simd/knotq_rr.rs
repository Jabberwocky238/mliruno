use super::*;

/// `knotq`（寄存器、寄存器）
#[mlir::op(
    "x86.knotq_rr",
    asmfmt = "knotq $dst:k1, $src1:k2",
    mcfmt = "VEX.128.0F.W1 44 /r(dst, src1)"
)]
#[derive(PartialEq)]
pub struct KnotqRr {
    pub src1: ValueId,
    #[dtype]
    pub dst: Kreg,
}
