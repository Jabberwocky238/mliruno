use super::*;

/// `blendvpd`（寄存器、内存、写死的操作数）
#[mlir::op(
    "x86.blendvpd_rmf",
    asmfmt = "blendvpd $dst:xmm1, $addr:m128, <xmm0>",
    mcfmt = "66 0F 38 15 /r({dst, src1}, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct BlendvpdRmf {
    pub src1: ValueId,
    pub xmm0: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    #[dtype]
    pub dst: Vreg,
}
