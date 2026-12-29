use super::*;

/// `vpshaw`（寄存器、寄存器、寄存器）
#[mlir::op(
    "x86.vpshaw_rrr",
    asmfmt = "vpshaw $dst:xmm1, $src1:xmm2, $src2:xmm3 \
        | vpshaw $dst:xmm1, $src1:xmm2, $src2:xmm3",
    mcfmt = "XOP.128.09.W0(src2) 99 /r(dst, src1) \
        | XOP.128.09.W1(src1) 99 /r(dst, src2)"
)]
#[derive(PartialEq)]
pub struct VpshawRrr {
    pub src1: ValueId,
    pub src2: ValueId,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Vreg,
}
