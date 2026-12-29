use super::*;

/// `pmovsxwq`（寄存器、内存）
#[mlir::op(
    "x86.pmovsxwq_rm",
    asmfmt = "pmovsxwq $dst:xmm1, $addr:m32",
    mcfmt = "66 0F 38 24 /r(dst, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct PmovsxwqRm {
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    #[dtype]
    pub dst: Vreg,
}
