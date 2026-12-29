use super::*;

/// `vminmaxph`（寄存器、寄存器、内存、立即数）
#[mlir::op(
    "x86.vminmaxph_rrmi",
    asmfmt = "vminmaxph $dst:xmm1 {k1}{z}, $src1:xmm2, $addr:m128/m16bcst, $imm:imm8 \
        | vminmaxph $dst:ymm1 {k1}{z}, $src1:ymm2, $addr:m256/m16bcst, $imm:imm8 \
        | vminmaxph $dst:zmm1 {k1}{z}, $src1:zmm2, $addr:m512/m16bcst, $imm:imm8",
    mcfmt = "EVEX.128.0F3A.W0(src1) 52 /r(dst, addr) ib(imm) \
        | EVEX.256.0F3A.W0(src1) 52 /r(dst, addr) ib(imm) \
        | EVEX.512.0F3A.W0(src1) 52 /r(dst, addr) ib(imm)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct VminmaxphRrmi {
    pub src1: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub mask: Option<ValueId>,
    pub merge: Option<ValueId>,
    pub addr: Addr,
    pub bcst: bool,
    pub imm: i64,
    pub zero: bool,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Vreg,
}
