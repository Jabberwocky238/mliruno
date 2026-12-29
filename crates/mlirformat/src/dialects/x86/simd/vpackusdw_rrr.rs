use super::*;

/// `vpackusdw`（寄存器、寄存器、寄存器）
#[mlir::op(
    "x86.vpackusdw_rrr",
    asmfmt = "vpackusdw $dst:xmm1, $src1:xmm2, $src2:xmm3 \
        | vpackusdw $dst:ymm1, $src1:ymm2, $src2:ymm3 \
        | vpackusdw $dst:xmm1 {k1}{z}, $src1:xmm2, $src2:xmm3 \
        | vpackusdw $dst:ymm1 {k1}{z}, $src1:ymm2, $src2:ymm3 \
        | vpackusdw $dst:zmm1 {k1}{z}, $src1:zmm2, $src2:zmm3",
    mcfmt = "VEX.128.66.0F38.WIG(src1) 2B /r(dst, src2) \
        | VEX.256.66.0F38.WIG(src1) 2B /r(dst, src2) \
        | EVEX.128.66.0F38.W0(src1) 2B /r(dst, src2) \
        | EVEX.256.66.0F38.W0(src1) 2B /r(dst, src2) \
        | EVEX.512.66.0F38.W0(src1) 2B /r(dst, src2)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct VpackusdwRrr {
    pub src1: ValueId,
    pub src2: ValueId,
    pub mask: Option<ValueId>,
    pub merge: Option<ValueId>,
    pub zero: bool,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Vreg,
}
