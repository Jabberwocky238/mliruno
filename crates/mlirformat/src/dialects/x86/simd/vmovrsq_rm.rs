use super::*;

/// `vmovrsq`（寄存器、内存）
#[mlir::op(
    "x86.vmovrsq_rm",
    asmfmt = "vmovrsq $dst:xmm1 {k1}{z}, $addr:m128 \
        | vmovrsq $dst:ymm1 {k1}{z}, $addr:m256 \
        | vmovrsq $dst:zmm1 {k1}{z}, $addr:m512",
    mcfmt = "EVEX.128.F3.MAP5.W1 6F /r(dst, addr) \
        | EVEX.256.F3.MAP5.W1 6F /r(dst, addr) \
        | EVEX.512.F3.MAP5.W1 6F /r(dst, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct VmovrsqRm {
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
