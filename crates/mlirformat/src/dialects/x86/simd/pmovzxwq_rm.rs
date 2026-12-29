use super::*;

/// `pmovzxwq`（寄存器、内存）
#[mlir::op(
    "x86.pmovzxwq_rm",
    asmfmt = "pmovzxwq $dst:xmm1, $addr:m32",
    mcfmt = "66 0F 38 34 /r(dst, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct PmovzxwqRm {
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    #[dtype]
    pub dst: Vreg,
}
