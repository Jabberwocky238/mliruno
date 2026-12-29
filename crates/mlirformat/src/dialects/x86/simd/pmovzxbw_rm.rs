use super::*;

/// `pmovzxbw`（寄存器、内存）
#[mlir::op(
    "x86.pmovzxbw_rm",
    asmfmt = "pmovzxbw $dst:xmm1, $addr:m64",
    mcfmt = "66 0F 38 30 /r(dst, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct PmovzxbwRm {
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    #[dtype]
    pub dst: Vreg,
}
