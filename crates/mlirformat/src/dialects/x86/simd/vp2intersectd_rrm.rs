use super::*;

/// `vp2intersectd`（寄存器、寄存器、内存）
#[mlir::op(
    "x86.vp2intersectd_rrm",
    asmfmt = "vp2intersectd $dst:k1, $src1:xmm2, $addr:m128/m32bcst \
        | vp2intersectd $dst:k1, $src1:ymm2, $addr:m256/m32bcst \
        | vp2intersectd $dst:k1, $src1:zmm2, $addr:m512/m32bcst",
    mcfmt = "EVEX.128.F2.0F38.W0(src1) 68 /r({dst, dst2}, addr) \
        | EVEX.256.F2.0F38.W0(src1) 68 /r({dst, dst2}, addr) \
        | EVEX.512.F2.0F38.W0(src1) 68 /r({dst, dst2}, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct Vp2intersectdRrm {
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
