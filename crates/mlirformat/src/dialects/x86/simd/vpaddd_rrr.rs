use super::*;

/// `vpaddd`（寄存器、寄存器、寄存器）
#[mlir::op(
    "x86.vpaddd_rrr",
    asmfmt = "vpaddd $dst:xmm1, $src1:xmm2, $src2:xmm3 \
        | vpaddd $dst:ymm1, $src1:ymm2, $src2:ymm3 \
        | vpaddd $dst:xmm1 {k1}{z}, $src1:xmm2, $src2:xmm3 \
        | vpaddd $dst:ymm1 {k1}{z}, $src1:ymm2, $src2:ymm3 \
        | vpaddd $dst:zmm1 {k1}{z}, $src1:zmm2, $src2:zmm3",
    mcfmt = "VEX.128.66.0F.WIG(src1) FE /r(dst, src2) \
        | VEX.256.66.0F.WIG(src1) FE /r(dst, src2) \
        | EVEX.128.66.0F.W0(src1) FE /r(dst, src2) \
        | EVEX.256.66.0F.W0(src1) FE /r(dst, src2) \
        | EVEX.512.66.0F.W0(src1) FE /r(dst, src2)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct VpadddRrr {
    pub src1: ValueId,
    pub src2: ValueId,
    pub mask: Option<ValueId>,
    pub merge: Option<ValueId>,
    pub zero: bool,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Vreg,
}
