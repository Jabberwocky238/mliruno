use super::*;

/// `vpermps`（寄存器、寄存器、寄存器）
#[mlir::op(
    "x86.vpermps_rrr",
    asmfmt = "vpermps $dst:ymm1, $src1:ymm2, $src2:ymm3 \
        | vpermps $dst:ymm1 {k1}{z}, $src1:ymm2, $src2:ymm3 \
        | vpermps $dst:zmm1 {k1}{z}, $src1:zmm2, $src2:zmm3",
    mcfmt = "VEX.256.66.0F38.W0(src1) 16 /r(dst, src2) \
        | EVEX.256.66.0F38.W0(src1) 16 /r(dst, src2) \
        | EVEX.512.66.0F38.W0(src1) 16 /r(dst, src2)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct VpermpsRrr {
    pub src1: ValueId,
    pub src2: ValueId,
    pub mask: Option<ValueId>,
    pub merge: Option<ValueId>,
    pub zero: bool,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Vreg,
}
