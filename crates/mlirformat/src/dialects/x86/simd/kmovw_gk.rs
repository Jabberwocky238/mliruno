use super::*;

/// `kmovw`（通用寄存器、掩码寄存器）
#[mlir::op(
    "x86.kmovw_gk",
    asmfmt = "kmovw $dst:r32, $src1:k2 \
        | kmovw $dst:r32, $src1:k2",
    mcfmt = "VEX.128.0F.W0 93 /r(dst, src1) \
        | EVEX.128.0F.W0 93 /r(dst, src1)"
)]
#[derive(PartialEq)]
pub struct KmovwGk {
    pub src1: ValueId,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Gpr,
}
