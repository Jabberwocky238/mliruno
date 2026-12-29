use super::*;

/// `kmovw`（掩码寄存器、掩码寄存器）
#[mlir::op(
    "x86.kmovw_kk",
    asmfmt = "kmovw $dst:k1, $src1:k2",
    mcfmt = "VEX.128.0F.W0 90 /r(dst, src1)"
)]
#[derive(PartialEq)]
pub struct KmovwKk {
    pub src1: ValueId,
    #[dtype]
    pub dst: Kreg,
}
