use super::*;

/// `vpsraw`（寄存器、寄存器、立即数）
#[mlir::op(
    "x86.vpsraw_rri",
    asmfmt = "vpsraw $dst:xmm1, $src1:xmm2, $imm:imm8 \
        | vpsraw $dst:ymm1, $src1:ymm2, $imm:imm8 \
        | vpsraw $dst:xmm1 {k1}{z}, $src1:xmm2, $imm:imm8 \
        | vpsraw $dst:ymm1 {k1}{z}, $src1:ymm2, $imm:imm8 \
        | vpsraw $dst:zmm1 {k1}{z}, $src1:zmm2, $imm:imm8",
    mcfmt = "VEX.128.66.0F.WIG(dst) 71 /4(src1) ib(imm) \
        | VEX.256.66.0F.WIG(dst) 71 /4(src1) ib(imm) \
        | EVEX.128.66.0F.W0(dst) 71 /4(src1) ib(imm) \
        | EVEX.256.66.0F.W0(dst) 71 /4(src1) ib(imm) \
        | EVEX.512.66.0F.W0(dst) 71 /4(src1) ib(imm)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct VpsrawRri {
    pub src1: ValueId,
    pub mask: Option<ValueId>,
    pub merge: Option<ValueId>,
    pub imm: i64,
    pub zero: bool,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Vreg,
}
