use super::*;

/// `vmovupd`（寄存器、内存）
#[mlir::op(
    "x86.vmovupd_rm",
    asmfmt = "vmovupd $dst:xmm1, $addr:m128 \
        | vmovupd $dst:ymm1, $addr:m256 \
        | vmovupd $dst:xmm1 {k1}{z}, $addr:m128 \
        | vmovupd $dst:ymm1 {k1}{z}, $addr:m256 \
        | vmovupd $dst:zmm1 {k1}{z}, $addr:m512",
    mcfmt = "VEX.128.66.0F.WIG 10 /r(dst, addr) \
        | VEX.256.66.0F.WIG 10 /r(dst, addr) \
        | EVEX.128.66.0F.W1 10 /r(dst, addr) \
        | EVEX.256.66.0F.W1 10 /r(dst, addr) \
        | EVEX.512.66.0F.W1 10 /r(dst, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct VmovupdRm {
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
