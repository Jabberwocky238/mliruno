use super::*;

/// `kmovb`（掩码寄存器、掩码寄存器）
#[mlir::op(
    "x86.kmovb_kk",
    asmfmt = "kmovb $dst:k1, $src1:k2",
    mcfmt = "VEX.128.66.0F.W0 90 /r(dst, src1)"
)]
#[derive(PartialEq)]
pub struct KmovbKk {
    pub src1: ValueId,
    #[dtype]
    pub dst: Kreg,
}
