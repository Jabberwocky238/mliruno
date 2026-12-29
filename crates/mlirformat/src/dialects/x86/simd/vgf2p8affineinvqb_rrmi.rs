use super::*;

/// `vgf2p8affineinvqb`（寄存器、寄存器、内存、立即数）
#[mlir::op(
    "x86.vgf2p8affineinvqb_rrmi",
    asmfmt = "vgf2p8affineinvqb $dst:xmm1, $src1:xmm2, $addr:m128, $imm:imm8 \
        | vgf2p8affineinvqb $dst:ymm1, $src1:ymm2, $addr:m256, $imm:imm8 \
        | vgf2p8affineinvqb $dst:xmm1 {k1}{z}, $src1:xmm2, $addr:m128/m64bcst, $imm:imm8 \
        | vgf2p8affineinvqb $dst:ymm1 {k1}{z}, $src1:ymm2, $addr:m256/m64bcst, $imm:imm8 \
        | vgf2p8affineinvqb $dst:zmm1 {k1}{z}, $src1:zmm2, $addr:m512/m64bcst, $imm:imm8",
    mcfmt = "VEX.128.66.0F3A.W1(src1) CF /r(dst, addr) ib(imm) \
        | VEX.256.66.0F3A.W1(src1) CF /r(dst, addr) ib(imm) \
        | EVEX.128.66.0F3A.W1(src1) CF /r(dst, addr) ib(imm) \
        | EVEX.256.66.0F3A.W1(src1) CF /r(dst, addr) ib(imm) \
        | EVEX.512.66.0F3A.W1(src1) CF /r(dst, addr) ib(imm)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct Vgf2p8affineinvqbRrmi {
    pub src1: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub mask: Option<ValueId>,
    pub merge: Option<ValueId>,
    pub addr: Addr,
    pub bcst: bool,
    pub msize: u16,
    pub imm: i64,
    pub zero: bool,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Vreg,
}
