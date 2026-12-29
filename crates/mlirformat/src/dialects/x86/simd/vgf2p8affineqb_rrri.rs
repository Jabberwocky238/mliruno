use super::*;

/// `vgf2p8affineqb`（寄存器、寄存器、寄存器、立即数）
#[mlir::op(
    "x86.vgf2p8affineqb_rrri",
    asmfmt = "vgf2p8affineqb $dst:xmm1, $src1:xmm2, $src2:xmm3, $imm:imm8 \
        | vgf2p8affineqb $dst:ymm1, $src1:ymm2, $src2:ymm3, $imm:imm8 \
        | vgf2p8affineqb $dst:xmm1 {k1}{z}, $src1:xmm2, $src2:xmm3, $imm:imm8 \
        | vgf2p8affineqb $dst:ymm1 {k1}{z}, $src1:ymm2, $src2:ymm3, $imm:imm8 \
        | vgf2p8affineqb $dst:zmm1 {k1}{z}, $src1:zmm2, $src2:zmm3, $imm:imm8",
    mcfmt = "VEX.128.66.0F3A.W1(src1) CE /r(dst, src2) ib(imm) \
        | VEX.256.66.0F3A.W1(src1) CE /r(dst, src2) ib(imm) \
        | EVEX.128.66.0F3A.W1(src1) CE /r(dst, src2) ib(imm) \
        | EVEX.256.66.0F3A.W1(src1) CE /r(dst, src2) ib(imm) \
        | EVEX.512.66.0F3A.W1(src1) CE /r(dst, src2) ib(imm)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct Vgf2p8affineqbRrri {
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
