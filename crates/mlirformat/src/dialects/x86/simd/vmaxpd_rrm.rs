use super::*;

/// `vmaxpd`（寄存器、寄存器、内存）
#[mlir::op(
    "x86.vmaxpd_rrm",
    asmfmt = "vmaxpd $dst:xmm1, $src1:xmm2, $addr:m128 \
        | vmaxpd $dst:ymm1, $src1:ymm2, $addr:m256 \
        | vmaxpd $dst:xmm1 {k1}{z}, $src1:xmm2, $addr:m128/m64bcst \
        | vmaxpd $dst:ymm1 {k1}{z}, $src1:ymm2, $addr:m256/m64bcst \
        | vmaxpd $dst:zmm1 {k1}{z}, $src1:zmm2, $addr:m512/m64bcst",
    mcfmt = "VEX.128.66.0F.WIG(src1) 5F /r(dst, addr) \
        | VEX.256.66.0F.WIG(src1) 5F /r(dst, addr) \
        | EVEX.128.66.0F.W1(src1) 5F /r(dst, addr) \
        | EVEX.256.66.0F.W1(src1) 5F /r(dst, addr) \
        | EVEX.512.66.0F.W1(src1) 5F /r(dst, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct VmaxpdRrm {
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
