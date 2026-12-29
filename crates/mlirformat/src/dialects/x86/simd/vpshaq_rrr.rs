use super::*;

/// `vpshaq`（寄存器、寄存器、寄存器）
#[mlir::op(
    "x86.vpshaq_rrr",
    asmfmt = "vpshaq $dst:xmm1, $src1:xmm2, $src2:xmm3 \
        | vpshaq $dst:xmm1, $src1:xmm2, $src2:xmm3",
    mcfmt = "XOP.128.09.W0(src2) 9B /r(dst, src1) \
        | XOP.128.09.W1(src1) 9B /r(dst, src2)"
)]
#[derive(PartialEq)]
pub struct VpshaqRrr {
    pub src1: ValueId,
    pub src2: ValueId,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Vreg,
}
