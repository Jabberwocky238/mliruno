use super::*;

/// `vprotb`（寄存器、寄存器、寄存器）
#[mlir::op(
    "x86.vprotb_rrr",
    asmfmt = "vprotb $dst:xmm1, $src1:xmm2, $src2:xmm3 \
        | vprotb $dst:xmm1, $src1:xmm2, $src2:xmm3",
    mcfmt = "XOP.128.09.W0(src2) 90 /r(dst, src1) \
        | XOP.128.09.W1(src1) 90 /r(dst, src2)"
)]
#[derive(PartialEq)]
pub struct VprotbRrr {
    pub src1: ValueId,
    pub src2: ValueId,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Vreg,
}
