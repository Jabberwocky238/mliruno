use super::*;

/// `vfnmsub231sd`（寄存器、寄存器、寄存器）
#[mlir::op(
    "x86.vfnmsub231sd_rrr",
    asmfmt = "vfnmsub231sd $dst:xmm1, $src2:xmm2, $src3:xmm3 \
        | vfnmsub231sd $dst:xmm1 {k1}{z}, $src2:xmm2, $src3:xmm3 {er}",
    mcfmt = "VEX.LIG.66.0F38.W1(src2) BF /r({dst, src1}, src3) \
        | EVEX.LIG.66.0F38.W1(src2) BF /r({dst, src1}, src3)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct Vfnmsub231sdRrr {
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
