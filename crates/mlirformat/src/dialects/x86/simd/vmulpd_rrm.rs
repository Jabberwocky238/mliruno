use super::*;

/// `vmulpd`（寄存器、寄存器、内存）
#[mlir::op(
    "x86.vmulpd_rrm",
    asmfmt = "vmulpd $dst:xmm1, $src1:xmm2, $addr:m128 \
        | vmulpd $dst:ymm1, $src1:ymm2, $addr:m256 \
        | vmulpd $dst:xmm1 {k1}{z}, $src1:xmm2, $addr:m128/m64bcst \
        | vmulpd $dst:ymm1 {k1}{z}, $src1:ymm2, $addr:m256/m64bcst \
        | vmulpd $dst:zmm1 {k1}{z}, $src1:zmm2, $addr:m512/m64bcst",
    mcfmt = "VEX.128.66.0F.WIG(src1) 59 /r(dst, addr) \
        | VEX.256.66.0F.WIG(src1) 59 /r(dst, addr) \
        | EVEX.128.66.0F.W1(src1) 59 /r(dst, addr) \
        | EVEX.256.66.0F.W1(src1) 59 /r(dst, addr) \
        | EVEX.512.66.0F.W1(src1) 59 /r(dst, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct VmulpdRrm {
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
