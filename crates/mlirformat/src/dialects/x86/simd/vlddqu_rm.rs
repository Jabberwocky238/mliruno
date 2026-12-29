use super::*;

/// `vlddqu`（寄存器、内存）
#[mlir::op(
    "x86.vlddqu_rm",
    asmfmt = "vlddqu $dst:xmm1, $addr:m128 \
        | vlddqu $dst:ymm1, $addr:m256",
    mcfmt = "VEX.128.F2.0F.WIG F0 /r(dst, addr) \
        | VEX.256.F2.0F.WIG F0 /r(dst, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct VlddquRm {
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Vreg,
}
