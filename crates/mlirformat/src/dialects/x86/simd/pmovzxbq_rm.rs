use super::*;

/// `pmovzxbq`（寄存器、内存）
#[mlir::op(
    "x86.pmovzxbq_rm",
    asmfmt = "pmovzxbq $dst:xmm1, $addr:m16",
    mcfmt = "66 0F 38 32 /r(dst, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct PmovzxbqRm {
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    #[dtype]
    pub dst: Vreg,
}
