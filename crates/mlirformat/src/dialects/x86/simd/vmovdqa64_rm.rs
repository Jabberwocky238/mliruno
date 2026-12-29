use super::*;

/// `vmovdqa64`（寄存器、内存）
#[mlir::op(
    "x86.vmovdqa64_rm",
    asmfmt = "vmovdqa64 $dst:xmm1 {k1}{z}, $addr:m128 \
        | vmovdqa64 $dst:ymm1 {k1}{z}, $addr:m256 \
        | vmovdqa64 $dst:zmm1 {k1}{z}, $addr:m512",
    mcfmt = "EVEX.128.66.0F.W1 6F /r(dst, addr) \
        | EVEX.256.66.0F.W1 6F /r(dst, addr) \
        | EVEX.512.66.0F.W1 6F /r(dst, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct Vmovdqa64Rm {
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
