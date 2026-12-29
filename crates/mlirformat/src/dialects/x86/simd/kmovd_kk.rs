use super::*;

/// `kmovd`（掩码寄存器、掩码寄存器）
#[mlir::op(
    "x86.kmovd_kk",
    asmfmt = "kmovd $dst:k1, $src1:k2",
    mcfmt = "VEX.128.66.0F.W1 90 /r(dst, src1)"
)]
#[derive(PartialEq)]
pub struct KmovdKk {
    pub src1: ValueId,
    #[dtype]
    pub dst: Kreg,
}
