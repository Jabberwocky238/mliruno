use super::*;

/// `vmovapd`（寄存器、内存）
#[mlir::op(
    "x86.vmovapd_rm",
    asmfmt = "vmovapd $dst:xmm1, $addr:m128 \
        | vmovapd $dst:ymm1, $addr:m256 \
        | vmovapd $dst:xmm1 {k1}{z}, $addr:m128 \
        | vmovapd $dst:ymm1 {k1}{z}, $addr:m256 \
        | vmovapd $dst:zmm1 {k1}{z}, $addr:m512",
    mcfmt = "VEX.128.66.0F.WIG 28 /r(dst, addr) \
        | VEX.256.66.0F.WIG 28 /r(dst, addr) \
        | EVEX.128.66.0F.W1 28 /r(dst, addr) \
        | EVEX.256.66.0F.W1 28 /r(dst, addr) \
        | EVEX.512.66.0F.W1 28 /r(dst, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct VmovapdRm {
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub mask: Option<ValueId>,
    pub merge: Option<ValueId>,
    pub addr: Addr,
    pub zero: bool,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Vreg,
}
