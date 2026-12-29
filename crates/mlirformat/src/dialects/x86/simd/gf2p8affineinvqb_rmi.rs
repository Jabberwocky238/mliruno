use super::*;

/// `gf2p8affineinvqb`（寄存器、内存、立即数）
#[mlir::op(
    "x86.gf2p8affineinvqb_rmi",
    asmfmt = "gf2p8affineinvqb $dst:xmm1, $addr:m128, $imm:imm8",
    mcfmt = "66 0F 3A CF /r({dst, src1}, addr) ib(imm)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct Gf2p8affineinvqbRmi {
    pub src1: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    pub imm: i64,
    #[dtype]
    pub dst: Vreg,
}
