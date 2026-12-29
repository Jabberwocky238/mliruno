use super::*;

/// `vprotd`（寄存器、寄存器、寄存器）
#[mlir::op(
    "x86.vprotd_rrr",
    asmfmt = "vprotd $dst:xmm1, $src1:xmm2, $src2:xmm3 \
        | vprotd $dst:xmm1, $src1:xmm2, $src2:xmm3",
    mcfmt = "XOP.128.09.W0(src2) 92 /r(dst, src1) \
        | XOP.128.09.W1(src1) 92 /r(dst, src2)"
)]
#[derive(PartialEq)]
pub struct VprotdRrr {
    pub src1: ValueId,
    pub src2: ValueId,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Vreg,
}
