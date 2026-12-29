use super::*;

/// `gf2p8mulb`（寄存器、内存）
#[mlir::op(
    "x86.gf2p8mulb_rm",
    asmfmt = "gf2p8mulb $dst:xmm1, $addr:m128",
    mcfmt = "66 0F 38 CF /r({dst, src1}, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct Gf2p8mulbRm {
    pub src1: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    #[dtype]
    pub dst: Vreg,
}
