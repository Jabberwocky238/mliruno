use super::*;

/// `vpdpwssd`（寄存器、寄存器、寄存器）
#[mlir::op(
    "x86.vpdpwssd_rrr",
    asmfmt = "{vex} vpdpwssd $dst:xmm1, $src2:xmm2, $src3:xmm3 \
        | {vex} vpdpwssd $dst:ymm1, $src2:ymm2, $src3:ymm3 \
        | vpdpwssd $dst:xmm1 {k1}{z}, $src2:xmm2, $src3:xmm3 \
        | vpdpwssd $dst:ymm1 {k1}{z}, $src2:ymm2, $src3:ymm3 \
        | vpdpwssd $dst:zmm1 {k1}{z}, $src2:zmm2, $src3:zmm3",
    mcfmt = "VEX.128.66.0F38.W0(src2) 52 /r({dst, src1}, src3) \
        | VEX.256.66.0F38.W0(src2) 52 /r({dst, src1}, src3) \
        | EVEX.128.66.0F38.W0(src2) 52 /r({dst, src1}, src3) \
        | EVEX.256.66.0F38.W0(src2) 52 /r({dst, src1}, src3) \
        | EVEX.512.66.0F38.W0(src2) 52 /r({dst, src1}, src3)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct VpdpwssdRrr {
    pub src1: ValueId,
    pub src2: ValueId,
    pub src3: ValueId,
    pub mask: Option<ValueId>,
    pub merge: Option<ValueId>,
    pub zero: bool,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Vreg,
}
