use super::*;

/// `vfixupimmpd`（寄存器、寄存器、内存、立即数）
#[mlir::op(
    "x86.vfixupimmpd_rrmi",
    asmfmt = "vfixupimmpd $dst:xmm1 {k1}{z}, $src2:xmm2, $addr:m128/m64bcst, $imm:imm8 \
        | vfixupimmpd $dst:ymm1 {k1}{z}, $src2:ymm2, $addr:m256/m64bcst, $imm:imm8 \
        | vfixupimmpd $dst:zmm1 {k1}{z}, $src2:zmm2, $addr:m512/m64bcst, $imm:imm8",
    mcfmt = "EVEX.128.66.0F3A.W1(src2) 54 /r({dst, src1}, addr) ib(imm) \
        | EVEX.256.66.0F3A.W1(src2) 54 /r({dst, src1}, addr) ib(imm) \
        | EVEX.512.66.0F3A.W1(src2) 54 /r({dst, src1}, addr) ib(imm)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct VfixupimmpdRrmi {
    pub src1: ValueId,
    pub src2: ValueId,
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
