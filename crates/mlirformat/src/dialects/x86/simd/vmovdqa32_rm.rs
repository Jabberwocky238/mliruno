use super::*;

/// `vmovdqa32`（寄存器、内存）
#[mlir::op(
    "x86.vmovdqa32_rm",
    asmfmt = "vmovdqa32 $dst:xmm1 {k1}{z}, $addr:m128 \
        | vmovdqa32 $dst:ymm1 {k1}{z}, $addr:m256 \
        | vmovdqa32 $dst:zmm1 {k1}{z}, $addr:m512",
    mcfmt = "EVEX.128.66.0F.W0 6F /r(dst, addr) \
        | EVEX.256.66.0F.W0 6F /r(dst, addr) \
        | EVEX.512.66.0F.W0 6F /r(dst, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct Vmovdqa32Rm {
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
