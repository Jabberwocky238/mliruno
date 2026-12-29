use super::*;

/// `vfmsub213ph`（寄存器、寄存器、寄存器）
#[mlir::op(
    "x86.vfmsub213ph_rrr",
    asmfmt = "vfmsub213ph $dst:xmm1 {k1}{z}, $src2:xmm2, $src3:xmm3 \
        | vfmsub213ph $dst:ymm1 {k1}{z}, $src2:ymm2, $src3:ymm3 \
        | vfmsub213ph $dst:zmm1 {k1}{z}, $src2:zmm2, $src3:zmm3 {er}",
    mcfmt = "EVEX.128.66.MAP6.W0(src2) AA /r({dst, src1}, src3) \
        | EVEX.256.66.MAP6.W0(src2) AA /r({dst, src1}, src3) \
        | EVEX.512.66.MAP6.W0(src2) AA /r({dst, src1}, src3)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct Vfmsub213phRrr {
    pub src1: ValueId,
    pub src2: ValueId,
    pub src3: ValueId,
    pub mask: Option<ValueId>,
    pub merge: Option<ValueId>,
    pub zero: bool,
    pub rc: Rc,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Vreg,
}
