use super::*;

/// `vpmadd52huq`（寄存器、寄存器、寄存器）
#[mlir::op(
    "x86.vpmadd52huq_rrr",
    asmfmt = "{vex} vpmadd52huq $dst:xmm1, $src2:xmm2, $src3:xmm3 \
        | {vex} vpmadd52huq $dst:ymm1, $src2:ymm2, $src3:ymm3 \
        | vpmadd52huq $dst:xmm1 {k1}{z}, $src2:xmm2, $src3:xmm3 \
        | vpmadd52huq $dst:ymm1 {k1}{z}, $src2:ymm2, $src3:ymm3 \
        | vpmadd52huq $dst:zmm1 {k1}{z}, $src2:zmm2, $src3:zmm3",
    mcfmt = "VEX.128.66.0F38.W1(src2) B5 /r({dst, src1}, src3) \
        | VEX.256.66.0F38.W1(src2) B5 /r({dst, src1}, src3) \
        | EVEX.128.66.0F38.W1(src2) B5 /r({dst, src1}, src3) \
        | EVEX.256.66.0F38.W1(src2) B5 /r({dst, src1}, src3) \
        | EVEX.512.66.0F38.W1(src2) B5 /r({dst, src1}, src3)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct Vpmadd52huqRrr {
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
