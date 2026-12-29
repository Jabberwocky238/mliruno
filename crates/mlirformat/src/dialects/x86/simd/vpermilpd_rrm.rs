use super::*;

/// `vpermilpd`（寄存器、寄存器、内存）
#[mlir::op(
    "x86.vpermilpd_rrm",
    asmfmt = "vpermilpd $dst:xmm1, $src1:xmm2, $addr:m128 \
        | vpermilpd $dst:ymm1, $src1:ymm2, $addr:m256 \
        | vpermilpd $dst:xmm1 {k1}{z}, $src1:xmm2, $addr:m128/m64bcst \
        | vpermilpd $dst:ymm1 {k1}{z}, $src1:ymm2, $addr:m256/m64bcst \
        | vpermilpd $dst:zmm1 {k1}{z}, $src1:zmm2, $addr:m512/m64bcst",
    mcfmt = "VEX.128.66.0F38.W0(src1) 0D /r(dst, addr) \
        | VEX.256.66.0F38.W0(src1) 0D /r(dst, addr) \
        | EVEX.128.66.0F38.W1(src1) 0D /r(dst, addr) \
        | EVEX.256.66.0F38.W1(src1) 0D /r(dst, addr) \
        | EVEX.512.66.0F38.W1(src1) 0D /r(dst, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct VpermilpdRrm {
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
