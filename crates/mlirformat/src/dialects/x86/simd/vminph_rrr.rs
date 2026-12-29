use super::*;

/// `vminph`（寄存器、寄存器、寄存器）
#[mlir::op(
    "x86.vminph_rrr",
    asmfmt = "vminph $dst:xmm1 {k1}{z}, $src1:xmm2, $src2:xmm3 \
        | vminph $dst:ymm1 {k1}{z}, $src1:ymm2, $src2:ymm3 \
        | vminph $dst:zmm1 {k1}{z}, $src1:zmm2, $src2:zmm3 {sae}",
    mcfmt = "EVEX.128.MAP5.W0(src1) 5D /r(dst, src2) \
        | EVEX.256.MAP5.W0(src1) 5D /r(dst, src2) \
        | EVEX.512.MAP5.W0(src1) 5D /r(dst, src2)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct VminphRrr {
    pub src1: ValueId,
    pub src2: ValueId,
    pub mask: Option<ValueId>,
    pub merge: Option<ValueId>,
    pub zero: bool,
    pub rc: Rc,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Vreg,
}
