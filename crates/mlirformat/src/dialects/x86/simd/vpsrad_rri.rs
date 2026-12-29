use super::*;

/// `vpsrad`（寄存器、寄存器、立即数）
#[mlir::op(
    "x86.vpsrad_rri",
    asmfmt = "vpsrad $dst:xmm1, $src1:xmm2, $imm:imm8 \
        | vpsrad $dst:ymm1, $src1:ymm2, $imm:imm8 \
        | vpsrad $dst:xmm1 {k1}{z}, $src1:xmm2, $imm:imm8 \
        | vpsrad $dst:ymm1 {k1}{z}, $src1:ymm2, $imm:imm8 \
        | vpsrad $dst:zmm1 {k1}{z}, $src1:zmm2, $imm:imm8",
    mcfmt = "VEX.128.66.0F.WIG(dst) 72 /4(src1) ib(imm) \
        | VEX.256.66.0F.WIG(dst) 72 /4(src1) ib(imm) \
        | EVEX.128.66.0F.W0(dst) 72 /4(src1) ib(imm) \
        | EVEX.256.66.0F.W0(dst) 72 /4(src1) ib(imm) \
        | EVEX.512.66.0F.W0(dst) 72 /4(src1) ib(imm)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct VpsradRri {
    pub src1: ValueId,
    pub mask: Option<ValueId>,
    pub merge: Option<ValueId>,
    pub imm: i64,
    pub zero: bool,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Vreg,
}
