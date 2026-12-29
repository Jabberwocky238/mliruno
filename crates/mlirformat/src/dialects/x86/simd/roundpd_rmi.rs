use super::*;

/// `roundpd`（寄存器、内存、立即数）
#[mlir::op(
    "x86.roundpd_rmi",
    asmfmt = "roundpd $dst:xmm1, $addr:m128, $imm:imm8",
    mcfmt = "66 0F 3A 09 /r(dst, addr) ib(imm)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct RoundpdRmi {
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    pub imm: i64,
    #[dtype]
    pub dst: Vreg,
}
