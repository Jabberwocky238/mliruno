use super::*;

/// `vmovntdqa`（寄存器、内存）
#[mlir::op(
    "x86.vmovntdqa_rm",
    asmfmt = "vmovntdqa $dst:xmm1, $addr:m128 \
        | vmovntdqa $dst:ymm1, $addr:m256 \
        | vmovntdqa $dst:xmm1, $addr:m128 \
        | vmovntdqa $dst:ymm1, $addr:m256 \
        | vmovntdqa $dst:zmm1, $addr:m512",
    mcfmt = "VEX.128.66.0F38.WIG 2A /r(dst, addr) \
        | VEX.256.66.0F38.WIG 2A /r(dst, addr) \
        | EVEX.128.66.0F38.W0 2A /r(dst, addr) \
        | EVEX.256.66.0F38.W0 2A /r(dst, addr) \
        | EVEX.512.66.0F38.W0 2A /r(dst, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct VmovntdqaRm {
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Vreg,
}
