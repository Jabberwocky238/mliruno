use super::*;

/// `vmovrsw`（寄存器、内存）
#[mlir::op(
    "x86.vmovrsw_rm",
    asmfmt = "vmovrsw $dst:xmm1 {k1}{z}, $addr:m128 \
        | vmovrsw $dst:ymm1 {k1}{z}, $addr:m256 \
        | vmovrsw $dst:zmm1 {k1}{z}, $addr:m512",
    mcfmt = "EVEX.128.F2.MAP5.W1 6F /r(dst, addr) \
        | EVEX.256.F2.MAP5.W1 6F /r(dst, addr) \
        | EVEX.512.F2.MAP5.W1 6F /r(dst, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct VmovrswRm {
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
