use super::*;

/// `pmovsxbw`（寄存器、内存）
#[mlir::op(
    "x86.pmovsxbw_rm",
    asmfmt = "pmovsxbw $dst:xmm1, $addr:m64",
    mcfmt = "66 0F 38 20 /r(dst, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct PmovsxbwRm {
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    #[dtype]
    pub dst: Vreg,
}
