use super::*;

/// `kmovd`（通用寄存器、掩码寄存器）
#[mlir::op(
    "x86.kmovd_gk",
    asmfmt = "kmovd $dst:r32, $src1:k2 \
        | kmovd $dst:r32, $src1:k2",
    mcfmt = "VEX.128.F2.0F.W0 93 /r(dst, src1) \
        | EVEX.128.F2.0F.W0 93 /r(dst, src1)"
)]
#[derive(PartialEq)]
pub struct KmovdGk {
    pub src1: ValueId,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Gpr,
}
