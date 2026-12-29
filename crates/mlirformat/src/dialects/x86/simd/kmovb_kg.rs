use super::*;

/// `kmovb`（掩码寄存器、通用寄存器）
#[mlir::op(
    "x86.kmovb_kg",
    asmfmt = "kmovb $dst:k1, $src1:r32 \
        | kmovb $dst:k1, $src1:r32",
    mcfmt = "VEX.128.66.0F.W0 92 /r(dst, src1) \
        | EVEX.128.66.0F.W0 92 /r(dst, src1)"
)]
#[derive(PartialEq)]
pub struct KmovbKg {
    pub src1: ValueId,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Kreg,
}
