use super::*;

/// `vfixupimmps`（寄存器、寄存器、内存、立即数）
#[mlir::op(
    "x86.vfixupimmps_rrmi",
    asmfmt = "vfixupimmps $dst:xmm1 {k1}{z}, $src2:xmm2, $addr:m128/m32bcst, $imm:imm8 \
        | vfixupimmps $dst:ymm1 {k1}{z}, $src2:ymm2, $addr:m256/m32bcst, $imm:imm8 \
        | vfixupimmps $dst:zmm1 {k1}{z}, $src2:zmm2, $addr:m512/m32bcst, $imm:imm8",
    mcfmt = "EVEX.128.66.0F3A.W0(src2) 54 /r({dst, src1}, addr) ib(imm) \
        | EVEX.256.66.0F3A.W0(src2) 54 /r({dst, src1}, addr) ib(imm) \
        | EVEX.512.66.0F3A.W0(src2) 54 /r({dst, src1}, addr) ib(imm)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct VfixupimmpsRrmi {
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
