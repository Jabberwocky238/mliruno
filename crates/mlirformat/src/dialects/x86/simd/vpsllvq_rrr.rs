use super::*;

/// `vpsllvq`（寄存器、寄存器、寄存器）
#[mlir::op(
    "x86.vpsllvq_rrr",
    asmfmt = "vpsllvq $dst:xmm1, $src1:xmm2, $src2:xmm3 \
        | vpsllvq $dst:ymm1, $src1:ymm2, $src2:ymm3 \
        | vpsllvq $dst:xmm1 {k1}{z}, $src1:xmm2, $src2:xmm3 \
        | vpsllvq $dst:ymm1 {k1}{z}, $src1:ymm2, $src2:ymm3 \
        | vpsllvq $dst:zmm1 {k1}{z}, $src1:zmm2, $src2:zmm3",
    mcfmt = "VEX.128.66.0F38.W1(src1) 47 /r(dst, src2) \
        | VEX.256.66.0F38.W1(src1) 47 /r(dst, src2) \
        | EVEX.128.66.0F38.W1(src1) 47 /r(dst, src2) \
        | EVEX.256.66.0F38.W1(src1) 47 /r(dst, src2) \
        | EVEX.512.66.0F38.W1(src1) 47 /r(dst, src2)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct VpsllvqRrr {
    pub src1: ValueId,
    pub src2: ValueId,
    pub mask: Option<ValueId>,
    pub merge: Option<ValueId>,
    pub zero: bool,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Vreg,
}
