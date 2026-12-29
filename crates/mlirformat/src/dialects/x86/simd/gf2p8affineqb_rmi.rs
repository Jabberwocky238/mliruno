use super::*;

/// `gf2p8affineqb`（寄存器、内存、立即数）
#[mlir::op(
    "x86.gf2p8affineqb_rmi",
    asmfmt = "gf2p8affineqb $dst:xmm1, $addr:m128, $imm:imm8",
    mcfmt = "66 0F 3A CE /r({dst, src1}, addr) ib(imm)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct Gf2p8affineqbRmi {
    pub src1: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    pub imm: i64,
    #[dtype]
    pub dst: Vreg,
}
