use super::*;

/// `vaesdeclast`（寄存器、寄存器、寄存器）
#[mlir::op(
    "x86.vaesdeclast_rrr",
    asmfmt = "vaesdeclast $dst:xmm1, $src1:xmm2, $src2:xmm3 \
        | vaesdeclast $dst:ymm1, $src1:ymm2, $src2:ymm3 \
        | vaesdeclast $dst:xmm1, $src1:xmm2, $src2:xmm3 \
        | vaesdeclast $dst:ymm1, $src1:ymm2, $src2:ymm3 \
        | vaesdeclast $dst:zmm1, $src1:zmm2, $src2:zmm3",
    mcfmt = "VEX.128.66.0F38.WIG(src1) DF /r(dst, src2) \
        | VEX.256.66.0F38.WIG(src1) DF /r(dst, src2) \
        | EVEX.128.66.0F38.W0(src1) DF /r(dst, src2) \
        | EVEX.256.66.0F38.W0(src1) DF /r(dst, src2) \
        | EVEX.512.66.0F38.W0(src1) DF /r(dst, src2)"
)]
#[derive(PartialEq)]
pub struct VaesdeclastRrr {
    pub src1: ValueId,
    pub src2: ValueId,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Vreg,
}
