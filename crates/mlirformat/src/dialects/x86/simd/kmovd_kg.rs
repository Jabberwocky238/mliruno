use super::*;

/// `kmovd`（掩码寄存器、通用寄存器）
#[mlir::op(
    "x86.kmovd_kg",
    asmfmt = "kmovd $dst:k1, $src1:r32 \
        | kmovd $dst:k1, $src1:r32",
    mcfmt = "VEX.128.F2.0F.W0 92 /r(dst, src1) \
        | EVEX.128.F2.0F.W0 92 /r(dst, src1)"
)]
#[derive(PartialEq)]
pub struct KmovdKg {
    pub src1: ValueId,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Kreg,
}
