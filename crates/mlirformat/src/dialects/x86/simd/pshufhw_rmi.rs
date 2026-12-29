use super::*;

/// `pshufhw`（寄存器、内存、立即数）
#[mlir::op(
    "x86.pshufhw_rmi",
    asmfmt = "pshufhw $dst:xmm1, $addr:m128, $imm:imm8",
    mcfmt = "F3 0F 70 /r(dst, addr) ib(imm)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct PshufhwRmi {
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    pub imm: i64,
    #[dtype]
    pub dst: Vreg,
}
