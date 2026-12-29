use super::*;

/// `kmovq`（通用寄存器、掩码寄存器）
#[mlir::op(
    "x86.kmovq_gk",
    asmfmt = "kmovq $dst:r64, $src1:k2 \
        | kmovq $dst:r64, $src1:k2",
    mcfmt = "VEX.128.F2.0F.W1 93 /r(dst, src1) \
        | EVEX.128.F2.0F.W1 93 /r(dst, src1)"
)]
#[derive(PartialEq)]
pub struct KmovqGk {
    pub src1: ValueId,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Gpr,
}
