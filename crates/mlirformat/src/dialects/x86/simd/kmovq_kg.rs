use super::*;

/// `kmovq`（掩码寄存器、通用寄存器）
#[mlir::op(
    "x86.kmovq_kg",
    asmfmt = "kmovq $dst:k1, $src1:r64 \
        | kmovq $dst:k1, $src1:r64",
    mcfmt = "VEX.128.F2.0F.W1 92 /r(dst, src1) \
        | EVEX.128.F2.0F.W1 92 /r(dst, src1)"
)]
#[derive(PartialEq)]
pub struct KmovqKg {
    pub src1: ValueId,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Kreg,
}
