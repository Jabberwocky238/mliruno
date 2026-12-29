use super::*;

/// `vfixupimmps`（寄存器、寄存器、寄存器、立即数）
#[mlir::op(
    "x86.vfixupimmps_rrri",
    asmfmt = "vfixupimmps $dst:xmm1 {k1}{z}, $src2:xmm2, $src3:xmm3, $imm:imm8 \
        | vfixupimmps $dst:ymm1 {k1}{z}, $src2:ymm2, $src3:ymm3, $imm:imm8 \
        | vfixupimmps $dst:zmm1 {k1}{z}, $src2:zmm2, $src3:zmm3, $imm:imm8 {sae}",
    mcfmt = "EVEX.128.66.0F3A.W0(src2) 54 /r({dst, src1}, src3) ib(imm) \
        | EVEX.256.66.0F3A.W0(src2) 54 /r({dst, src1}, src3) ib(imm) \
        | EVEX.512.66.0F3A.W0(src2) 54 /r({dst, src1}, src3) ib(imm)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct VfixupimmpsRrri {
    pub src1: ValueId,
    pub src2: ValueId,
    pub src3: ValueId,
    pub mask: Option<ValueId>,
    pub merge: Option<ValueId>,
    pub imm: i64,
    pub zero: bool,
    pub rc: Rc,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Vreg,
}
