use super::*;

/// `vpshld`（寄存器、寄存器、寄存器）
#[mlir::op(
    "x86.vpshld_rrr",
    asmfmt = "vpshld $dst:xmm1, $src1:xmm2, $src2:xmm3 \
        | vpshld $dst:xmm1, $src1:xmm2, $src2:xmm3",
    mcfmt = "XOP.128.09.W0(src2) 96 /r(dst, src1) \
        | XOP.128.09.W1(src1) 96 /r(dst, src2)"
)]
#[derive(PartialEq)]
pub struct VpshldRrr {
    pub src1: ValueId,
    pub src2: ValueId,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Vreg,
}
