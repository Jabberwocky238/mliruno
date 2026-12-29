use super::*;

/// `pmovsxdq`（寄存器、内存）
#[mlir::op(
    "x86.pmovsxdq_rm",
    asmfmt = "pmovsxdq $dst:xmm1, $addr:m64",
    mcfmt = "66 0F 38 25 /r(dst, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct PmovsxdqRm {
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    #[dtype]
    pub dst: Vreg,
}
