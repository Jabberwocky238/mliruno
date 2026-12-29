use super::*;

/// `pshuflw`（寄存器、内存、立即数）
#[mlir::op(
    "x86.pshuflw_rmi",
    asmfmt = "pshuflw $dst:xmm1, $addr:m128, $imm:imm8",
    mcfmt = "F2 0F 70 /r(dst, addr) ib(imm)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct PshuflwRmi {
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    pub imm: i64,
    #[dtype]
    pub dst: Vreg,
}
