use super::*;

/// `vunpckhps`（寄存器、寄存器、内存）
#[mlir::op(
    "x86.vunpckhps_rrm",
    asmfmt = "vunpckhps $dst:xmm1, $src1:xmm2, $addr:m128 \
        | vunpckhps $dst:ymm1, $src1:ymm2, $addr:m256 \
        | vunpckhps $dst:xmm1 {k1}{z}, $src1:xmm2, $addr:m128/m32bcst \
        | vunpckhps $dst:ymm1 {k1}{z}, $src1:ymm2, $addr:m256/m32bcst \
        | vunpckhps $dst:zmm1 {k1}{z}, $src1:zmm2, $addr:m512/m32bcst",
    mcfmt = "VEX.128.0F.WIG(src1) 15 /r(dst, addr) \
        | VEX.256.0F.WIG(src1) 15 /r(dst, addr) \
        | EVEX.128.0F.W0(src1) 15 /r(dst, addr) \
        | EVEX.256.0F.W0(src1) 15 /r(dst, addr) \
        | EVEX.512.0F.W0(src1) 15 /r(dst, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct VunpckhpsRrm {
    pub src1: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub mask: Option<ValueId>,
    pub merge: Option<ValueId>,
    pub addr: Addr,
    pub bcst: bool,
    pub msize: u16,
    pub zero: bool,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Vreg,
}
