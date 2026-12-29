use super::*;

/// `vandnps`（寄存器、寄存器、内存）
#[mlir::op(
    "x86.vandnps_rrm",
    asmfmt = "vandnps $dst:xmm1, $src1:xmm2, $addr:m128 \
        | vandnps $dst:ymm1, $src1:ymm2, $addr:m256 \
        | vandnps $dst:xmm1 {k1}{z}, $src1:xmm2, $addr:m128/m32bcst \
        | vandnps $dst:ymm1 {k1}{z}, $src1:ymm2, $addr:m256/m32bcst \
        | vandnps $dst:zmm1 {k1}{z}, $src1:zmm2, $addr:m512/m32bcst",
    mcfmt = "VEX.128.0F.WIG(src1) 55 /r(dst, addr) \
        | VEX.256.0F.WIG(src1) 55 /r(dst, addr) \
        | EVEX.128.0F.W0(src1) 55 /r(dst, addr) \
        | EVEX.256.0F.W0(src1) 55 /r(dst, addr) \
        | EVEX.512.0F.W0(src1) 55 /r(dst, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct VandnpsRrm {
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
