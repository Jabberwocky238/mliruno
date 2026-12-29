use super::*;

/// `vdpbf16ps`（寄存器、寄存器、寄存器）
#[mlir::op(
    "x86.vdpbf16ps_rrr",
    asmfmt = "vdpbf16ps $dst:xmm1 {k1}{z}, $src2:xmm2, $src3:xmm3 \
        | vdpbf16ps $dst:ymm1 {k1}{z}, $src2:ymm2, $src3:ymm3 \
        | vdpbf16ps $dst:zmm1 {k1}{z}, $src2:zmm2, $src3:zmm3",
    mcfmt = "EVEX.128.F3.0F38.W0(src2) 52 /r({dst, src1}, src3) \
        | EVEX.256.F3.0F38.W0(src2) 52 /r({dst, src1}, src3) \
        | EVEX.512.F3.0F38.W0(src2) 52 /r({dst, src1}, src3)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct Vdpbf16psRrr {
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
