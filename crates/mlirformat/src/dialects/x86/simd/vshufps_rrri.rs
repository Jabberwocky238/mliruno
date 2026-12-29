use super::*;

/// `vshufps`（寄存器、寄存器、寄存器、立即数）
#[mlir::op(
    "x86.vshufps_rrri",
    asmfmt = "vshufps $dst:xmm1, $src1:xmm2, $src2:xmm3, $imm:imm8 \
        | vshufps $dst:ymm1, $src1:ymm2, $src2:ymm3, $imm:imm8 \
        | vshufps $dst:xmm1 {k1}{z}, $src1:xmm2, $src2:xmm3, $imm:imm8 \
        | vshufps $dst:ymm1 {k1}{z}, $src1:ymm2, $src2:ymm3, $imm:imm8 \
        | vshufps $dst:zmm1 {k1}{z}, $src1:zmm2, $src2:zmm3, $imm:imm8",
    mcfmt = "VEX.128.0F.WIG(src1) C6 /r(dst, src2) ib(imm) \
        | VEX.256.0F.WIG(src1) C6 /r(dst, src2) ib(imm) \
        | EVEX.128.0F.W0(src1) C6 /r(dst, src2) ib(imm) \
        | EVEX.256.0F.W0(src1) C6 /r(dst, src2) ib(imm) \
        | EVEX.512.0F.W0(src1) C6 /r(dst, src2) ib(imm)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct VshufpsRrri {
    pub src1: ValueId,
    pub src2: ValueId,
    pub mask: Option<ValueId>,
    pub merge: Option<ValueId>,
    pub imm: i64,
    pub zero: bool,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Vreg,
}
