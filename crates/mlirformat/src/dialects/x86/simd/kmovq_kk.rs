use super::*;

/// `kmovq`（掩码寄存器、掩码寄存器）
#[mlir::op(
    "x86.kmovq_kk",
    asmfmt = "kmovq $dst:k1, $src1:k2",
    mcfmt = "VEX.128.0F.W1 90 /r(dst, src1)"
)]
#[derive(PartialEq)]
pub struct KmovqKk {
    pub src1: ValueId,
    #[dtype]
    pub dst: Kreg,
}
