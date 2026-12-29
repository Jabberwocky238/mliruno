use super::*;

/// `vpshrdvw`（寄存器、寄存器、寄存器）
#[mlir::op(
    "x86.vpshrdvw_rrr",
    asmfmt = "vpshrdvw $dst:xmm1 {k1}{z}, $src2:xmm2, $src3:xmm3 \
        | vpshrdvw $dst:ymm1 {k1}{z}, $src2:ymm2, $src3:ymm3 \
        | vpshrdvw $dst:zmm1 {k1}{z}, $src2:zmm2, $src3:zmm3",
    mcfmt = "EVEX.128.66.0F38.W1(src2) 72 /r({dst, src1}, src3) \
        | EVEX.256.66.0F38.W1(src2) 72 /r({dst, src1}, src3) \
        | EVEX.512.66.0F38.W1(src2) 72 /r({dst, src1}, src3)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct VpshrdvwRrr {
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
