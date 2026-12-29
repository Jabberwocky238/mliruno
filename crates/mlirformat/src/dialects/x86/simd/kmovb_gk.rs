use super::*;

/// `kmovb`（通用寄存器、掩码寄存器）
#[mlir::op(
    "x86.kmovb_gk",
    asmfmt = "kmovb $dst:r32, $src1:k2 \
        | kmovb $dst:r32, $src1:k2",
    mcfmt = "VEX.128.66.0F.W0 93 /r(dst, src1) \
        | EVEX.128.66.0F.W0 93 /r(dst, src1)"
)]
#[derive(PartialEq)]
pub struct KmovbGk {
    pub src1: ValueId,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Gpr,
}
