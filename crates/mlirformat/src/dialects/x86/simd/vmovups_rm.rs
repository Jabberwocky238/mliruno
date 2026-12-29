use super::*;

/// `vmovups`（寄存器、内存）
#[mlir::op(
    "x86.vmovups_rm",
    asmfmt = "vmovups $dst:xmm1, $addr:m128 \
        | vmovups $dst:ymm1, $addr:m256 \
        | vmovups $dst:xmm1 {k1}{z}, $addr:m128 \
        | vmovups $dst:ymm1 {k1}{z}, $addr:m256 \
        | vmovups $dst:zmm1 {k1}{z}, $addr:m512",
    mcfmt = "VEX.128.0F.WIG 10 /r(dst, addr) \
        | VEX.256.0F.WIG 10 /r(dst, addr) \
        | EVEX.128.0F.W0 10 /r(dst, addr) \
        | EVEX.256.0F.W0 10 /r(dst, addr) \
        | EVEX.512.0F.W0 10 /r(dst, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct VmovupsRm {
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
