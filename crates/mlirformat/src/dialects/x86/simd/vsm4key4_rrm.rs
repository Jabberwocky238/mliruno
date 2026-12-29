use super::*;

/// `vsm4key4`（寄存器、寄存器、内存）
#[mlir::op(
    "x86.vsm4key4_rrm",
    asmfmt = "vsm4key4 $dst:xmm1, $src1:xmm2, $addr:m128 \
        | vsm4key4 $dst:ymm1, $src1:ymm2, $addr:m256 \
        | vsm4key4 $dst:xmm1, $src1:xmm2, $addr:m128 \
        | vsm4key4 $dst:ymm1, $src1:ymm2, $addr:m256 \
        | vsm4key4 $dst:zmm1, $src1:zmm2, $addr:m512",
    mcfmt = "VEX.128.F3.0F38.W0(src1) DA /r(dst, addr) \
        | VEX.256.F3.0F38.W0(src1) DA /r(dst, addr) \
        | EVEX.128.F3.0F38.W0(src1) DA /r(dst, addr) \
        | EVEX.256.F3.0F38.W0(src1) DA /r(dst, addr) \
        | EVEX.512.F3.0F38.W0(src1) DA /r(dst, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct Vsm4key4Rrm {
    pub src1: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Vreg,
}
