use super::*;

/// `vp2intersectq`（寄存器、寄存器、内存）
#[mlir::op(
    "x86.vp2intersectq_rrm",
    asmfmt = "vp2intersectq $dst:k1, $src1:xmm2, $addr:m128/m64bcst \
        | vp2intersectq $dst:k1, $src1:ymm2, $addr:m256/m64bcst \
        | vp2intersectq $dst:k1, $src1:zmm2, $addr:m512/m64bcst",
    mcfmt = "EVEX.128.F2.0F38.W1(src1) 68 /r({dst, dst2}, addr) \
        | EVEX.256.F2.0F38.W1(src1) 68 /r({dst, dst2}, addr) \
        | EVEX.512.F2.0F38.W1(src1) 68 /r({dst, dst2}, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct Vp2intersectqRrm {
    pub src1: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    pub bcst: bool,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Kreg,
    #[dtype]
    pub dst2: Kreg,
}
