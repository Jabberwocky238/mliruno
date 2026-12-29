use super::*;

/// `vmovdqa`（寄存器、内存）
#[mlir::op(
    "x86.vmovdqa_rm",
    asmfmt = "vmovdqa $dst:xmm1, $addr:m128 \
        | vmovdqa $dst:ymm1, $addr:m256",
    mcfmt = "VEX.128.66.0F.WIG 6F /r(dst, addr) \
        | VEX.256.66.0F.WIG 6F /r(dst, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct VmovdqaRm {
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Vreg,
}
