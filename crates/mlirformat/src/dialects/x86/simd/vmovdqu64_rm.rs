use super::*;

/// `vmovdqu64`（寄存器、内存）
#[mlir::op(
    "x86.vmovdqu64_rm",
    asmfmt = "vmovdqu64 $dst:xmm1 {k1}{z}, $addr:m128 \
        | vmovdqu64 $dst:ymm1 {k1}{z}, $addr:m256 \
        | vmovdqu64 $dst:zmm1 {k1}{z}, $addr:m512",
    mcfmt = "EVEX.128.F3.0F.W1 6F /r(dst, addr) \
        | EVEX.256.F3.0F.W1 6F /r(dst, addr) \
        | EVEX.512.F3.0F.W1 6F /r(dst, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct Vmovdqu64Rm {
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
