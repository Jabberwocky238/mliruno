use super::*;

/// `pmovsxbq`（寄存器、内存）
#[mlir::op(
    "x86.pmovsxbq_rm",
    asmfmt = "pmovsxbq $dst:xmm1, $addr:m16",
    mcfmt = "66 0F 38 22 /r(dst, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct PmovsxbqRm {
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    #[dtype]
    pub dst: Vreg,
}
