use super::*;

/// `pmovsxbd`（寄存器、内存）
#[mlir::op(
    "x86.pmovsxbd_rm",
    asmfmt = "pmovsxbd $dst:xmm1, $addr:m32",
    mcfmt = "66 0F 38 21 /r(dst, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct PmovsxbdRm {
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    #[dtype]
    pub dst: Vreg,
}
