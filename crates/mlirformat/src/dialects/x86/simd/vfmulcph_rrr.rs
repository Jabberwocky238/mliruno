use super::*;

/// `vfmulcph`（寄存器、寄存器、寄存器）
#[mlir::op(
    "x86.vfmulcph_rrr",
    asmfmt = "vfmulcph $dst:xmm1 {k1}{z}, $src1:xmm2, $src2:xmm3 \
        | vfmulcph $dst:ymm1 {k1}{z}, $src1:ymm2, $src2:ymm3 \
        | vfmulcph $dst:zmm1 {k1}{z}, $src1:zmm2, $src2:zmm3 {er}",
    mcfmt = "EVEX.128.F3.MAP6.W0(src1) D6 /r(dst, src2) \
        | EVEX.256.F3.MAP6.W0(src1) D6 /r(dst, src2) \
        | EVEX.512.F3.MAP6.W0(src1) D6 /r(dst, src2)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct VfmulcphRrr {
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
