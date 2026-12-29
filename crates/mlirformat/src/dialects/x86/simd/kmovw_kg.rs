use super::*;

/// `kmovw`（掩码寄存器、通用寄存器）
#[mlir::op(
    "x86.kmovw_kg",
    asmfmt = "kmovw $dst:k1, $src1:r32 \
        | kmovw $dst:k1, $src1:r32",
    mcfmt = "VEX.128.0F.W0 92 /r(dst, src1) \
        | EVEX.128.0F.W0 92 /r(dst, src1)"
)]
#[derive(PartialEq)]
pub struct KmovwKg {
    pub src1: ValueId,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Kreg,
}
