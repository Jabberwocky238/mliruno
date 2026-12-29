use super::*;

/// `vmovrsb`（寄存器、内存）
#[mlir::op(
    "x86.vmovrsb_rm",
    asmfmt = "vmovrsb $dst:xmm1 {k1}{z}, $addr:m128 \
        | vmovrsb $dst:ymm1 {k1}{z}, $addr:m256 \
        | vmovrsb $dst:zmm1 {k1}{z}, $addr:m512",
    mcfmt = "EVEX.128.F2.MAP5.W0 6F /r(dst, addr) \
        | EVEX.256.F2.MAP5.W0 6F /r(dst, addr) \
        | EVEX.512.F2.MAP5.W0 6F /r(dst, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct VmovrsbRm {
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
