use super::*;

/// `vpermilps`（寄存器、寄存器、立即数）
#[mlir::op(
    "x86.vpermilps_rri",
    asmfmt = "vpermilps $dst:xmm1, $src1:xmm2, $imm:imm8 \
        | vpermilps $dst:ymm1, $src1:ymm2, $imm:imm8 \
        | vpermilps $dst:xmm1 {k1}{z}, $src1:xmm2, $imm:imm8 \
        | vpermilps $dst:ymm1 {k1}{z}, $src1:ymm2, $imm:imm8 \
        | vpermilps $dst:zmm1 {k1}{z}, $src1:zmm2, $imm:imm8",
    mcfmt = "VEX.128.66.0F3A.W0 04 /r(dst, src1) ib(imm) \
        | VEX.256.66.0F3A.W0 04 /r(dst, src1) ib(imm) \
        | EVEX.128.66.0F3A.W0 04 /r(dst, src1) ib(imm) \
        | EVEX.256.66.0F3A.W0 04 /r(dst, src1) ib(imm) \
        | EVEX.512.66.0F3A.W0 04 /r(dst, src1) ib(imm)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct VpermilpsRri {
    pub src1: ValueId,
    pub mask: Option<ValueId>,
    pub merge: Option<ValueId>,
    pub imm: i64,
    pub zero: bool,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Vreg,
}
