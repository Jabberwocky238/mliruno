use super::*;

/// `vfcmulcph`（寄存器、寄存器、寄存器）
#[mlir::op(
    "x86.vfcmulcph_rrr",
    asmfmt = "vfcmulcph $dst:xmm1 {k1}{z}, $src1:xmm2, $src2:xmm3 \
        | vfcmulcph $dst:ymm1 {k1}{z}, $src1:ymm2, $src2:ymm3 \
        | vfcmulcph $dst:zmm1 {k1}{z}, $src1:zmm2, $src2:zmm3 {er}",
    mcfmt = "EVEX.128.F2.MAP6.W0(src1) D6 /r(dst, src2) \
        | EVEX.256.F2.MAP6.W0(src1) D6 /r(dst, src2) \
        | EVEX.512.F2.MAP6.W0(src1) D6 /r(dst, src2)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct VfcmulcphRrr {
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
