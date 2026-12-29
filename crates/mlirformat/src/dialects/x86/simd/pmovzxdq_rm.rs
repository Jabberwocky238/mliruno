use super::*;

/// `pmovzxdq`（寄存器、内存）
#[mlir::op(
    "x86.pmovzxdq_rm",
    asmfmt = "pmovzxdq $dst:xmm1, $addr:m64",
    mcfmt = "66 0F 38 35 /r(dst, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct PmovzxdqRm {
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    #[dtype]
    pub dst: Vreg,
}
