use super::*;

/// `vprotb`（寄存器、内存、立即数）
#[mlir::op(
    "x86.vprotb_rmi",
    asmfmt = "vprotb $dst:xmm1, $addr:m128, $imm:imm8",
    mcfmt = "XOP.128.08.W0 C0 /r(dst, addr) ib(imm)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct VprotbRmi {
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    pub imm: i64,
    #[dtype]
    pub dst: Vreg,
}
